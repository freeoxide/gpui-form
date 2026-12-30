mod composition;
mod declarations;
mod schema;
mod siblings;

use darling::FromDeriveInput as _;
use itertools::Itertools as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::HashMap;
use syn::DeriveInput;

use crate::derives::gpui_form::cfg_attr::flatten_cfg_attr_in_derive_input;
use crate::derives::gpui_form::components::generate_component_field;
use crate::derives::gpui_form::expansion::composition::FieldAnalyzer;
use crate::derives::gpui_form::expansion::declarations::component_declarations;
use crate::derives::gpui_form::expansion::schema::{
    FieldVariants, shape_construction, shape_submission,
};
use crate::derives::gpui_form::expansion::siblings::resolve_sibling_references;
use crate::derives::gpui_form::field_path::generate_field_path;
use crate::derives::gpui_form::form_state::generate_form_state;
use crate::derives::gpui_form::koruma::{FieldValidation, parse_field_validation};
use crate::derives::gpui_form::schema_export::generate_schema_export;
use crate::derives::gpui_form::structs::{
    ComponentField, ComponentFieldContent, ComponentStruct, FieldOptionality, GpuiFormOptions,
};
use crate::derives::gpui_form::submit::generate_submit_alias;
use crate::derives::gpui_form::value_holder::generate_value_holder;

struct KorumaSwitches {
    enabled: bool,
    fluent: bool,
}

struct HolderTokens {
    tokens: TokenStream,
    fields_requiring_required: Vec<String>,
}

struct ComponentTokens {
    field_structure: Vec<TokenStream>,
    base_declarations: Vec<TokenStream>,
    wrap_in_option: HashMap<String, bool>,
}

pub fn expand_gpui_form(
    derive_input: DeriveInput,
    options: GpuiFormOptions,
) -> proc_macro2::TokenStream {
    let original_input = derive_input.clone();
    let derive_input = flatten_cfg_attr_in_derive_input(derive_input);

    let parsed = match ComponentStruct::from_derive_input(&derive_input) {
        Ok(parsed) => parsed,
        Err(e) => return e.write_errors(),
    };

    let expanded = if parsed.empty {
        expand_empty_form(&original_input, &parsed, &options)
    } else {
        expand_field_form(&original_input, &derive_input, &parsed, &options)
    };
    expanded.unwrap_or_else(|error| error.to_compile_error())
}

fn expand_empty_form(
    original_input: &DeriveInput,
    parsed: &ComponentStruct,
    options: &GpuiFormOptions,
) -> syn::Result<TokenStream> {
    let struct_name = &parsed.ident;
    if !cfg!(feature = "serde") && parsed.serde.is_some() {
        return Err(serde_feature_disabled_error(struct_name));
    }

    let koruma = koruma_switches(parsed, parsed.koruma.is_some());
    let holder = generate_holder_and_state(original_input, parsed, &[], &koruma, false);
    let construction = shape_construction(struct_name, &[], koruma.enabled, false);
    let holder_tokens = holder.tokens;
    let schema_export_tokens = generate_schema_export(struct_name, construction);
    let shape_impl = shape_submission(struct_name, options.generate_shape);
    let components_holder_name = format_ident!("{}FormFields", struct_name);
    let components_base_declarations_name = format_ident!("{}FormComponents", struct_name);

    Ok(quote! {
        #holder_tokens
        #schema_export_tokens
        pub struct #components_holder_name;

        #shape_impl

        pub struct #components_base_declarations_name;
    })
}

