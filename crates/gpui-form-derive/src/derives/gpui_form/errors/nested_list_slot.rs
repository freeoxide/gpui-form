use heck::{ToSnakeCase as _, ToUpperCamelCase as _};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Type};

use crate::derives::gpui_form::errors::FormErrorNames;
use crate::derives::gpui_form::errors::slots::{
    FieldSlot, SlotLookup, SlotRouting, nested_item_errors_type,
};
use crate::derives::gpui_form::errors::validators::{
    MirroredValidator, element_key_checks, field_key_checks, mirrored_element_validators,
    mirrored_field_validators,
};
use crate::derives::gpui_form::structs::FieldOptionality;

pub(super) fn nested_list_slot(
    names: &FormErrorNames,
    field: &FieldOptionality,
    holder_item: &Type,
    wrapper_ident: &Ident,
    has_element_validators: bool,
) -> FieldSlot {
    let original_ident = &names.original;
    let name = &field.field_name;
    let item_errors_type = nested_item_errors_type(holder_item);
    let slot_ident = format_ident!(
        "{}{}NestedListKorumaErrors",
        original_ident,
        name.to_string().to_upper_camel_case()
    );
    let nested_getter = format_ident!(
        "{}",
        format!("{}FormNestedListValidation", original_ident).to_snake_case()
    );
    let whole_validators = mirrored_field_validators(field);
    let whole_check = whole_field_check(&whole_validators, has_element_validators);
    let element_mirrored = mirrored_element_validators(field);
    let issue_keys_body = nested_list_issue_keys(&whole_validators, &element_mirrored);

    let mut slot = FieldSlot::new(
        name,
        quote! { #slot_ident },
        SlotLookup::Stored(nested_list_populate(
            name,
            &nested_getter,
            &whole_check,
            &slot_ident,
        )),
        issue_keys_body,
        SlotRouting::NestedList {
            has_element_validators,
        },
    );
    slot.accessors = item_error_accessors(name, &item_errors_type);
    if has_element_validators {
        slot.accessors
            .push(whole_element_error_accessor(names, name));
    }
    slot.failing_push = Some(nested_list_failing_push(
        names,
        name,
        &slot.variant,
        has_element_validators,
    ));
    slot.slot_struct = Some(nested_list_slot_struct(
        names,
        name,
        &slot_ident,
        wrapper_ident,
        &item_errors_type,
    ));
    slot
}

fn whole_field_check(
    whole_validators: &[MirroredValidator],
    has_element_validators: bool,
) -> TokenStream {
    let mut whole_checks: Vec<TokenStream> = whole_validators
        .iter()
        .map(|v| {
            let getter = &v.getter;
            quote! { wrapper.#getter().is_some() }
        })
        .collect();
    if has_element_validators {
        whole_checks.push(quote! { !wrapper.element_errors().is_empty() });
    }
    if whole_checks.is_empty() {
        quote! { false }
    } else {
        quote! { #(#whole_checks)||* }
    }
}

fn nested_list_issue_keys(
    whole_validators: &[MirroredValidator],
    element_mirrored: &[MirroredValidator],
) -> TokenStream {
    let whole_checks = field_key_checks(&quote! { whole }, whole_validators);
    let element_check = element_key_checks(&quote! { whole }, element_mirrored);
    quote! {
        let mut keys = Vec::new();
        if let Some(whole) = field.whole() {
            #whole_checks
            #element_check
        }
        if !field.items.is_empty() {
            keys.push("validation.invalid");
        }
        keys
    }
}

fn nested_list_populate(
    name: &Ident,
    nested_getter: &Ident,
    whole_check: &TokenStream,
    slot_ident: &Ident,
) -> TokenStream {
    quote! {
        {
            let mut whole = None;
            let mut items = Vec::new();
            let wrapper = source.get().#name();
            if !wrapper.is_empty() {
                if let Some(validator) = wrapper.#nested_getter() {
                    for (index, item) in validator.actual().iter().enumerate() {
                        let item_errors = item.validate_fields();
                        if !item_errors.is_empty() {
                            items.push((index, item_errors));
                        }
                    }
                }
                if #whole_check {
                    whole = Some(source.clone());
                }
            }
            if whole.is_none() && items.is_empty() {
                None
            } else {
                Some(#slot_ident { whole, items })
            }
        }
    }
}

fn nested_list_slot_struct(
    names: &FormErrorNames,
    name: &Ident,
    slot_ident: &Ident,
    wrapper_ident: &Ident,
    item_errors_type: &Type,
) -> TokenStream {
    let koruma_error_ident = &names.koruma_error;
    quote! {
        /// Per-item nested errors for a `list(item = nested)`
        /// field, plus the whole-field wrapper error when a
        /// whole-vector validator also failed.
        #[derive(Clone, Debug, Default)]
        pub struct #slot_ident {
            whole: ::core::option::Option<::gpui_form::core::SharedError<#koruma_error_ident>>,
            items: ::std::vec::Vec<(usize, #item_errors_type)>,
        }

        impl #slot_ident {
            /// The whole-field koruma error, when a
            /// whole-vector validator failed.
            pub fn whole(&self) -> ::core::option::Option<&#wrapper_ident> {
                self.whole.as_ref().map(|errors| errors.get().#name())
            }

            /// `(index, errors)` for every failing item, in
            /// item order.
            pub fn items(&self) -> &[(usize, #item_errors_type)] {
                &self.items
            }

            /// The nested error map for item `index`, when
            /// that item failed nested validation.
            pub fn item_errors(
                &self,
                index: usize,
            ) -> ::core::option::Option<&#item_errors_type> {
                self.items
                    .iter()
                    .find(|(failed_at, _)| *failed_at == index)
                    .map(|(_, errors)| errors)
            }

            /// `(index, errors)` pairs for every failing
            /// item, in item order.
            pub fn failing_items(
                &self,
            ) -> impl Iterator<Item = (usize, &#item_errors_type)> {
                self.items.iter().map(|(failed_at, errors)| (*failed_at, errors))
            }

            /// Whether neither the whole field nor any item
            /// has errors.
            pub fn is_empty(&self) -> bool {
                self.whole.is_none() && self.items.is_empty()
            }
        }
    }
}

fn item_error_accessors(name: &Ident, item_errors_type: &Type) -> Vec<TokenStream> {
    let item_errors_accessor = format_ident!("{}_item_errors", name);
    let failing_items_accessor = format_ident!("{}_failing_items", name);
    vec![
        quote! {
            /// The nested error map for item `index` of this
            /// list field, when that item failed.
            pub fn #item_errors_accessor(
                &self,
                index: usize,
            ) -> ::core::option::Option<&#item_errors_type> {
                self.#name()?.item_errors(index)
            }
        },
        quote! {
            /// `(index, errors)` pairs for every failing item
            /// of this list field, in item order.
            pub fn #failing_items_accessor(
                &self,
            ) -> impl Iterator<Item = (usize, &#item_errors_type)> + '_ {
                self.#name()
                    .into_iter()
                    .flat_map(|slot| slot.failing_items())
            }
        },
    ]
}

