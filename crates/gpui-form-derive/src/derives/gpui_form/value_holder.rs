mod declaration;
mod koruma_attrs;
mod list_mutations;
mod reconstruction;

use heck::{ToShoutySnakeCase as _, ToSnakeCase as _};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeSet;
use syn::{DeriveInput, Type};

use crate::derives::gpui_form::structs::{
    ComponentField, FieldComposition, FieldOptionality, PhoneCountryRule, SerdeStructAttrs,
};
use crate::derives::gpui_form::utils::{extract_option_inner_type, extract_vec_inner_type};
use crate::derives::gpui_form::value_holder::declaration::holder_struct_tokens;
use crate::derives::gpui_form::value_holder::koruma_attrs::form_validator_definitions;
use crate::derives::gpui_form::value_holder::list_mutations::list_mutation_impl;
use crate::derives::gpui_form::value_holder::reconstruction::{
    from_source_impl, infallible_and_checked_conversions, skipped_fields_impl,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FieldStorage {
    OriginallyOptional,
    WrappedOption,
    Plain,
    Nested,
    List,
}

fn field_storage(field: &FieldOptionality) -> FieldStorage {
    match &field.composition {
        FieldComposition::Flat => {
            if field.was_optional {
                FieldStorage::OriginallyOptional
            } else if field.wrap_in_option {
                FieldStorage::WrappedOption
            } else {
                FieldStorage::Plain
            }
        },
        FieldComposition::Nested { .. } => FieldStorage::Nested,
        FieldComposition::List { .. } => FieldStorage::List,
    }
}

pub(crate) fn should_wrap(field: &FieldOptionality) -> bool {
    if field.skip {
        return false;
    }
    match field_storage(field) {
        FieldStorage::Plain => false,
        FieldStorage::OriginallyOptional | FieldStorage::WrappedOption => true,
        FieldStorage::Nested | FieldStorage::List => field.was_optional,
    }
}

pub(crate) fn form_base_type(field: &FieldOptionality) -> Type {
    match &field.composition {
        FieldComposition::Nested { holder } => {
            if let Some(override_type) = &field.override_type {
                extract_option_inner_type(override_type).1
            } else {
                holder.clone()
            }
        },
        FieldComposition::List {
            holder_item,
            is_nested: true,
            ..
        } => {
            if let Some(override_type) = &field.override_type {
                extract_option_inner_type(override_type).1
            } else {
                syn::parse_quote!(Vec<#holder_item>)
            }
        },
        FieldComposition::List { .. } => {
            if let Some(override_type) = &field.override_type {
                extract_option_inner_type(override_type).1
            } else {
                field.inner_type.clone()
            }
        },
        FieldComposition::Flat => {
            if let Some(override_type) = &field.override_type {
                extract_option_inner_type(override_type).1
            } else {
                field.inner_type.clone()
            }
        },
    }
}

/// Effective holder item type for a list field: when `type = Vec<Override>`
/// overrides the list type, the item is extracted from the overridden Vec.
pub(crate) fn effective_list_item_type(field: &FieldOptionality, fallback: &Type) -> Type {
    if let Some(override_type) = &field.override_type {
        let base = extract_option_inner_type(override_type).1;
        if let Some(inner) = extract_vec_inner_type(&base) {
            return inner;
        }
    }
    fallback.clone()
}

pub(crate) fn form_field_type_tokens(field: &FieldOptionality) -> TokenStream {
    let base_type = form_base_type(field);
    if should_wrap(field) {
        quote! { Option<#base_type> }
    } else {
        quote! { #base_type }
    }
}

fn apply_from_conversion(field: &FieldOptionality, value: TokenStream) -> TokenStream {
    if let Some(expr) = &field.from_expr {
        quote! { (#expr)(#value) }
    } else if field.override_type.is_some()
        || field.composition.is_nested()
        || field.composition.is_nested_list()
    {
        quote! { ::core::convert::From::from(#value) }
    } else {
        value
    }
}

fn apply_into_conversion(field: &FieldOptionality, value: TokenStream) -> TokenStream {
    if let Some(expr) = &field.into_expr {
        quote! { (#expr)(#value) }
    } else if field.override_type.is_some()
        || field.composition.is_nested()
        || field.composition.is_nested_list()
    {
        quote! { ::core::convert::From::from(#value) }
    } else {
        value
    }
}

fn needs_from_conversion(field: &FieldOptionality) -> bool {
    field.from_expr.is_some()
        || field.override_type.is_some()
        || field.composition.is_nested()
        || field.composition.is_nested_list()
}

fn needs_into_conversion(field: &FieldOptionality) -> bool {
    field.into_expr.is_some()
        || field.override_type.is_some()
        || field.composition.is_nested()
        || field.composition.is_nested_list()
}

/// Whole-field source-to-holder conversion: elementwise `From::from` for
/// nested lists, the single-value conversion everywhere else.
fn whole_from_conversion(field: &FieldOptionality, access: TokenStream) -> TokenStream {
    if (field.composition.is_nested_list()
        || (field.composition.is_list() && field.override_type.is_some()))
        && field.from_expr.is_none()
    {
        let element = apply_from_conversion(field, quote! { value });
        if field.was_optional {
            quote! { #access.map(|value| value.into_iter().map(|value| #element).collect()) }
        } else {
            quote! { #access.into_iter().map(|value| #element).collect() }
        }
    } else {
        apply_from_conversion(field, access)
    }
}

/// Whole-field holder-to-source conversion (mirror of
/// [`whole_from_conversion`]).
fn whole_into_conversion(field: &FieldOptionality, access: TokenStream) -> TokenStream {
    if (field.composition.is_nested_list()
        || (field.composition.is_list() && field.override_type.is_some()))
        && field.into_expr.is_none()
    {
        let element = apply_into_conversion(field, quote! { value });
        if field.was_optional {
            quote! { #access.map(|value| value.into_iter().map(|value| #element).collect()) }
        } else {
            quote! { #access.into_iter().map(|value| #element).collect() }
        }
    } else {
        apply_into_conversion(field, access)
    }
}

fn try_from_field_tokens(
    field: &FieldOptionality,
    source: TokenStream,
    error_type: &syn::Ident,
) -> TokenStream {
    let field_name = &field.field_name;
    let access = quote! { #source.#field_name };
    match field_storage(field) {
        FieldStorage::OriginallyOptional => optional_value_try_from(field, &access, error_type),
        FieldStorage::Nested if field.was_optional => {
            optional_value_try_from(field, &access, error_type)
        },
        FieldStorage::WrappedOption => wrapped_option_try_from(field, &access, error_type),
        FieldStorage::Plain | FieldStorage::Nested | FieldStorage::List => {
            let converted = whole_into_conversion(field, access);
            quote! {
                #field_name: #converted
            }
        },
    }
}

fn optional_value_try_from(
    field: &FieldOptionality,
    access: &TokenStream,
    _error_type: &syn::Ident,
) -> TokenStream {
    let field_name = &field.field_name;
    if needs_into_conversion(field) {
        let converted = apply_into_conversion(field, quote! { value });
        quote! {
            #field_name: #access.map(|value| #converted)
        }
    } else {
        quote! {
            #field_name: #access
        }
    }
}

fn wrapped_option_try_from(
    field: &FieldOptionality,
    access: &TokenStream,
    error_type: &syn::Ident,
) -> TokenStream {
    let field_name = &field.field_name;
    let field_name_str = field_name.to_string();
    if needs_into_conversion(field) {
        let converted = apply_into_conversion(field, quote! { value });
        quote! {
            #field_name: {
                let value = #access.ok_or(#error_type{
                    field_name: #field_name_str,
                    index: ::core::option::Option::None
                })?;
                #converted
            }
        }
    } else {
        quote! {
            #field_name: #access.ok_or(#error_type{
                field_name: #field_name_str,
                index: ::core::option::Option::None
            })?
        }
    }
}

fn generate_conversion_error_type(error_name: &syn::Ident) -> TokenStream {
    quote! {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct #error_name {
            pub field_name: &'static str,
            /// Failing list-item index for list-field conversion failures (`None` for whole-field failures).
            pub index: ::core::option::Option<usize>,
        }

        impl ::core::fmt::Display for #error_name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                match self.index {
                    ::core::option::Option::Some(index) => write!(
                        f,
                        "Failed to convert item {} of field '{}'",
                        index, self.field_name
                    ),
                    ::core::option::Option::None => write!(
                        f,
                        "Failed to unwrap an Option for field '{}', found None",
                        self.field_name
                    ),
                }
            }
        }

        impl ::core::error::Error for #error_name {}
    }
}

fn unwrap_expr(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Group(group) => unwrap_expr(&group.expr),
        syn::Expr::Paren(paren) => unwrap_expr(&paren.expr),
        _ => expr,
    }
}

fn should_wrap_default_into(expr: &syn::Expr) -> bool {
    matches!(unwrap_expr(expr), syn::Expr::Lit(_))
}

fn default_expr_for_original(expr: &syn::Expr) -> TokenStream {
    let expr_tokens = quote! { #expr };
    if should_wrap_default_into(expr) {
        quote! { ::core::convert::Into::into(#expr_tokens) }
    } else {
        expr_tokens
    }
}

fn unwrap_some_call(expr: &syn::Expr) -> &syn::Expr {
    match unwrap_expr(expr) {
        syn::Expr::Call(call)
            if call.args.len() == 1
                && matches!(&*call.func, syn::Expr::Path(path) if path.path.get_ident().is_some_and(|ident| ident == "Some")) =>
        {
            &call.args[0]
        },
        _ => expr,
    }
}

fn inner_type_is_option(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(type_path) if type_path.path.segments.last().is_some_and(|segment| segment.ident == "Option"))
}

fn holder_level_default<'a>(
    field: &FieldOptionality,
    default_expr: &'a syn::Expr,
) -> &'a syn::Expr {
    if field.was_optional && !inner_type_is_option(&field.inner_type) {
        unwrap_some_call(default_expr)
    } else {
        default_expr
    }
}

fn generate_default_impl(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    struct_name: &syn::Ident,
) -> TokenStream {
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let default_fields: Vec<TokenStream> = fields
        .iter()
        .filter(|f| !f.skip)
        .map(|f| {
            let field_name = &f.field_name;
            if let Some(default_expr) = &f.default_expr {
                let default_original =
                    default_expr_for_original(holder_level_default(f, default_expr));
                let default_value = if (f.composition.is_nested_list()
                    || (f.composition.is_list() && f.override_type.is_some()))
                    && f.from_expr.is_none()
                {
                    let element = apply_from_conversion(f, quote! { value });
                    quote! { (#default_original).into_iter().map(|value| #element).collect() }
                } else {
                    apply_from_conversion(f, default_original)
                };
                if should_wrap(f) {
                    quote! {
                        #field_name: Some(#default_value)
                    }
                } else {
                    quote! {
                        #field_name: #default_value
                    }
                }
            } else if should_wrap(f) {
                quote! {
                    #field_name: None
                }
            } else {
                quote! {
                    #field_name: ::core::default::Default::default()
                }
            }
        })
        .collect();

    quote! {
        impl #impl_generics ::core::default::Default for #struct_name #ty_generics #where_clause {
            fn default() -> Self {
                Self {
                    #(#default_fields),*
                }
            }
        }
    }
}

fn optional_value_to_wrapped(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;
    if needs_from_conversion(field) {
        let converted = apply_from_conversion(field, quote! { value });
        quote! {
            #field_name: from.#field_name.map(|value| #converted)
        }
    } else {
        quote! {
            #field_name: from.#field_name
        }
    }
}

fn optional_value_from_wrapped(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;
    if needs_into_conversion(field) {
        let converted = apply_into_conversion(field, quote! { value });
        quote! {
            #field_name: from.#field_name.map(|value| #converted)
        }
    } else {
        quote! {
            #field_name: from.#field_name
        }
    }
}

fn optional_value_present_json(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;
    let field_name_str = field_name.to_string();
    if needs_into_conversion(field) && field.composition.is_flat() {
        let converted = apply_into_conversion(field, quote! { value });
        quote! {
            let converted = self.#field_name.clone().map(|value| #converted);
            if converted.is_some() {
                entries.push(format!(
                    "\"{}\":\"{}\"",
                    #field_name_str,
                    Self::escape_json_string(&format!("{:?}", converted))
                ));
            }
        }
    } else {
        quote! {
            if self.#field_name.is_some() {
                entries.push(format!(
                    "\"{}\":\"{}\"",
                    #field_name_str,
                    Self::escape_json_string(&format!("{:?}", &self.#field_name))
                ));
            }
        }
    }
}

fn generate_to_wrapped_field(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;

    match field_storage(field) {
        FieldStorage::OriginallyOptional => optional_value_to_wrapped(field),
        FieldStorage::Nested if field.was_optional => optional_value_to_wrapped(field),
        FieldStorage::WrappedOption => {
            if let Some(default_expr) = &field.default_expr {
                let default_original = default_expr_for_original(default_expr);
                let original_type = &field.original_type;
                if needs_from_conversion(field) {
                    let converted = apply_from_conversion(field, quote! { value });
                    quote! {
                        #field_name: {
                            let value = from.#field_name;
                            let default_original: #original_type = #default_original;
                            if value == default_original {
                                None
                            } else {
                                Some(#converted)
                            }
                        }
                    }
                } else {
                    quote! {
                        #field_name: {
                            let value = from.#field_name;
                            let default_original: #original_type = #default_original;
                            if value == default_original {
                                None
                            } else {
                                Some(value)
                            }
                        }
                    }
                }
            } else if needs_from_conversion(field) {
                let converted = apply_from_conversion(field, quote! { value });
                quote! {
                    #field_name: {
                        let value = from.#field_name;
                        Some(#converted)
                    }
                }
            } else {
                quote! {
                    #field_name: Some(from.#field_name)
                }
            }
        },
        FieldStorage::Plain | FieldStorage::Nested | FieldStorage::List => {
            let converted = whole_from_conversion(field, quote! { from.#field_name });
            quote! {
                #field_name: #converted
            }
        },
    }
}

fn generate_from_wrapped_field(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;

    match field_storage(field) {
        FieldStorage::OriginallyOptional => optional_value_from_wrapped(field),
        FieldStorage::Nested if field.was_optional => optional_value_from_wrapped(field),
        FieldStorage::WrappedOption => {
            if let Some(default_expr) = &field.default_expr {
                let default_original = default_expr_for_original(default_expr);
                if needs_into_conversion(field) {
                    let converted = apply_into_conversion(field, quote! { value });
                    quote! {
                        #field_name: from.#field_name
                            .map(|value| #converted)
                            .unwrap_or(#default_original)
                    }
                } else {
                    quote! {
                        #field_name: from.#field_name.unwrap_or(#default_original)
                    }
                }
            } else if needs_into_conversion(field) {
                let converted = apply_into_conversion(field, quote! { value });
                quote! {
                    #field_name: from.#field_name
                        .map(|value| #converted)
                        .unwrap_or_default()
                }
            } else {
                quote! {
                    #field_name: from.#field_name.unwrap_or_default()
                }
            }
        },
        FieldStorage::Plain | FieldStorage::Nested | FieldStorage::List => {
            let converted = whole_into_conversion(field, quote! { from.#field_name });
            quote! {
                #field_name: #converted
            }
        },
    }
}

fn generate_present_fields_json_entry(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;
    let field_name_str = field_name.to_string();

    match field_storage(field) {
        FieldStorage::OriginallyOptional => optional_value_present_json(field),
        FieldStorage::Nested if field.was_optional => optional_value_present_json(field),
        FieldStorage::List if field.was_optional => optional_value_present_json(field),
        FieldStorage::WrappedOption => {
            if needs_into_conversion(field) {
                let converted = apply_into_conversion(field, quote! { value });
                quote! {
                    if let Some(value) = self.#field_name.clone() {
                        let converted = #converted;
                        entries.push(format!(
                            "\"{}\":\"{}\"",
                            #field_name_str,
                            Self::escape_json_string(&format!("{:?}", converted))
                        ));
                    }
                }
            } else {
                quote! {
                    if let Some(value) = self.#field_name.as_ref() {
                        entries.push(format!(
                            "\"{}\":\"{}\"",
                            #field_name_str,
                            Self::escape_json_string(&format!("{:?}", value))
                        ));
                    }
                }
            }
        },
        FieldStorage::Plain | FieldStorage::Nested | FieldStorage::List => {
            if needs_into_conversion(field) && field.composition.is_flat() {
                let converted = apply_into_conversion(field, quote! { value });
                quote! {
                    let value = self.#field_name.clone();
                    let converted = #converted;
                    entries.push(format!(
                        "\"{}\":\"{}\"",
                        #field_name_str,
                        Self::escape_json_string(&format!("{:?}", converted))
                    ));
                }
            } else {
                quote! {
                    entries.push(format!(
                        "\"{}\":\"{}\"",
                        #field_name_str,
                        Self::escape_json_string(&format!("{:?}", &self.#field_name))
                    ));
                }
            }
        },
    }
}

pub fn parse_field_default(field: &ComponentField) -> Option<syn::Expr> {
    field.default.as_ref().map(|expr| expr.0.clone())
}

/// Generates the `<Name>FormValueHolder` struct and impls. Returns the emitted
/// tokens, the fields given a synthetic `RequiredValidation`, and
/// `needs_koruma_derive` — the gate downstream emitters must key on.
pub fn generate_value_holder(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    enable_koruma: bool,
    enable_koruma_fluent: bool,
    struct_serde: Option<&SerdeStructAttrs>,
) -> (TokenStream, Vec<String>, bool) {
    let has_skipped_fields = fields.iter().any(|f| f.skip);
    let fields_requiring_required: Vec<String> = fields
        .iter()
        .filter(|f| f.needs_required_validation())
        .map(|f| f.field_name.to_string())
        .collect();
    let needs_koruma_derive = enable_koruma;

    let original_ident = &original_input.ident;
    let wrapped_ident = format_ident!("{}FormValueHolder", original_ident);
    let conversion_error_ident = format_ident!("{}ConversionError", wrapped_ident);
    let conversion_error_type = generate_conversion_error_type(&conversion_error_ident);
    let validator_definitions =
        needs_koruma_derive.then(|| form_validator_definitions(original_ident, fields));
    let holder_struct = holder_struct_tokens(
        original_input,
        fields,
        enable_koruma,
        enable_koruma_fluent,
        struct_serde,
    );
    let from_source = from_source_impl(original_input, fields, &wrapped_ident);
    let reconstruction = if has_skipped_fields {
        skipped_fields_impl(
            original_input,
            fields,
            &wrapped_ident,
            &conversion_error_ident,
        )
    } else {
        infallible_and_checked_conversions(
            original_input,
            fields,
            &wrapped_ident,
            &conversion_error_ident,
        )
    };
    let list_mutations = list_mutation_impl(original_input, fields, &wrapped_ident);
    let i18n_impl = enable_koruma_fluent.then(|| generate_koruma_i18n_impl(original_input, fields));
    let field_errors_impl = needs_koruma_derive
        .then(|| crate::derives::gpui_form::errors::generate_field_errors(original_input, fields));
    let default_impl = has_custom_defaults(fields)
        .then(|| generate_default_impl(original_input, fields, &wrapped_ident));

    let tokens = quote! {
        #conversion_error_type
        #validator_definitions
        #holder_struct

        #from_source

        #reconstruction

        #list_mutations

        #i18n_impl

        #field_errors_impl

        #default_impl
    };

    (tokens, fields_requiring_required, needs_koruma_derive)
}

fn has_custom_defaults(fields: &[FieldOptionality]) -> bool {
    fields.iter().any(|f| !f.skip && f.default_expr.is_some())
}

pub fn validation_issue_key_for_kind(kind: &str) -> String {
    if kind.ends_with("FormRequiredIfValidation") {
        return "validation.required".to_string();
    }
    if kind.ends_with("FormPhoneCountryValidation") {
        return "validation.phone_number".to_string();
    }
    if kind.ends_with("FormNestedListValidation") {
        return "validation.invalid".to_string();
    }
    let stem = kind.strip_suffix("Validation").unwrap_or(kind);
    format!("validation.{}", stem.to_snake_case())
}

fn default_elided_as_holder_none(field: &FieldOptionality) -> Option<TokenStream> {
    if !should_wrap(field) || field.was_optional {
        return None;
    }
    field
        .default_expr
        .as_ref()
        .map(|expr| apply_from_conversion(field, default_expr_for_original(expr)))
}

fn phone_validator_builder_tokens(
    rule: &PhoneCountryRule,
    fields: &[FieldOptionality],
    reject_blank: bool,
) -> TokenStream {
    let validator = rule.validator();
    match rule {
        PhoneCountryRule::Sibling {
            field,
            sibling_wrapped: true,
            ..
        } => {
            let sibling_default = fields
                .iter()
                .find(|candidate| !candidate.skip && candidate.field_name == *field)
                .and_then(default_elided_as_holder_none);
            if let Some(default) = sibling_default {
                let default_country = default.clone();
                quote! {
                    #validator::<_>::builder()
                        .reject_blank(#reject_blank)
                        .maybe_country({
                            match self.#field.as_ref() {
                                ::core::option::Option::Some(value) => ::core::option::Option::Some(
                                    ::gpui_form::phone::PhoneCountry::phone_country_id(value)
                                ),
                                ::core::option::Option::None => ::core::option::Option::Some(
                                    ::gpui_form::phone::PhoneCountry::phone_country_id(&(#default_country))
                                ),
                            }
                        })
                        .label({
                            match self.#field.as_ref() {
                                ::core::option::Option::Some(value) =>
                                    ::gpui_form::phone::PhoneCountry::phone_country_label(value),
                                ::core::option::Option::None =>
                                    ::gpui_form::phone::PhoneCountry::phone_country_label(&(#default)),
                            }
                        })
                }
            } else {
                quote! {
                    #validator::<_>::builder()
                        .reject_blank(#reject_blank)
                        .maybe_country(
                            self.#field
                                .as_ref()
                                .map(::gpui_form::phone::PhoneCountry::phone_country_id)
                        )
                        .label(
                            self.#field
                                .as_ref()
                                .map(::gpui_form::phone::PhoneCountry::phone_country_label)
                                .unwrap_or_default()
                        )
                }
            }
        },
        PhoneCountryRule::Sibling {
            field,
            sibling_wrapped: false,
            ..
        } => quote! {
            #validator::<_>::builder()
                .reject_blank(#reject_blank)
                .maybe_country(::core::option::Option::Some(
                    ::gpui_form::phone::PhoneCountry::phone_country_id(&self.#field)
                ))
                .label(::gpui_form::phone::PhoneCountry::phone_country_label(&self.#field))
        },
        PhoneCountryRule::StaticRegion { region, .. } => quote! {
            #validator::<_>::builder()
                .reject_blank(#reject_blank)
                .maybe_country(::gpui_form::phone::parse_phone_country_code(#region))
                .label(::std::string::String::from(#region))
        },
        PhoneCountryRule::Global { .. } => quote! {
            #validator::<_>::builder()
                .reject_blank(#reject_blank)
                .maybe_country(::core::option::Option::None)
                .label(::std::string::String::new())
        },
    }
}

fn generate_phone_country_validator(validator: &syn::Ident) -> TokenStream {
    quote! {
        /// Cross-field phone-country validator desugared from
        /// `component(phone_input(country = <field>))` /
        /// `component(phone_input(region = "XX"))`.
        #[doc(hidden)]
        #[derive(Clone, Debug)]
        #[::koruma::validator]
        pub struct #validator<T> {
            /// Selected country captured per validation run (`None` falls
            /// back to global validation).
            country: ::core::option::Option<::gpui_form::phone::country::Id>,
            /// User-facing country label for error messages.
            label: ::std::string::String,
            /// Reject blank-but-present values (required `String` phones).
            reject_blank: bool,
            /// Presence-only slot; never captured — the validated value
            /// arrives as `validate`'s argument.
            #[koruma(value, skip_capture)]
            actual: ::core::option::Option<T>,
        }

        impl<T: ::core::convert::AsRef<str>> ::koruma::Validate<::core::option::Option<T>>
            for #validator<T>
        {
            fn validate(&self, value: &::core::option::Option<T>) -> bool {
                match value {
                    ::core::option::Option::None => true,
                    ::core::option::Option::Some(raw) => {
                        if self.reject_blank
                            && <T as ::core::convert::AsRef<str>>::as_ref(raw)
                                .trim()
                                .is_empty()
                        {
                            return false;
                        }
                        ::gpui_form::phone::validate_phone_number_for_optional_country(
                            ::core::option::Option::Some(raw),
                            self.country,
                            &self.label,
                        )
                    },
                }
            }
        }

        impl<T: ::core::convert::AsRef<str>> ::koruma::Validate<T> for #validator<T> {
            fn validate(&self, value: &T) -> bool {
                if self.reject_blank
                    && <T as ::core::convert::AsRef<str>>::as_ref(value)
                        .trim()
                        .is_empty()
                {
                    return false;
                }
                ::gpui_form::phone::validate_phone_number_for_optional_country(
                    Some(value),
                    self.country,
                    &self.label,
                )
            }
        }

        impl<T> ::core::fmt::Display for #validator<T> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str("Not a valid phone number.")
            }
        }
    }
}

fn generate_nested_list_validator(validator: &syn::Ident) -> TokenStream {
    quote! {
        /// Per-item nested validation desugared from
        /// `component(list(item = nested))` with `#[koruma(nested)]`
        /// (koruma cannot expand `#[koruma(nested)]` on a `Vec` field).
        #[doc(hidden)]
        #[derive(Clone, Debug)]
        #[::koruma::validator]
        pub struct #validator<V> {
            #[koruma(value)]
            actual: V,
        }

        impl<H: ::koruma::ValidateExt> ::koruma::Validate<::std::vec::Vec<H>>
            for #validator<::std::vec::Vec<H>>
        {
            fn validate(&self, value: &::std::vec::Vec<H>) -> bool {
                value
                    .iter()
                    .all(|item| <H as ::koruma::ValidateExt>::validate(item).is_ok())
            }
        }

        impl<V> ::core::fmt::Display for #validator<V> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str("One or more entries are invalid.")
            }
        }
    }
}

fn generate_required_if_validator(validator: &syn::Ident) -> TokenStream {
    quote! {
        /// Conditional-required validator desugared from `#[gpui_form(required_if = <field>)]`.
        #[doc(hidden)]
        #[derive(Clone, Debug)]
        #[::koruma::validator]
        pub struct #validator<T> {
            /// Whether the controlling sibling field makes the value required (captured per validation run).
            when: bool,
            /// Presence-only slot; never captured — the validated value arrives as `validate`'s argument.
            #[koruma(value, skip_capture)]
            actual: ::core::option::Option<T>,
        }

        impl<T> ::koruma::Validate<::core::option::Option<T>>
            for #validator<::core::option::Option<T>>
        {
            fn validate(&self, value: &::core::option::Option<T>) -> bool {
                ::gpui_form::core::required_when(self.when, value.is_some())
            }
        }

        impl<T> ::core::fmt::Display for #validator<T> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str("This field is required.")
            }
        }
    }
}

fn generate_koruma_i18n_impl(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
) -> TokenStream {
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let wrapped_ident = format_ident!("{}FormValueHolder", original_input.ident);
    let form_key = original_input.ident.to_string().to_snake_case();
    let prefix_const = format_ident!(
        "{}_I18N_KEY_PREFIX",
        original_input.ident.to_string().to_shouty_snake_case()
    );

    let label_consts = fields.iter().filter(|f| !f.skip).map(|f| {
        let field = f.field_name.to_string();
        let const_ident = format_ident!("{}_LABEL_KEY", field.to_shouty_snake_case());
        let key = format!("{form_key}.{field}_label");
        quote! { pub const #const_ident: &'static str = #key; }
    });

    let mut kinds: BTreeSet<String> = fields
        .iter()
        .filter(|f| !f.skip)
        .flat_map(|f| {
            f.validation
                .field_validators
                .iter()
                .chain(f.validation.element_validators.iter())
                .map(|v| v.name().to_string())
        })
        .collect();
    if fields.iter().any(|f| f.needs_required_validation()) {
        kinds.insert("RequiredValidation".to_string());
    }
    for f in fields.iter().filter(|f| !f.skip) {
        if let Some(rule) = &f.required_if {
            kinds.insert(rule.validator.to_string());
        }
        if let Some(rule) = &f.phone_country {
            kinds.insert(rule.validator().to_string());
        }
        if f.composition.is_nested_list() && f.validation.is_nested {
            kinds.insert(format!("{}FormNestedListValidation", original_input.ident));
        }
    }

    let kind_arms = kinds.iter().map(|kind| {
        let key = validation_issue_key_for_kind(kind);
        quote! { #kind => #key, }
    });

    quote! {
        impl #impl_generics #wrapped_ident #ty_generics #where_clause {
            pub const #prefix_const: &'static str = #form_key;
            #(#label_consts)*

            pub fn validation_issue_key(kind: &str) -> &'static str {
                match kind {
                    #(#kind_arms)*
                    _ => "validation.invalid",
                }
            }

            pub fn localized_validation_issue(kind: &str) -> ::std::borrow::Cow<'static, str> {
                let key = Self::validation_issue_key(kind);
                ::rust_i18n::t!(key)
            }
        }
    }
}
