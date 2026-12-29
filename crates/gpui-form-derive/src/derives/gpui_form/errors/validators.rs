use heck::ToSnakeCase as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

use crate::derives::gpui_form::structs::FieldOptionality;
use crate::derives::gpui_form::value_holder::validation_issue_key_for_kind;

pub(super) struct MirroredValidator {
    pub(super) getter: Ident,
    key: String,
}

fn snake_path(path: &syn::Path) -> String {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string().to_snake_case())
        .collect::<Vec<_>>()
        .join("_")
}

#[derive(Default)]
struct ValidatorNames {
    names: Vec<String>,
    fallbacks: Vec<String>,
}

impl ValidatorNames {
    fn push_required(&mut self, field: &FieldOptionality) {
        if field.needs_required_validation() {
            self.names.push("RequiredValidation".to_string());
            self.fallbacks
                .push("koruma_collection_general_required_validation".to_string());
        }
    }

    fn push_synthetic(&mut self, field: &FieldOptionality) {
        if let Some(rule) = &field.required_if {
            let name = rule.validator.to_string();
            self.fallbacks.push(name.to_snake_case());
            self.names.push(name);
        }
        if let Some(rule) = &field.phone_country {
            let name = rule.validator().to_string();
            self.fallbacks.push(name.to_snake_case());
            self.names.push(name);
        }
    }

    fn disambiguate(self) -> Vec<MirroredValidator> {
        let Self { names, fallbacks } = self;
        let snake_names: Vec<String> = names.iter().map(|n| n.to_snake_case()).collect();
        let mut mirrored = Vec::with_capacity(names.len());
        for (index, name) in names.iter().enumerate() {
            let simple = &snake_names[index];
            let getter = if snake_names.iter().filter(|n| *n == simple).count() > 1 {
                &fallbacks[index]
            } else {
                simple
            };
            mirrored.push(MirroredValidator {
                getter: format_ident!("{getter}"),
                key: validation_issue_key_for_kind(name),
            });
        }
        mirrored
    }
}

pub(super) fn mirrored_validators(field: &FieldOptionality) -> Vec<MirroredValidator> {
    let mut validator_names = ValidatorNames::default();
    validator_names.push_required(field);
    for validator in field
        .validation
        .field_validators
        .iter()
        .chain(field.validation.element_validators.iter())
    {
        validator_names.names.push(validator.name().to_string());
        validator_names
            .fallbacks
            .push(snake_path(&validator.validator));
    }
    validator_names.push_synthetic(field);
    validator_names.disambiguate()
}

pub(super) fn mirrored_field_validators(field: &FieldOptionality) -> Vec<MirroredValidator> {
    let mut validator_names = ValidatorNames::default();
    validator_names.push_required(field);
    for validator in field.validation.field_validators.iter() {
        validator_names.names.push(validator.name().to_string());
        validator_names
            .fallbacks
            .push(snake_path(&validator.validator));
    }
    validator_names.push_synthetic(field);
    validator_names.disambiguate()
}

pub(super) fn mirrored_element_validators(field: &FieldOptionality) -> Vec<MirroredValidator> {
    ValidatorNames {
        names: field
            .validation
            .element_validators
            .iter()
            .map(|validator| validator.name().to_string())
            .collect(),
        fallbacks: field
            .validation
            .element_validators
            .iter()
            .map(|validator| snake_path(&validator.validator))
            .collect(),
    }
    .disambiguate()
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
