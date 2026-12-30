use heck::ToSnakeCase as _;
use koruma_derive_core::ParsedValidatorUse;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

use crate::derives::gpui_form::structs::FieldOptionality;
use crate::derives::gpui_form::value_holder::validation_issue_key_for_kind;

pub(super) struct MirroredValidator {
    pub(super) getter: Ident,
    key: String,
}

impl MirroredValidator {
    fn generated(kind: &str) -> Self {
        Self {
            getter: format_ident!("{}", kind.to_snake_case()),
            key: validation_issue_key_for_kind(kind),
        }
    }

    fn mirrored(validator: &ParsedValidatorUse) -> Self {
        let kind = validator.validator().name().to_string();
        let generated = Self::generated(&kind);
        match validator.label() {
            Some(label) => Self {
                getter: label.ident().clone(),
                ..generated
            },
            None => generated,
        }
    }
}

pub(super) fn mirrored_validators(field: &FieldOptionality) -> Vec<MirroredValidator> {
    let mut validators = mirrored_field_validators(field);
    validators.extend(mirrored_element_validators(field));
    validators
}

pub(super) fn mirrored_field_validators(field: &FieldOptionality) -> Vec<MirroredValidator> {
    let mut validators = Vec::new();
    if field.needs_required_validation() {
        validators.push(MirroredValidator::generated("RequiredValidation"));
    }
    validators.extend(
        field
            .validation
            .field_validators
            .iter()
            .map(MirroredValidator::mirrored),
    );
    if let Some(rule) = &field.required_if {
        validators.push(MirroredValidator::generated(&rule.validator.to_string()));
    }
    if let Some(rule) = &field.phone_country {
        validators.push(MirroredValidator::generated(&rule.validator().to_string()));
    }
    validators
}

pub(super) fn mirrored_element_validators(field: &FieldOptionality) -> Vec<MirroredValidator> {
    field
        .validation
        .element_validators
        .iter()
        .map(MirroredValidator::mirrored)
        .collect()
}

pub(super) fn field_key_checks(
    receiver: &TokenStream,
    validators: &[MirroredValidator],
) -> TokenStream {
    let checks = validators.iter().map(|v| {
        let getter = &v.getter;
        let key = &v.key;
        quote! {
            if #receiver.#getter().is_some() {
                keys.push(#key);
            }
        }
    });
    quote! { #(#checks)* }
}

pub(super) fn element_key_checks(
    receiver: &TokenStream,
    validators: &[MirroredValidator],
) -> TokenStream {
    let checks = validators.iter().map(|v| {
        let getter = &v.getter;
        let key = &v.key;
        quote! {
            if #receiver.element_errors().iter().any(|(_, e)| e.#getter().is_some()) {
                keys.push(#key);
            }
        }
    });
    quote! { #(#checks)* }
}