fn expand_field_form(
    original_input: &DeriveInput,
    derive_input: &DeriveInput,
    parsed: &ComponentStruct,
    options: &GpuiFormOptions,
) -> syn::Result<TokenStream> {
    let struct_name = &parsed.ident;
    let fields = match &parsed.data {
        darling::ast::Data::Struct(s) => &s.fields,
        _ => unreachable!("GpuiForm derive only supports named structs"),
    };
    let has_skipped_fields = fields.iter().any(|field| field.skip());

    let parsed_koruma_fields = parse_koruma_fields(derive_input, fields)?;
    let koruma_explicitly_enabled = parsed.koruma.is_some() || !parsed_koruma_fields.is_empty();
    let has_required_if_fields = fields
        .iter()
        .any(|field| !field.skip() && field.required_if.is_some());
    let koruma = koruma_switches(parsed, koruma_explicitly_enabled || has_required_if_fields);

    if fields.is_empty() {
        return Err(no_fields_error(derive_input, struct_name));
    }

    let components = component_tokens(fields);
    let analyzer = FieldAnalyzer {
        struct_name,
        parsed_koruma_fields: &parsed_koruma_fields,
        wrap_in_option: &components.wrap_in_option,
    };
    let field_optionality = analyze_fields(&analyzer, fields, koruma_explicitly_enabled)?;
    reject_serde_without_feature(parsed, fields)?;

    let mut koruma_validations = koruma_validator_names(&parsed_koruma_fields);
    add_synthetic_validations(
        struct_name,
        &field_optionality,
        koruma_explicitly_enabled,
        &mut koruma_validations,
    );

    let holder =
        generate_holder_and_state(original_input, parsed, &field_optionality, &koruma, true);

    let variants = FieldVariants {
        wrap_in_option: &components.wrap_in_option,
        koruma_validations: &koruma_validations,
        fields_requiring_required: &holder.fields_requiring_required,
        enable_koruma: koruma.enabled,
    };
    let field_variants: Vec<TokenStream> = fields
        .iter()
        .filter_map(|field| variants.tokens_for(field))
        .collect();
    let construction = shape_construction(
        struct_name,
        &field_variants,
        koruma.enabled,
        has_skipped_fields,
    );
    let holder_tokens = holder.tokens;
    let schema_export_tokens = generate_schema_export(struct_name, construction);
    let shape_impl = shape_submission(struct_name, options.generate_shape);
    let (components_holder_decl, components_base_decl) = component_declarations(
        original_input,
        struct_name,
        &components.field_structure,
        &components.base_declarations,
    );

    Ok(quote! {
        #holder_tokens
        #schema_export_tokens
        #components_holder_decl

        #shape_impl

        #components_base_decl
    })
}

fn analyze_fields(
    analyzer: &FieldAnalyzer<'_>,
    fields: &[ComponentField],
    koruma_explicitly_enabled: bool,
) -> syn::Result<Vec<FieldOptionality>> {
    let mut errors: Vec<syn::Error> = Vec::new();
    let mut field_optionality = Vec::new();
    let mut required_if_targets: Vec<Option<syn::Ident>> = Vec::new();
    for field in fields {
        field_optionality.push(analyzer.analyze(field, &mut errors));
        required_if_targets.push(field.required_if.as_ref().map(|sibling| sibling.0.clone()));
    }
    resolve_sibling_references(
        analyzer.struct_name,
        &mut field_optionality,
        &required_if_targets,
        &mut errors,
    );
    combine_errors(errors)?;

    if !koruma_explicitly_enabled {
        drop_phone_rules(&mut field_optionality);
    }
    Ok(field_optionality)
}

fn drop_phone_rules(fields: &mut [FieldOptionality]) {
    for field in fields {
        field.phone_country = None;
    }
}

fn koruma_switches(parsed: &ComponentStruct, enabled: bool) -> KorumaSwitches {
    let fluent = parsed.koruma.as_ref().map(|k| k.0.fluent).unwrap_or(false);
    KorumaSwitches { enabled, fluent }
}

fn generate_holder_and_state(
    original_input: &DeriveInput,
    parsed: &ComponentStruct,
    fields: &[FieldOptionality],
    koruma: &KorumaSwitches,
    allow_validation_cache: bool,
) -> HolderTokens {
    let (value_holder_tokens, fields_requiring_required, needs_koruma_derive) =
        generate_value_holder(
            original_input,
            fields,
            koruma.enabled,
            koruma.fluent,
            parsed.serde.as_ref(),
        );
    let field_path_tokens = generate_field_path(original_input, fields);
    let enable_validation_cache =
        allow_validation_cache && needs_koruma_derive && original_input.generics.params.is_empty();
    let form_state_tokens = generate_form_state(
        original_input,
        fields,
        enable_validation_cache,
        parsed.serde.as_ref(),
    );
    let submit_alias_tokens =
        generate_submit_alias(original_input, parsed.submit, needs_koruma_derive);

    HolderTokens {
        tokens: quote! {
            #value_holder_tokens
            #field_path_tokens
            #form_state_tokens
            #submit_alias_tokens
        },
        fields_requiring_required,
    }
}