fn whole_element_error_accessor(names: &FormErrorNames, name: &Ident) -> TokenStream {
    let holder_ident = &names.holder;
    let element_error_ident = format_ident!(
        "{}{}ElementKorumaValidationError",
        holder_ident,
        name.to_string().to_upper_camel_case()
    );
    let element_accessor = format_ident!("{}_element_error", name);
    quote! {
        /// The element error for item `index`, when that
        /// item failed its `each(...)` validators.
        pub fn #element_accessor(
            &self,
            index: usize,
        ) -> ::core::option::Option<&#element_error_ident> {
            self.#name()?.whole()?.element_errors().iter()
                .find(|(failed_at, _)| *failed_at == index)
                .map(|(_, error)| error)
        }
    }
}

fn nested_list_failing_push(
    names: &FormErrorNames,
    name: &Ident,
    variant: &Ident,
    has_element_validators: bool,
) -> TokenStream {
    let path_ident = &names.path;
    let error_enum_ident = &names.error_enum;
    let name_root_ctor = format_ident!("{}_root", name);
    let element_indices = has_element_validators.then(|| {
        quote! {
            if let Some(whole) = slot.whole() {
                indices.extend(
                    whole.element_errors().iter().map(|(failed_at, _)| *failed_at)
                );
            }
        }
    });
    quote! {
        if let Some(slot) = self.#name() {
            let mut indices: Vec<usize> =
                slot.items.iter().map(|(failed_at, _)| *failed_at).collect();
            #element_indices
            indices.sort_unstable();
            indices.dedup();
            for failed_at in indices {
                failing.push((
                    #path_ident::#name(failed_at),
                    #error_enum_ident::#variant(slot),
                ));
            }
            if slot.whole.is_some() {
                failing.push((
                    #path_ident::#name_root_ctor(),
                    #error_enum_ident::#variant(slot),
                ));
            }
        }
    }
}
