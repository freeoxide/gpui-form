use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

use crate::derives::gpui_form::koruma::validator_use_to_tokens;
use crate::derives::gpui_form::structs::{FieldOptionality, RequiredIfRule};
use crate::derives::gpui_form::value_holder::{
    default_elided_as_holder_none, generate_nested_list_validator,
    generate_phone_country_validator, generate_required_if_validator,
    phone_validator_builder_tokens,
};

fn nested_list_validator_ident(original_ident: &Ident) -> Ident {
    format_ident!("{}FormNestedListValidation", original_ident)
}

fn validates_nested_list(field: &FieldOptionality) -> bool {
    field.composition.is_nested_list() && field.validation.is_nested
}

pub(super) fn form_validator_definitions(
    original_ident: &Ident,
    fields: &[FieldOptionality],
) -> TokenStream {
    let required_if_validator = fields
        .iter()
        .filter(|f| !f.skip)
        .find_map(|f| f.required_if.as_ref().map(|rule| &rule.validator))
        .map(generate_required_if_validator);
    let phone_validator = fields
        .iter()
        .filter(|f| !f.skip)
        .find_map(|f| f.phone_country.as_ref().map(|rule| rule.validator()))
        .map(generate_phone_country_validator);
    let nested_list_validator = fields
        .iter()
        .any(|f| !f.skip && validates_nested_list(f))
        .then(|| generate_nested_list_validator(&nested_list_validator_ident(original_ident)));

    quote! {
        #required_if_validator
        #phone_validator
        #nested_list_validator
    }
}

pub(super) fn field_koruma_attr(
    original_ident: &Ident,
    fields: &[FieldOptionality],
    field: &FieldOptionality,
) -> Option<TokenStream> {
    let mut items: Vec<TokenStream> = Vec::new();
    if field.validation.is_nested && !validates_nested_list(field) {
        items.push(quote! { nested });
    }
    if field.validation.is_newtype {
        items.push(quote! { newtype });
    }
    items.extend(validator_items(original_ident, fields, field));

    (!items.is_empty()).then(|| quote! { #[koruma(#(#items),*)] })
}

fn validator_items(
    original_ident: &Ident,
    fields: &[FieldOptionality],
    field: &FieldOptionality,
) -> Vec<TokenStream> {
    let mut koruma_items: Vec<TokenStream> = Vec::new();

    if field.needs_required_validation() {
        koruma_items.push(quote! {
            koruma_collection::general::RequiredValidation::<Option<_>>
        });
    }

    if let Some(rule) = &field.required_if {
        koruma_items.push(required_if_item(rule, fields));
    }

    if let Some(rule) = &field.phone_country {
        koruma_items.push(phone_validator_builder_tokens(
            rule,
            fields,
            field.needs_required_validation(),
        ));
    }

    koruma_items.extend(
        field
            .validation
            .field_validators
            .iter()
            .map(|validator| validator_use_to_tokens(validator, !field.was_optional)),
    );
    koruma_items.extend(element_validator_items(field));

    if validates_nested_list(field) {
        let nested_list_validator = nested_list_validator_ident(original_ident);
        koruma_items.push(quote! {
            #nested_list_validator::<_>
        });
    }

    koruma_items
}

fn required_if_item(rule: &RequiredIfRule, fields: &[FieldOptionality]) -> TokenStream {
    let validator = &rule.validator;
    let sibling_default = fields
        .iter()
        .find(|sibling| !sibling.skip && sibling.field_name == rule.sibling)
        .and_then(default_elided_as_holder_none);
    let when = rule
        .condition
        .when_argument_tokens(&rule.sibling, sibling_default);
    quote! {
        #validator::<Option<_>>.when(#when)
    }
}

fn element_validator_items(field: &FieldOptionality) -> impl Iterator<Item = TokenStream> {
    field.validation.element_validators.iter().map(|validator| {
        let tokens = validator_use_to_tokens(validator, false);
        if field.composition.is_list() {
            quote! { each(#tokens) }
        } else {
            tokens
        }
    })
}
