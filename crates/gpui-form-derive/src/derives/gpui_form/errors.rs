mod emit;
mod list_slot;
mod nested_list_slot;
mod slots;
mod validators;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident};

use crate::derives::gpui_form::errors::emit::error_map_tokens;
use crate::derives::gpui_form::errors::slots::{FieldSlot, field_slot};
use crate::derives::gpui_form::structs::FieldOptionality;

struct FormErrorNames {
    original: Ident,
    holder: Ident,
    path: Ident,
    errors: Ident,
    error_enum: Ident,
    koruma_error: Ident,
}

impl FormErrorNames {
    fn new(original_ident: &Ident) -> Self {
        let holder_ident = format_ident!("{}FormValueHolder", original_ident);
        Self {
            original: original_ident.clone(),
            path: format_ident!("{}FormPath", original_ident),
            errors: format_ident!("{}FormFieldErrors", original_ident),
            error_enum: format_ident!("{}FormFieldError", original_ident),
            koruma_error: format_ident!("{}KorumaValidationError", holder_ident),
            holder: holder_ident,
        }
    }
}

pub(crate) fn participates_in_field_errors(field: &FieldOptionality) -> bool {
    !field.skip
        && (field.needs_required_validation()
            || !field.validation.field_validators.is_empty()
            || !field.validation.element_validators.is_empty()
            || field.validation.is_newtype
            || field.validation.is_nested
            || (field.composition.is_nested_list() && field.validation.is_nested)
            || field.phone_country.is_some()
            || field.required_if.is_some())
}

/// Generates `<Name>FormFieldErrors`, `<Name>FormFieldError<'a>`, and the
/// holder's `validate_fields()`. Returns an empty stream for generic source
/// structs.
pub fn generate_field_errors(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
) -> TokenStream {
    if !original_input.generics.params.is_empty() {
        return quote! {};
    }

    let names = FormErrorNames::new(&original_input.ident);
    let slots: Vec<FieldSlot> = fields
        .iter()
        .filter(|f| participates_in_field_errors(f))
        .map(|f| field_slot(&names, f))
        .collect();

    error_map_tokens(&names, &slots, &original_input.generics)
}
