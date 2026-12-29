mod adapter_generics;
mod facade;
mod list_methods;
mod patch;
mod patch_serde;
mod validation;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident};

use crate::derives::gpui_form::form_state::facade::facade_tokens;
use crate::derives::gpui_form::form_state::patch::patch_tokens;
use crate::derives::gpui_form::form_state::patch_serde::patch_adapter_helpers;
use crate::derives::gpui_form::structs::{FieldOptionality, SerdeStructAttrs};

struct FormStateNames {
    original: Ident,
    holder: Ident,
    path: Ident,
    state: Ident,
    patch: Ident,
    errors: Ident,
    error_enum: Ident,
    double_option_helper: Ident,
}

impl FormStateNames {
    fn new(original_ident: &Ident) -> Self {
        Self {
            original: original_ident.clone(),
            holder: format_ident!("{}FormValueHolder", original_ident),
            path: format_ident!("{}FormPath", original_ident),
            state: format_ident!("{}FormState", original_ident),
            patch: format_ident!("{}FormPatch", original_ident),
            errors: format_ident!("{}FormFieldErrors", original_ident),
            error_enum: format_ident!("{}FormFieldError", original_ident),
            double_option_helper: format_ident!(
                "__gpui_form_patch_de_double_option_{}",
                original_ident
            ),
        }
    }
}

fn path_ctor_ident(field: &FieldOptionality) -> Ident {
    let field_name = &field.field_name;
    if field.composition.is_flat() {
        field_name.clone()
    } else {
        format_ident!("{}_root", field_name)
    }
}

/// Generates `<Name>FormState` and `<Name>FormPatch` for one form, spliced into
/// the derive output. `enable_validation` gates the koruma validation cache and
/// its methods; callers pass the holder's `needs_koruma_derive` gate, non-generic only.
pub fn generate_form_state(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    enable_validation: bool,
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    let names = FormStateNames::new(&original_input.ident);
    let generics = &original_input.generics;
    let non_skipped: Vec<&FieldOptionality> = fields.iter().filter(|f| !f.skip).collect();

    let adapter_helpers = patch_adapter_helpers(&names, generics, &non_skipped, struct_serde);
    let patch = patch_tokens(&names, generics, &non_skipped, struct_serde);
    let facade = facade_tokens(&names, generics, &non_skipped, enable_validation);

    quote! {
        #adapter_helpers
        #patch
        #facade
    }
}
