use proc_macro2::TokenStream;
use quote::quote;
use syn::Generics;

use crate::derives::gpui_form::errors::FormErrorNames;
use crate::derives::gpui_form::errors::slots::{FieldSlot, SlotLookup, SlotRouting};

pub(super) fn error_map_tokens(
    names: &FormErrorNames,
    slots: &[FieldSlot],
    generics: &Generics,
) -> TokenStream {
    let slot_structs: Vec<TokenStream> =
        slots.iter().filter_map(|s| s.slot_struct.clone()).collect();
    let map_struct = error_map_struct(names, slots);
    let map_impl = error_map_impl(names, slots);
    let trait_impl = form_field_errors_impl(names);
    let error_enum = error_enum_tokens(names, slots);
    let holder_impl = holder_validate_impl(names, generics);

    quote! {
        #(#slot_structs)*

        #map_struct

        #map_impl

        #trait_impl

        #error_enum

        #holder_impl
    }
}

fn error_map_struct(names: &FormErrorNames, slots: &[FieldSlot]) -> TokenStream {
    let errors_ident = &names.errors;
    let koruma_error_ident = &names.koruma_error;
    let stored_fields = slots.iter().filter_map(|s| {
        let name = &s.name;
        let inner = &s.slot_inner;
        matches!(s.lookup, SlotLookup::Stored(_)).then(|| quote! { #name: Option<#inner>, })
    });

    quote! {
        /// Per-form field-error map: koruma's typed per-field error structs
        /// re-keyed by `<Name>FormPath`. One accessor per validated field;
        /// `None` means the field passes all of its validators.
        #[derive(Clone, Debug, Default)]
        pub struct #errors_ident {
            __koruma: ::core::option::Option<::gpui_form::core::SharedError<#koruma_error_ident>>,
            #(#stored_fields)*
        }
    }
}

fn error_map_impl(names: &FormErrorNames, slots: &[FieldSlot]) -> TokenStream {
    let errors_ident = &names.errors;
    let koruma_error_ident = &names.koruma_error;
    let stored_fields = slots.iter().filter_map(|s| match &s.lookup {
        SlotLookup::Stored(populate) => {
            let name = &s.name;
            Some(quote! { #name: #populate, })
        },
        SlotLookup::Borrowed(_) => None,
    });
    let map_is_empty_body = map_is_empty_body(slots);
    let map_accessors = slots.iter().map(typed_accessor).collect::<Vec<_>>();
    let nested_and_list_accessors: Vec<TokenStream> = slots
        .iter()
        .flat_map(|s| s.accessors.iter().cloned())
        .collect();
    let error_for = error_for_method(names, slots);
    let failing_fields = failing_fields_method(names, slots);

    quote! {
        impl #errors_ident {
            /// Re-key a koruma validation error, or an `Arc` of one, into the
            /// path-keyed map.
            pub fn from_koruma_errors(
                errors: impl ::core::convert::Into<::std::sync::Arc<#koruma_error_ident>>,
            ) -> Self {
                Self::__from_shared(::gpui_form::core::SharedError::new(errors))
            }

            #[doc(hidden)]
            pub fn __from_shared(
                source: ::gpui_form::core::SharedError<#koruma_error_ident>,
            ) -> Self {
                Self {
                    #(#stored_fields)*
                    __koruma: ::core::option::Option::Some(source),
                }
            }

            /// Whether no field has errors.
            pub fn is_empty(&self) -> bool {
                #map_is_empty_body
            }

            /// Whether any field has errors.
            pub fn has_errors(&self) -> bool {
                !#errors_ident::is_empty(self)
            }

            #(#map_accessors)*
            #(#nested_and_list_accessors)*

            #error_for

            #failing_fields
        }
    }
}

fn map_is_empty_body(slots: &[FieldSlot]) -> TokenStream {
    if slots.is_empty() {
        return quote! {
            self.__koruma
                .as_ref()
                .is_none_or(|errors| ::koruma::ValidationError::is_empty(errors.get()))
        };
    }
    let checks = slots.iter().map(|s| {
        let name = &s.name;
        quote! { self.#name().is_none() }
    });
    quote! { #(#checks)&&* }
}

fn typed_accessor(slot: &FieldSlot) -> TokenStream {
    let name = &slot.name;
    let inner = &slot.slot_inner;
    let body = match &slot.lookup {
        SlotLookup::Borrowed(failing) => quote! {
            let errors = self.__koruma.as_ref()?.get();
            #failing
        },
        SlotLookup::Stored(_) => quote! { self.#name.as_ref() },
    };
    quote! {
        /// Typed accessor for this field's koruma error struct
        /// (`None` when the field passes all of its validators).
        pub fn #name(&self) -> Option<&#inner> {
            #body
        }
    }
}

fn error_for_method(names: &FormErrorNames, slots: &[FieldSlot]) -> TokenStream {
    let path_ident = &names.path;
    let error_enum_ident = &names.error_enum;
    let signature = if slots.is_empty() {
        quote! {
            pub fn error_for(&self, field: &#path_ident) -> Option<#error_enum_ident>
        }
    } else {
        quote! {
            pub fn error_for<'a>(&'a self, field: &#path_ident) -> Option<#error_enum_ident<'a>>
        }
    };
    let arms = slots
        .iter()
        .map(|slot| error_for_arm(names, slot))
        .collect::<Vec<_>>();

    quote! {
        /// Path-addressable lookup: `Some` only when `field` names a failing field.
        /// Nested fields route any `<field>...` path to their slot; list fields
        /// route `<field>` plus typed-index `<field>.<i>` paths. Unknown: `None`.
        #signature {
            match field.path().segments() {
                #(#arms)*
                _ => None,
            }
        }
    }
}

fn error_for_arm(names: &FormErrorNames, slot: &FieldSlot) -> TokenStream {
    let error_enum_ident = &names.error_enum;
    let name = &slot.name;
    let name_str = name.to_string();
    let variant = &slot.variant;
    let root_arm = quote! {
        [::gpui_form::core::PathSegment::Name(#name_str)] =>
            self.#name().map(#error_enum_ident::#variant),
    };
    match slot.routing {
        SlotRouting::Exact => root_arm,
        SlotRouting::Prefix | SlotRouting::PrefixFlat => quote! {
            [::gpui_form::core::PathSegment::Name(#name_str), ..] =>
                self.#name().map(#error_enum_ident::#variant),
        },
        SlotRouting::NestedList {
            has_element_validators,
        } => nested_list_arm(names, slot, has_element_validators),
        SlotRouting::List { indexed: false } => root_arm,
        SlotRouting::List { indexed: true } => quote! {
            #root_arm
            [
                ::gpui_form::core::PathSegment::Name(#name_str),
                ::gpui_form::core::PathSegment::Index(index),
                ..
            ] => match self.#name() {
                ::core::option::Option::Some(wrapper) => wrapper
                    .element_errors()
                    .iter()
                    .any(|failed_at| failed_at.0 == *index)
                    .then(|| #error_enum_ident::#variant(wrapper)),
                ::core::option::Option::None => ::core::option::Option::None,
            },
        },
    }
}

fn nested_list_arm(
    names: &FormErrorNames,
    slot: &FieldSlot,
    has_element_validators: bool,
) -> TokenStream {
    let error_enum_ident = &names.error_enum;
    let name = &slot.name;
    let name_str = name.to_string();
    let variant = &slot.variant;
    let element_check = has_element_validators.then(|| {
        quote! {
            || slot.whole().is_some_and(|whole| {
                whole
                    .element_errors()
                    .iter()
                    .any(|(failed_at, _)| failed_at == index)
            })
        }
    });
    quote! {
        [
            ::gpui_form::core::PathSegment::Name(#name_str),
            ::gpui_form::core::PathSegment::Index(index),
            ..
        ] => match self.#name() {
            ::core::option::Option::Some(slot) => (
                slot.items
                    .iter()
                    .any(|(failed_at, _)| failed_at == index)
                #element_check
            )
            .then(|| #error_enum_ident::#variant(slot)),
            ::core::option::Option::None => ::core::option::Option::None,
        },
        [::gpui_form::core::PathSegment::Name(#name_str)] =>
            self.#name()
                .filter(|slot| slot.whole.is_some())
                .map(#error_enum_ident::#variant),
    }
}

fn failing_fields_method(names: &FormErrorNames, slots: &[FieldSlot]) -> TokenStream {
    let path_ident = &names.path;
    let error_enum_ident = &names.error_enum;
    let signature = if slots.is_empty() {
        quote! {
            pub fn failing_fields(&self) -> impl Iterator<Item = (#path_ident, #error_enum_ident)> + '_
        }
    } else {
        quote! {
            pub fn failing_fields<'a>(&'a self)
                -> impl Iterator<Item = (#path_ident, #error_enum_ident<'a>)> + 'a
        }
    };
    let pushes = slots
        .iter()
        .map(|slot| failing_push(names, slot))
        .collect::<Vec<_>>();

    quote! {
        /// (path, error) pairs in declaration order, failing fields only.
        #signature {
            let mut failing = Vec::new();
            #(#pushes)*
            failing.into_iter()
        }
    }
}

fn failing_push(names: &FormErrorNames, slot: &FieldSlot) -> TokenStream {
    if let Some(custom) = &slot.failing_push {
        return custom.clone();
    }
    let path_ident = &names.path;
    let error_enum_ident = &names.error_enum;
    let name = &slot.name;
    let variant = &slot.variant;
    let root_ctor = slot.routing.root_ctor(name);
    quote! {
        if let Some(field) = self.#name() {
            failing.push((#path_ident::#root_ctor(), #error_enum_ident::#variant(field)));
        }
    }
}

fn form_field_errors_impl(names: &FormErrorNames) -> TokenStream {
    let errors_ident = &names.errors;
    quote! {
        impl ::gpui_form::core::FormFieldErrors for #errors_ident {
            fn is_empty(&self) -> bool {
                #errors_ident::is_empty(self)
            }

            fn failing_paths(&self) -> Vec<::gpui_form::core::FieldPath> {
                self.failing_fields()
                    .map(|(path, _)| path.into_path())
                    .collect()
            }
        }
    }
}

fn error_enum_tokens(names: &FormErrorNames, slots: &[FieldSlot]) -> TokenStream {
    let path_ident = &names.path;
    let error_enum_ident = &names.error_enum;
    // why: rustc rejects a zero-variant enum that declares a lifetime parameter (E0392).
    let enum_lifetime_params = (!slots.is_empty()).then(|| quote! { <'a> });
    let enum_variants = slots
        .iter()
        .map(|s| {
            let variant = &s.variant;
            let inner = &s.slot_inner;
            quote! { #variant(&'a #inner) }
        })
        .collect::<Vec<_>>();
    let enum_path_body = enum_path_body(names, slots);
    let enum_issue_keys_body = enum_issue_keys_body(slots);

    quote! {
        /// One variant per field, borrowing that field's koruma error.
        #[derive(Clone, Debug)]
        pub enum #error_enum_ident #enum_lifetime_params {
            #(#enum_variants),*
        }

        impl #enum_lifetime_params #error_enum_ident #enum_lifetime_params {
            /// The typed path of the failing field.
            pub fn path(&self) -> #path_ident {
                #enum_path_body
            }

            /// i18n keys for the failed field-level validators (e.g. `"validation.required"`),
            /// in koruma order. Inner newtype/nested failures report the
            /// generic `"validation.invalid"` key; use the typed accessors for those.
            pub fn issue_keys(&self) -> Vec<&'static str> {
                #enum_issue_keys_body
            }
        }
    }
}

fn enum_path_body(names: &FormErrorNames, slots: &[FieldSlot]) -> TokenStream {
    if slots.is_empty() {
        return quote! { match *self {} };
    }
    let path_ident = &names.path;
    let arms = slots.iter().map(|s| {
        let variant = &s.variant;
        let root_ident = s.routing.root_ctor(&s.name);
        quote! { Self::#variant(_) => #path_ident::#root_ident(), }
    });
    quote! { match self { #(#arms)* } }
}

fn enum_issue_keys_body(slots: &[FieldSlot]) -> TokenStream {
    if slots.is_empty() {
        return quote! { match *self {} };
    }
    let arms = slots.iter().map(|s| {
        let variant = &s.variant;
        let body = &s.issue_keys_body;
        quote! { Self::#variant(field) => { #body }, }
    });
    quote! { match self { #(#arms)* } }
}

fn holder_validate_impl(names: &FormErrorNames, generics: &Generics) -> TokenStream {
    let holder_ident = &names.holder;
    let errors_ident = &names.errors;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    quote! {
        impl #impl_generics #holder_ident #ty_generics #where_clause {
            /// Run koruma validation once and re-key the result by typed
            /// paths. The raw koruma `validate()` is untouched;
            /// `map.is_empty()` == `validate().is_ok()`.
            pub fn validate_fields(&self) -> #errors_ident {
                match self.validate() {
                    Ok(()) => #errors_ident::default(),
                    Err(errors) => #errors_ident::from_koruma_errors(errors),
                }
            }
        }
    }
}
