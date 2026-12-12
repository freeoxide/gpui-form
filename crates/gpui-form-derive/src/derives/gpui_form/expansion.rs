use darling::FromDeriveInput as _;
use itertools::Itertools as _;
use koruma_derive_core::{FieldInfo as KorumaFieldInfo, ParseFieldResult};
use proc_macro2::TokenStream;
use quote::{ToTokens as _, format_ident, quote};
use std::collections::HashMap;
use syn::DeriveInput;

use crate::derives::gpui_form::cfg_attr::flatten_cfg_attr_in_derive_input;
use crate::derives::gpui_form::components::generate_component_field;
use crate::derives::gpui_form::field_path::generate_field_path;
use crate::derives::gpui_form::form_state::generate_form_state;
use crate::derives::gpui_form::schema_export::generate_schema_export;
use crate::derives::gpui_form::structs::{
    ComponentStruct, FieldComposition, FieldOptionality, GpuiFormOptions, PhoneCountryRule,
    RequiredIfCondition, RequiredIfRule,
};
use crate::derives::gpui_form::submit::generate_submit_alias;
use crate::derives::gpui_form::utils::{
    canonical_token_string, canonical_type_string, extract_option_inner_type,
    extract_vec_inner_type, nested_form_holder_type,
};
use crate::derives::gpui_form::value_holder::{
    form_base_type, generate_value_holder, parse_field_default, should_wrap,
};
use gpui_form_codegen::components::{Components, ListItemSpec};