fn component_tokens(fields: &[ComponentField]) -> ComponentTokens {
    let component_field_pairs: Vec<ComponentFieldContent> = fields
        .iter()
        .filter(|field| !field.skip())
        .map(generate_component_field)
        .collect();

    let (field_structure, base_declarations, wrap_in_option): (
        Vec<TokenStream>,
        Vec<TokenStream>,
        HashMap<String, bool>,
    ) = component_field_pairs
        .into_iter()
        .map(|content| {
            (
                content.field_structure_tokens,
                content.field_base_declarations_tokens,
                content.wrap_in_option,
            )
        })
        .multiunzip();

    ComponentTokens {
        field_structure,
        base_declarations,
        wrap_in_option,
    }
}

fn parse_koruma_fields(
    derive_input: &DeriveInput,
    form_fields: &[ComponentField],
) -> syn::Result<HashMap<String, FieldValidation>> {
    let syn::Data::Struct(data_struct) = &derive_input.data else {
        return Ok(HashMap::new());
    };
    let mut errors: Vec<syn::Error> = Vec::new();
    let parsed = data_struct
        .fields
        .iter()
        .filter_map(|field| {
            let ident = field.ident.as_ref()?.to_string();
            let is_nested_list = form_fields
                .iter()
                .any(|form_field| form_field.ident == field.ident && form_field.is_nested_list());
            match parse_field_validation(field, is_nested_list) {
                Ok(validation) => Some((ident, validation?)),
                Err(err) => {
                    errors.push(err);
                    None
                },
            }
        })
        .collect();
    combine_errors(errors)?;
    Ok(parsed)
}

fn combine_errors(errors: Vec<syn::Error>) -> syn::Result<()> {
    errors
        .into_iter()
        .reduce(|mut all, next| {
            all.combine(next);
            all
        })
        .map_or(Ok(()), Err)
}

fn koruma_validator_names(
    parsed_koruma_fields: &HashMap<String, FieldValidation>,
) -> HashMap<String, Vec<String>> {
    parsed_koruma_fields
        .iter()
        .map(|(name, info)| {
            let mut validator_names: Vec<String> = info
                .field_validators
                .iter()
                .map(|v| v.validator().name().to_string())
                .collect();

            if info.is_newtype {
                validator_names.push("NewtypeValidation".to_string());
            }

            if info.is_nested {
                validator_names.push("NestedValidation".to_string());
            }

            (name.clone(), validator_names)
        })
        .collect()
}

fn add_synthetic_validations(
    struct_name: &syn::Ident,
    fields: &[FieldOptionality],
    koruma_explicitly_enabled: bool,
    koruma_validations: &mut HashMap<String, Vec<String>>,
) {
    for field in fields {
        if field.required_if.is_some() {
            koruma_validations
                .entry(field.field_name.to_string())
                .or_default()
                .push("RequiredIfValidation".to_string());
        }
        if field.skip {
            continue;
        }
        if koruma_explicitly_enabled && let Some(rule) = &field.phone_country {
            koruma_validations
                .entry(field.field_name.to_string())
                .or_default()
                .push(rule.validator().to_string());
        }
        if field.composition.is_nested_list() && field.validation.is_nested {
            let entry = koruma_validations
                .entry(field.field_name.to_string())
                .or_default();
            replace_nested_marker_with_list_validator(struct_name, entry);
        }
    }
}

fn replace_nested_marker_with_list_validator(struct_name: &syn::Ident, names: &mut Vec<String>) {
    names.retain(|v| v != "NestedValidation");
    names.push(format!("{}FormNestedListValidation", struct_name));
}

fn no_fields_error(derive_input: &DeriveInput, struct_name: &syn::Ident) -> syn::Error {
    syn::Error::new_spanned(
        derive_input,
        format!(
            "Struct `{}` has no fields. Add `#[gpui_form(empty)]` attribute to explicitly mark it as an empty form.",
            struct_name
        ),
    )
}

fn reject_serde_without_feature(
    parsed: &ComponentStruct,
    fields: &[ComponentField],
) -> syn::Result<()> {
    if !cfg!(feature = "serde")
        && (parsed.serde.is_some() || fields.iter().any(|field| field.serde.is_some()))
    {
        return Err(serde_feature_disabled_error(&parsed.ident));
    }
    Ok(())
}

fn serde_feature_disabled_error(struct_name: &syn::Ident) -> syn::Error {
    syn::Error::new_spanned(
        struct_name,
        "#[gpui_form(serde(...))] requires enabling the `serde` feature on gpui-form / gpui-form-derive: without it the generated holder and patch cannot carry serde attributes and the passthrough would be silently dropped",
    )
}
