use heck::ToUpperCamelCase as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

use crate::derives::gpui_form::errors::FormErrorNames;
use crate::derives::gpui_form::errors::slots::{FieldSlot, SlotRouting, non_empty_error_clone};
use crate::derives::gpui_form::errors::validators::{
    element_key_checks, field_key_checks, mirrored_element_validators, mirrored_field_validators,
};
use crate::derives::gpui_form::structs::FieldOptionality;

pub(super) fn list_slot(
    names: &FormErrorNames,
    field: &FieldOptionality,
    element_error: &Ident,
    has_element_validators: bool,
) -> FieldSlot {
    let holder_ident = &names.holder;
    let name = &field.field_name;
    let wrapper_ident = format_ident!(
        "{}{}KorumaValidationError",
        holder_ident,
        name.to_string().to_upper_camel_case()
    );

    let mut slot = FieldSlot::new(
        name,
        quote! { #wrapper_ident },
        non_empty_error_clone(name),
        list_issue_keys(field),
        SlotRouting::List {
            indexed: has_element_validators,
        },
    );
    if has_element_validators {
        slot.accessors
            .push(list_element_accessor(name, element_error));
        slot.failing_push = Some(list_failing_push(names, name, &slot.variant));
    }
    slot
}

fn list_issue_keys(field: &FieldOptionality) -> TokenStream {
    let field_validators = mirrored_field_validators(field);
    let element_mirrored = mirrored_element_validators(field);
    if field_validators.is_empty() && element_mirrored.is_empty() {
        return quote! { Vec::new() };
    }
    let field_checks = field_key_checks(&quote! { field }, &field_validators);
    let element_checks = element_key_checks(&quote! { field }, &element_mirrored);
    quote! {
        let mut keys = Vec::new();
        #field_checks
        #element_checks
        keys
    }
}

fn list_element_accessor(name: &Ident, element_error: &Ident) -> TokenStream {
    let element_error_accessor = format_ident!("{}_element_error", name);
    quote! {
        /// The element error for item `index`, when that
        /// item failed its `each(...)` validators.
        pub fn #element_error_accessor(&self, index: usize)
            -> Option<&#element_error> {
            self.#name.as_ref()?.element_errors().iter()
                .find(|(failed_at, _)| *failed_at == index)
                .map(|(_, error)| error)
        }
    }
}

fn list_failing_push(names: &FormErrorNames, name: &Ident, variant: &Ident) -> TokenStream {
    let path_ident = &names.path;
    let error_enum_ident = &names.error_enum;
    let name_root_ctor = format_ident!("{}_root", name);
    quote! {
        if let Some(field) = &self.#name {
            for (failed_at, _) in field.element_errors() {
                failing.push((
                    #path_ident::#name(*failed_at),
                    #error_enum_ident::#variant(field),
                ));
            }
            failing.push((
                #path_ident::#name_root_ctor(),
                #error_enum_ident::#variant(field),
            ));
        }
    }
}
