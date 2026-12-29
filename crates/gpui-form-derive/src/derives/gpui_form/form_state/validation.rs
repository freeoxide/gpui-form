use proc_macro2::TokenStream;
use quote::quote;
use syn::Generics;

use crate::derives::gpui_form::errors::participates_in_field_errors;
use crate::derives::gpui_form::form_state::FormStateNames;
use crate::derives::gpui_form::structs::FieldOptionality;

pub(super) struct ValidationParts {
    pub(super) field: TokenStream,
    pub(super) invalidate_stmt: TokenStream,
    pub(super) state_struct_doc: TokenStream,
    pub(super) new_method: TokenStream,
    pub(super) state_mut_method: TokenStream,
    pub(super) methods: TokenStream,
}

pub(super) fn validation_parts(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
    enable_validation: bool,
) -> ValidationParts {
    if !enable_validation {
        return unvalidated_parts(names, generics);
    }
    validated_parts(names, generics, fields)
}

fn unvalidated_parts(names: &FormStateNames, generics: &Generics) -> ValidationParts {
    let holder_ident = &names.holder;
    let path_ident = &names.path;
    let (_, ty_generics, _) = generics.split_for_impl();
    ValidationParts {
        field: quote! {},
        invalidate_stmt: quote! {},
        state_struct_doc: quote! {
            /// Per-form state facade composing the standalone core primitives (`FormState`, `TouchedFields`), keyed by typed `<Name>FormPath` values.
        },
        new_method: quote! {
            /// Create a facade whose baseline and current both start as `holder` and whose touched set starts empty.
            pub fn new(holder: #holder_ident #ty_generics) -> Self {
                Self {
                    state: ::gpui_form::core::FormState::new(holder),
                    touched: ::gpui_form::core::TouchedFields::new(#path_ident::FIELD_COUNT),
                }
            }
        },
        state_mut_method: quote! {
            /// Mutably borrow the wrapped core state (escape hatch: does not touch the touched set).
            pub fn state_mut(
                &mut self,
            ) -> &mut ::gpui_form::core::FormState<#holder_ident #ty_generics> {
                &mut self.state
            }
        },
        methods: quote! {},
    }
}

fn validated_parts(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
) -> ValidationParts {
    let holder_ident = &names.holder;
    let path_ident = &names.path;
    let errors_ident = &names.errors;
    let (_, ty_generics, _) = generics.split_for_impl();
    let validation_init = quote! { validation: ::gpui_form::core::ValidationCache::new(), };
    ValidationParts {
        field: quote! {
            /// Outcome cache for a live `is_valid` (fresh iff `current == validated snapshot`).
            validation: ::gpui_form::core::ValidationCache<#holder_ident #ty_generics, #errors_ident>,
        },
        invalidate_stmt: quote! { self.validation.invalidate(); },
        state_struct_doc: quote! {
            /// Per-form state facade composing the standalone core primitives (`FormState`, `TouchedFields`, and the validation-outcome cache), keyed by typed `<Name>FormPath` values.
        },
        new_method: quote! {
            /// Create a facade whose baseline and current both start as `holder`, with an empty touched set and validation cache.
            pub fn new(holder: #holder_ident #ty_generics) -> Self {
                Self {
                    state: ::gpui_form::core::FormState::new(holder),
                    touched: ::gpui_form::core::TouchedFields::new(#path_ident::FIELD_COUNT),
                    #validation_init
                }
            }
        },
        state_mut_method: quote! {
            /// Mutably borrow the wrapped core state (escape hatch: no touched-set or validation-cache invalidation).
            pub fn state_mut(
                &mut self,
            ) -> &mut ::gpui_form::core::FormState<#holder_ident #ty_generics> {
                &mut self.state
            }
        },
        methods: validation_methods(names, fields),
    }
}

fn validation_methods(names: &FormStateNames, fields: &[&FieldOptionality]) -> TokenStream {
    let path_ident = &names.path;
    let errors_ident = &names.errors;
    let error_enum_ident = &names.error_enum;
    // why: a zero-variant enum cannot declare a lifetime (E0392), so there may be none to name.
    let error_enum_lifetime = fields
        .iter()
        .any(|field| participates_in_field_errors(field))
        .then(|| quote! { <'_> });
    quote! {
        /// Re-run koruma validation on `current`, cache the outcome, and return it.
        pub fn validate(&mut self) -> &#errors_ident {
            let outcome = self.state.current().validate_fields();
            let snapshot = self.state.current().clone();
            self.validation.store(snapshot, outcome);
            match self.validation.stored() {
                Some(errors) => errors,
                None => ::core::unreachable!(
                    "ValidationCache::store always leaves a stored outcome"
                ),
            }
        }

        /// Cached validation outcome: `Some` only when fresh (`current` equals the validated snapshot).
        pub fn validation(&self) -> Option<&#errors_ident> {
            self.validation.get(self.state.current())
        }

        /// Always-accurate validity: the cached verdict when fresh, otherwise a fresh, uncached `validate_fields()`.
        pub fn is_valid(&self) -> bool {
            match self.validation.get(self.state.current()) {
                Some(errors) => errors.is_empty(),
                None => self.state.current().validate_fields().is_empty(),
            }
        }

        /// Drop the cached outcome so the next read recomputes (escape for callers bypassing the facade's mutators).
        pub fn invalidate_validation(&mut self) {
            self.validation.invalidate();
        }

        /// Path-keyed error lookup with caching: serves the cached verdict when fresh, otherwise validates and caches first.
        pub fn error_for(
            &mut self,
            field: &#path_ident,
        ) -> Option<#error_enum_ident #error_enum_lifetime> {
            if self.validation.get(self.state.current()).is_none() {
                Self::validate(self);
            }
            self.validation.stored()?.error_for(field)
        }

        /// Re-run validation (koruma validates the whole form; the
        /// result is cached exactly like [`Self::validate`]) and
        /// return the error for `field`, if any.
        pub fn validate_field(
            &mut self,
            field: &#path_ident,
        ) -> Option<#error_enum_ident #error_enum_lifetime> {
            Self::validate(self);
            self.validation.stored()?.error_for(field)
        }
    }
}