fn option_expr_string_tokens(expr: &Option<syn::Expr>) -> TokenStream {
    match expr {
        Some(expr) => {
            let expr_str = canonical_token_string(expr.to_token_stream());
            quote! { Some(#expr_str) }
        },
        None => quote! { None },
    }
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

    let struct_name = &parsed.ident;
    let components_holder_name = format_ident!("{}FormFields", struct_name);
    let components_base_declarations_name = format_ident!("{}FormComponents", struct_name);

    let koruma_options = parsed.koruma.as_ref().map(|k| k.0.clone());

    if parsed.empty {
        if !cfg!(feature = "serde") && parsed.serde.is_some() {
            return syn::Error::new_spanned(
                &parsed.ident,
                "#[gpui_form(serde(...))] requires enabling the `serde` feature on gpui-form / gpui-form-derive: without it the generated holder and patch cannot carry serde attributes and the passthrough would be silently dropped",
            )
            .to_compile_error();
        }
        let enable_koruma = koruma_options.is_some();
        let enable_koruma_fluent = koruma_options.as_ref().map(|k| k.fluent).unwrap_or(false);
        let empty_fields: Vec<FieldOptionality> = Vec::new();
        let (value_holder_tokens, _, needs_koruma_derive) = generate_value_holder(
            &original_input,
            &empty_fields,
            enable_koruma,
            enable_koruma_fluent,
            parsed.serde.as_ref(),
        );
        let field_path_tokens = generate_field_path(&original_input, &empty_fields);
        let form_state_tokens =
            generate_form_state(&original_input, &empty_fields, false, parsed.serde.as_ref());
        let submit_alias_tokens =
            generate_submit_alias(&original_input, parsed.submit, needs_koruma_derive);
        let empty_shape_construction = quote! {
            ::gpui_form::schema::registry::GpuiFormShape::new(
                stringify!(#struct_name),
                &[],
                file!(),
                #enable_koruma
            ).with_skipped_fields(false)
        };
        let schema_ident = format_ident!("{}FormSchema", struct_name);
        let shape_impl = if options.generate_shape {
            quote! {
                ::gpui_form::schema::registry::inventory::submit! {
                    #schema_ident::SHAPE
                }
            }
        } else {
            quote! {}
        };
        let schema_export_tokens = generate_schema_export(&parsed.ident, empty_shape_construction);

        return quote! {
            #value_holder_tokens
            #field_path_tokens
            #form_state_tokens
            #submit_alias_tokens
            #schema_export_tokens
            pub struct #components_holder_name;

            #shape_impl

            pub struct #components_base_declarations_name;
        };
    }

    let fields_iter = match &parsed.data {
        darling::ast::Data::Struct(s) => &s.fields,
        _ => unreachable!("GpuiForm derive only supports named structs"),
    };

    let has_skipped_fields = fields_iter.iter().any(|field| field.skip());

    let mut koruma_parse_errors: Vec<syn::Error> = Vec::new();
    let parsed_koruma_fields: HashMap<String, KorumaFieldInfo> = match &derive_input.data {
        syn::Data::Struct(data_struct) => data_struct
            .fields
            .iter()
            .filter_map(|field| {
                let ident = field.ident.as_ref()?.to_string();
                match koruma_derive_core::parse_field(field, 0) {
                    ParseFieldResult::Valid(info) => Some((ident, *info)),
                    ParseFieldResult::Skip => None,
                    ParseFieldResult::Error(err) => {
                        koruma_parse_errors.push(err);
                        None
                    },
                }
            })
            .collect(),
        _ => HashMap::new(),
    };

    if let Some(first) = koruma_parse_errors.into_iter().reduce(|mut all, next| {
        all.combine(next);
        all
    }) {
        return first.to_compile_error();
    }

    let enable_koruma = koruma_options.is_some() || !parsed_koruma_fields.is_empty();
    // Phone-country value-layer enforcement keys off koruma being enabled
    // by the struct/fields themselves, never off the required_if forcing
    // below: koruma-less structs must not gain a phone validator.
    let koruma_explicitly_enabled = enable_koruma;
    let enable_koruma_fluent = koruma_options.as_ref().map(|k| k.fluent).unwrap_or(false);
    let has_required_if_fields = fields_iter
        .iter()
        .any(|field| !field.skip() && field.required_if.is_some());
    let enable_koruma = enable_koruma || has_required_if_fields;

    let mut koruma_validations: HashMap<String, Vec<String>> = parsed_koruma_fields
        .iter()
        .map(|(name, info)| {
            let mut validator_names: Vec<String> = info
                .validation
                .field_validators
                .iter()
                .map(|v| v.name().to_string())
                .collect();

            if info.is_newtype() {
                validator_names.push("NewtypeValidation".to_string());
            }

            if info.is_nested() {
                validator_names.push("NestedValidation".to_string());
            }

            (name.clone(), validator_names)
        })
        .collect();

    if fields_iter.is_empty() {
        return syn::Error::new_spanned(
            &derive_input,
            format!(
                "Struct `{}` has no fields. Add `#[gpui_form(empty)]` attribute to explicitly mark it as an empty form.",
                struct_name
            ),
        )
        .to_compile_error();
    }

    let component_field_pairs: Vec<crate::derives::gpui_form::structs::ComponentFieldContent> =
        fields_iter
            .iter()
            .filter(|field| !field.skip())
            .map(generate_component_field)
            .collect();

    let (field_structure_tokens, field_base_declarations_tokens, wrap_in_option_map): (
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

    let mut field_optionality = Vec::new();
    let mut composition_errors: Vec<syn::Error> = Vec::new();
    let mut raw_required_if: Vec<Option<syn::Ident>> = Vec::new();
    for field in fields_iter {
        let field_name = field.ident.clone().unwrap();
        let field_name_str = field_name.to_string();
        let (was_optional, inner_type) = extract_option_inner_type(&field.ty);
        let wrap_in_option = !field.skip()
            && field.component.is_some()
            && wrap_in_option_map
                .get(&field_name_str)
                .copied()
                .unwrap_or(false);
        let koruma_info = parsed_koruma_fields.get(&field_name_str);
        let validation = koruma_info
            .map(|info| info.validation.clone())
            .unwrap_or_default();
        let default_expr = parse_field_default(field);

        if field.component.is_none() && (field.depends_on.is_some() || field.required_if.is_some())
        {
            composition_errors.push(syn::Error::new_spanned(
                &field.ty,
                format!(
                    "field `{field_name_str}`: `depends_on`/`required_if` require a \
                     `component(...)` attribute on the same field"
                ),
            ));
        }

        if field.columns == Some(0) {
            composition_errors.push(syn::Error::new_spanned(
                &field_name,
                format!("field `{field_name_str}`: columns must be at least 1"),
            ));
        }

        if field.serde.is_some() && field.skip() {
            composition_errors.push(syn::Error::new_spanned(
                &field.ty,
                "#[gpui_form(serde(...))] cannot be used on a skip field because skipped fields are not emitted on the generated value holder",
            ));
        } else if field.serde.is_some() && field.component.is_none() {
            composition_errors.push(syn::Error::new_spanned(
                &field.ty,
                format!(
                    "field `{field_name_str}`: `serde(...)` requires a \
                     `component(...)` attribute on the same field"
                ),
            ));
        }

        let composition = if field.is_nested() {
            match nested_form_holder_type(&inner_type) {
                Some(holder) => FieldComposition::Nested { holder },
                None => {
                    composition_errors.push(syn::Error::new_spanned(
                        &field.ty,
                        format!(
                            "`component(nested)` on field `{field_name_str}` requires a named \
                             struct type; found a non-path type"
                        ),
                    ));
                    FieldComposition::Flat
                },
            }
        } else if field.is_list() {
            match extract_vec_inner_type(&inner_type) {
                Some(item) => {
                    let is_nested_item = matches!(&field.component, Some(Components::List(opts)) if opts.item == ListItemSpec::Nested);
                    if is_nested_item {
                        // Reject Vec<Option<T>> / generic item types: a nested
                        // list item must be a plain named struct path without
                        // generic arguments (e.g. Contact, domain::Contact).
                        let is_plain_named = matches!(&item, syn::Type::Path(tp) if matches!(tp.path.segments.last(), Some(seg) if seg.ident != "Option" && matches!(seg.arguments, syn::PathArguments::None)));
                        if !is_plain_named {
                            composition_errors.push(syn::Error::new_spanned(
                                &field.ty,
                                format!(
                                    "`component(list(item = nested))` on field `{field_name_str}` requires a plain named struct item type (e.g. Vec<Contact> or Vec<domain::Contact>); found `{}` — Vec<Option<T>> and generic item types are not supported",
                                    item.to_token_stream()
                                ),
                            ));
                            FieldComposition::Flat
                        } else {
                            match nested_form_holder_type(&item) {
                                Some(holder_item) => FieldComposition::List {
                                    item: Box::new(item),
                                    holder_item,
                                    is_nested: true,
                                },
                                None => {
                                    composition_errors.push(syn::Error::new_spanned(
                                    &field.ty,
                                    format!(
                                        "`component(list(item = nested))` on field `{field_name_str}` requires a named struct item type; found a non-path type"
                                    ),
                                ));
                                    FieldComposition::Flat
                                },
                            }
                        }
                    } else {
                        FieldComposition::List {
                            holder_item: item.clone(),
                            item: Box::new(item),
                            is_nested: false,
                        }
                    }
                },
                None => {
                    composition_errors.push(syn::Error::new_spanned(
                        &field.ty,
                        format!(
                            "`component(list(...))` on field `{field_name_str}` requires the \
                             field type to be Vec<T> (or Option<Vec<T>>)"
                        ),
                    ));
                    FieldComposition::Flat
                },
            }
        } else {
            FieldComposition::Flat
        };

        let phone_country = match &field.component {
            Some(Components::PhoneInput(opts)) if !field.skip() => {
                let validator = format_ident!("{}FormPhoneCountryValidation", struct_name);
                if let Some(sibling) = &opts.country {
                    Some(PhoneCountryRule::Sibling {
                        validator,
                        field: sibling.clone(),
                        sibling_wrapped: false,
                    })
                } else if let Some(region) = &opts.region {
                    Some(PhoneCountryRule::StaticRegion {
                        validator,
                        region: region.clone(),
                    })
                } else {
                    Some(PhoneCountryRule::Global { validator })
                }
            },
            _ => None,
        };

        if validation.is_nested && (field.required_if.is_some() || phone_country.is_some()) {
            let validator_name = if field.required_if.is_some() {
                "required_if"
            } else {
                "phone_input"
            };
            composition_errors.push(syn::Error::new_spanned(
                &field_name,
                format!(
                    "`#[koruma(nested)]` on field `{field_name}` cannot be combined with `{validator_name}` on the same field because koruma prohibits mixing `#[koruma(nested)]` with field validators"
                ),
            ));
        }

        field_optionality.push(FieldOptionality {
            field_name,
            original_type: field.ty.clone(),
            inner_type,
            was_optional,
            wrap_in_option,
            validation,
            default_expr,
            override_type: field.r#type.as_ref().map(|ty| ty.0.clone()),
            into_expr: field.into.clone(),
            from_expr: field.from.clone(),
            skip: field.skip(),
            composition,
            depends_on: field.depends_on.as_ref().map(|sibling| sibling.0.clone()),
            required_if: None,
            serde: field.serde.clone(),
            phone_country,
        });
        raw_required_if.push(field.required_if.as_ref().map(|sibling| sibling.0.clone()));
    }

    {
        let field_indexes: HashMap<String, usize> = field_optionality
            .iter()
            .enumerate()
            .filter(|(_, field)| !field.skip)
            .map(|(index, field)| (field.field_name.to_string(), index))
            .collect();

        for index in 0..field_optionality.len() {
            let field_name = field_optionality[index].field_name.to_string();

            if let Some(depends_on) = field_optionality[index].depends_on.clone() {
                let depends_on_str = depends_on.to_string();
                match field_indexes.get(&depends_on_str) {
                    Some(&sibling_index) if sibling_index == index => {
                        composition_errors.push(syn::Error::new_spanned(
                            &depends_on,
                            format!(
                                "`depends_on = {depends_on_str}` on field `{field_name}` must \
                                 name a different field"
                            ),
                        ));
                    },
                    None => {
                        composition_errors.push(syn::Error::new_spanned(
                            &depends_on,
                            format!(
                                "`depends_on = {depends_on_str}` on field `{field_name}` must \
                                 name a non-skipped field of this struct"
                            ),
                        ));
                    },
                    Some(_) => {},
                }
            }

            if let Some(sibling) = raw_required_if[index].clone() {
                let sibling_str = sibling.to_string();
                let Some(&sibling_index) = field_indexes.get(&sibling_str) else {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`required_if = {sibling_str}` on field `{field_name}` must name a \
                             non-skipped field of this struct"
                        ),
                    ));
                    continue;
                };
                if sibling_index == index {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`required_if = {sibling_str}` on field `{field_name}` must name a \
                             different field"
                        ),
                    ));
                    continue;
                }

                let target = &field_optionality[index];
                let target_option_wrapped = target.was_optional || target.wrap_in_option;
                if !target.composition.is_flat() || !target_option_wrapped {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`required_if` on field `{field_name}` requires a flat field whose \
                             holder stores `Option<T>` (an `Option<T>` source field, or a \
                             component that wraps in Option)"
                        ),
                    ));
                    continue;
                }

                let controller = &field_optionality[sibling_index];
                let controller_base = form_base_type(controller);
                let controller_wrapped = should_wrap(controller);
                let controller_is_bool = matches!(&controller_base, syn::Type::Path(type_path)
                    if type_path.path.is_ident("bool"));
                let condition = if !controller.composition.is_flat() {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`required_if = {sibling_str}` sibling must be a flat bool or \
                             Option field; composed (nested/list) fields cannot control \
                             conditional requiredness in v1"
                        ),
                    ));
                    continue;
                } else if controller_wrapped {
                    if controller_is_bool {
                        RequiredIfCondition::SomeTrue
                    } else {
                        RequiredIfCondition::IsSome
                    }
                } else if controller_is_bool {
                    RequiredIfCondition::Bool
                } else {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`required_if = {sibling_str}` sibling must hold a bool or Option \
                             value in the holder (found `{}`)",
                            controller_base.to_token_stream()
                        ),
                    ));
                    continue;
                };

                field_optionality[index].required_if = Some(RequiredIfRule {
                    sibling,
                    validator: format_ident!("{}FormRequiredIfValidation", struct_name),
                    condition,
                });
            }
        }

        for (index, field) in field_optionality.iter().enumerate() {
            if raw_required_if[index].is_some() && field.required_if.is_some() {
                koruma_validations
                    .entry(field.field_name.to_string())
                    .or_default()
                    .push("RequiredIfValidation".to_string());
            }
        }

        for index in 0..field_optionality.len() {
            let sibling = match &field_optionality[index].phone_country {
                Some(PhoneCountryRule::Sibling { field, .. }) => field.clone(),
                _ => continue,
            };
            let field_name = field_optionality[index].field_name.to_string();
            let sibling_str = sibling.to_string();
            match field_indexes.get(&sibling_str) {
                Some(&sibling_index) if sibling_index == index => {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`phone_input(country = {sibling_str})` on field `{field_name}` must name a different field"
                        ),
                    ));
                },
                None => {
                    composition_errors.push(syn::Error::new_spanned(
                        &sibling,
                        format!(
                            "`phone_input(country = {sibling_str})` on field `{field_name}` must name a non-skipped field of this struct"
                        ),
                    ));
                },
                Some(&sibling_index) => {
                    let controller = &field_optionality[sibling_index];
                    if !controller.composition.is_flat() {
                        composition_errors.push(syn::Error::new_spanned(
                            &sibling,
                            format!(
                                "`phone_input(country = {sibling_str})` sibling must be a flat field; composed (nested/list) fields cannot be a phone country sibling"
                            ),
                        ));
                    } else {
                        let wrapped = should_wrap(controller);
                        if let Some(PhoneCountryRule::Sibling {
                            sibling_wrapped, ..
                        }) = &mut field_optionality[index].phone_country
                        {
                            *sibling_wrapped = wrapped;
                        }
                    }
                },
            }
        }
    }

    if let Some(first) = composition_errors.into_iter().reduce(|mut all, next| {
        all.combine(next);
        all
    }) {
        return first.to_compile_error();
    }

    // Phone-country value-layer enforcement keys off explicit koruma only:
    // a required_if-forced koruma derive must not gain a phone validator
    // (schema metadata already gates on koruma_explicitly_enabled). Sibling
    // references were validated above; clear the rules here so holder,
    // field-errors, and validation-issue-key emission all agree.
    if !koruma_explicitly_enabled {
        for field in &mut field_optionality {
            field.phone_country = None;
        }
    }

    if !cfg!(feature = "serde")
        && (parsed.serde.is_some() || fields_iter.iter().any(|field| field.serde.is_some()))
    {
        return syn::Error::new_spanned(
            &parsed.ident,
            "#[gpui_form(serde(...))] requires enabling the `serde` feature on gpui-form / gpui-form-derive: without it the generated holder and patch cannot carry serde attributes and the passthrough would be silently dropped",
        )
        .to_compile_error();
    }

    for field in &field_optionality {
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
            // The raw NestedValidation marker is stripped from the holder
            // for nested lists; schema metadata must record only the
            // synthetic <Name>FormNestedListValidation actually emitted.
            entry.retain(|v| v != "NestedValidation");
            entry.push(format!("{}FormNestedListValidation", struct_name));
        }
    }

    let (value_holder_tokens, fields_requiring_required, needs_koruma_derive) =
        generate_value_holder(
            &original_input,
            &field_optionality,
            enable_koruma,
            enable_koruma_fluent,
            parsed.serde.as_ref(),
        );
    let field_path_tokens = generate_field_path(&original_input, &field_optionality);
    let enable_validation_cache = needs_koruma_derive && original_input.generics.params.is_empty();
    let form_state_tokens = generate_form_state(
        &original_input,
        &field_optionality,
        enable_validation_cache,
        parsed.serde.as_ref(),
    );
    let submit_alias_tokens =
        generate_submit_alias(&original_input, parsed.submit, needs_koruma_derive);

    let field_variant_construction_code: Vec<TokenStream> = fields_iter
        .iter()
        .filter_map(|field| {
            if field.skip() {
                None
            } else if let Some(component_def) = field.component.as_ref() {
                let field_name_str = field
                    .ident
                    .as_ref()
                    .expect("Field should have an ident if not skipped and has component")
                    .to_string();
                let (was_optional, original_inner_type) = extract_option_inner_type(&field.ty);
                let base_type = field
                    .r#type
                    .as_ref()
                    .map(|ty| extract_option_inner_type(&ty.0).1)
                    .unwrap_or_else(|| original_inner_type.clone());
                let wraps_in_option = wrap_in_option_map
                    .get(&field_name_str)
                    .copied()
                    .unwrap_or(false);

                let is_optional = was_optional;
                let field_type_str = canonical_type_string(&base_type);
                let source_value_type_str = canonical_type_string(&original_inner_type);
                let behaviour_tokens = component_def.behaviour_tokens(&base_type);
                let mut validation_rules = koruma_validations
                    .get(&field_name_str)
                    .cloned()
                    .unwrap_or_default();

                if enable_koruma
                    && fields_requiring_required.contains(&field_name_str)
                    && !validation_rules.contains(&"RequiredValidation".to_string())
                {
                    validation_rules.insert(0, "RequiredValidation".to_string());
                }

                let validation_literals: Vec<_> = validation_rules
                    .iter()
                    .map(|v| syn::LitStr::new(v, proc_macro2::Span::call_site()))
                    .collect();

                let default_expr_tokens = field.default.as_ref().map(|expr| {
                    let expr_str = canonical_token_string(expr.0.to_token_stream());
                    quote! { .with_default(#expr_str) }
                });

                let custom_component_tokens = component_def.custom_component_tokens();
                let custom_shape_tokens = component_def.custom_shape_tokens();
                let custom_value_binding_tokens = component_def.custom_value_binding_tokens();
                let from_expr_tokens = option_expr_string_tokens(&field.from);
                let into_expr_tokens = option_expr_string_tokens(&field.into);
                let async_validator_tokens = match &field.validate {
                    Some(async_validate) => {
                        let path_str =
                            canonical_token_string(async_validate.async_fn.0.to_token_stream());
                        quote! { .with_async_validator(Some(#path_str)) }
                    },
                    None => quote! {},
                };
                let depends_on_tokens = match field.depends_on.as_ref() {
                    Some(sibling) => {
                        let sibling_str = sibling.0.to_string();
                        quote! { .with_depends_on(Some(#sibling_str)) }
                    },
                    None => quote! {},
                };
                let required_if_tokens = match field.required_if.as_ref() {
                    Some(sibling) => {
                        let sibling_str = sibling.0.to_string();
                        quote! { .with_required_if(Some(#sibling_str)) }
                    },
                    None => quote! {},
                };

                let layout_section = match field.section.as_deref() {
                    Some(v) => quote! { .with_section(Some(#v)) },
                    None => quote! {},
                };
                let layout_label = match field.label.as_deref() {
                    Some(v) => quote! { .with_label(Some(#v)) },
                    None => quote! {},
                };
                let layout_description = match field.description.as_deref() {
                    Some(v) => quote! { .with_description(Some(#v)) },
                    None => quote! {},
                };
                let layout_placeholder = match field.placeholder.as_deref() {
                    Some(v) => quote! { .with_placeholder(Some(#v)) },
                    None => quote! {},
                };
                let layout_step = match field.step.as_deref() {
                    Some(v) => quote! { .with_step(Some(#v)) },
                    None => quote! {},
                };
                let layout_disabled = if field.disabled {
                    quote! { .with_disabled(true) }
                } else {
                    quote! {}
                };
                let layout_collapsible = if field.collapsible {
                    quote! { .with_collapsible(true) }
                } else {
                    quote! {}
                };
                let layout_columns = match field.columns {
                    Some(n) => quote! { .with_columns(Some(#n)) },
                    None => quote! {},
                };
                let layout_width = match field.width {
                    Some(crate::derives::gpui_form::structs::LayoutWidthMeta::Full) => {
                        quote! { ::gpui_form::schema::layout::LayoutWidth::Full }
                    },
                    Some(crate::derives::gpui_form::structs::LayoutWidthMeta::Half) => {
                        quote! { ::gpui_form::schema::layout::LayoutWidth::Half }
                    },
                    Some(crate::derives::gpui_form::structs::LayoutWidthMeta::Third) => {
                        quote! { ::gpui_form::schema::layout::LayoutWidth::Third }
                    },
                    None => quote! { ::gpui_form::schema::layout::LayoutWidth::Full },
                };
                let layout_tokens = quote! {
                    .with_layout(
                        ::gpui_form::schema::layout::FieldLayout::new()
                            #layout_section
                            #layout_label
                            #layout_description
                            #layout_placeholder
                            #layout_step
                            #layout_disabled
                            #layout_collapsible
                            #layout_columns
                            .with_width(#layout_width)
                    )
                };

                Some(quote! {
                    ::gpui_form::schema::registry::FieldVariant::new(
                        #field_name_str,
                        #field_type_str,
                        #is_optional,
                        #behaviour_tokens
                    )
                    .with_source_value_type(#source_value_type_str)
                    .with_wraps_in_option(#wraps_in_option)
                    .with_conversions(#from_expr_tokens, #into_expr_tokens)
                    .with_validations(&[
                        #( #validation_literals ),*
                    ])
                    #default_expr_tokens
                    #custom_component_tokens
                    #custom_shape_tokens
                    #custom_value_binding_tokens
                    #layout_tokens
                    #async_validator_tokens
                    #depends_on_tokens
                    #required_if_tokens
                })
            } else {
                None
            }
        })
        .collect();

    let shape_construction = quote! {
        ::gpui_form::schema::registry::GpuiFormShape::new(
            stringify!(#struct_name),
            &[
                #(#field_variant_construction_code),*
            ],
            file!(),
            #enable_koruma
        ).with_skipped_fields(#has_skipped_fields)
    };
    let schema_ident = format_ident!("{}FormSchema", struct_name);
    let shape_impl = if options.generate_shape {
        quote! {
            ::gpui_form::schema::registry::inventory::submit! {
                #schema_ident::SHAPE
            }
        }
    } else {
        quote! {}
    };
    let schema_export_tokens = generate_schema_export(&parsed.ident, shape_construction);

    let generic_param_idents: Vec<syn::Ident> = original_input
        .generics
        .params
        .iter()
        .map(|param| match param {
            syn::GenericParam::Type(type_param) => type_param.ident.clone(),
            syn::GenericParam::Lifetime(lifetime_param) => lifetime_param.lifetime.ident.clone(),
            syn::GenericParam::Const(const_param) => const_param.ident.clone(),
        })
        .collect();
    let fields_use_generics = !generic_param_idents.is_empty()
        && field_structure_tokens
            .iter()
            .any(|tokens| token_stream_contains_idents(tokens, &generic_param_idents));
    let declarations_use_generics = !generic_param_idents.is_empty()
        && field_base_declarations_tokens
            .iter()
            .any(|tokens| token_stream_contains_idents(tokens, &generic_param_idents));
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let generics_decl = &original_input.generics;
    let components_holder_decl = if fields_use_generics {
        quote! {
            pub struct #components_holder_name #generics_decl #where_clause {
                #(#field_structure_tokens)*
            }
        }
    } else {
        quote! {
            pub struct #components_holder_name {
                #(#field_structure_tokens)*
            }
        }
    };
    let components_base_decl = if declarations_use_generics {
        // Component constructors may reference the form's type parameters
        // (e.g. `value.parse::<T>()` in an input validator closure): the
        // unit struct needs a PhantomData field to use them (E0392), and
        // the impl adds a FromStr bound so those closures type-check for
        // any T, without forcing callers to bound the form itself.
        let phantom_args: Vec<TokenStream> = original_input
            .generics
            .params
            .iter()
            .map(|param| match param {
                syn::GenericParam::Type(type_param) => {
                    let ident = &type_param.ident;
                    quote! { #ident }
                },
                syn::GenericParam::Lifetime(lifetime_param) => {
                    let lifetime = &lifetime_param.lifetime;
                    quote! { &#lifetime () }
                },
                syn::GenericParam::Const(_) => quote! { () },
            })
            .collect();
        let mut impl_where_clause: Option<syn::WhereClause> = where_clause.cloned();
        {
            let clause = impl_where_clause.get_or_insert_with(|| syn::parse_quote!(where));
            for param in &original_input.generics.params {
                if let syn::GenericParam::Type(type_param) = param {
                    let ident = &type_param.ident;
                    clause
                        .predicates
                        .push(syn::parse_quote!(#ident: ::core::str::FromStr));
                }
            }
        }
        quote! {
            pub struct #components_base_declarations_name #generics_decl(
                ::core::marker::PhantomData<(#(#phantom_args),*)>
            ) #where_clause;

            impl #impl_generics #components_base_declarations_name #ty_generics #impl_where_clause {
              #(#field_base_declarations_tokens)*
            }
        }
    } else {
        quote! {
            pub struct #components_base_declarations_name;

            impl #components_base_declarations_name {
              #(#field_base_declarations_tokens)*
            }
        }
    };

    let expanded = quote! {
        #value_holder_tokens
        #field_path_tokens
        #form_state_tokens
        #submit_alias_tokens
        #schema_export_tokens
        #components_holder_decl

        #shape_impl

        #components_base_decl
    };

    expanded
}

fn token_stream_contains_idents(tokens: &TokenStream, idents: &[syn::Ident]) -> bool {
    for tree in tokens.clone() {
        match tree {
            proc_macro2::TokenTree::Ident(ident) => {
                if idents.iter().any(|candidate| candidate == &ident) {
                    return true;
                }
            },
            proc_macro2::TokenTree::Group(group)
                if token_stream_contains_idents(&group.stream(), idents) =>
            {
                return true;
            },
            _ => {},
        }
    }
    false
}
