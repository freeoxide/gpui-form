use proc_macro2::TokenStream;
use quote::quote;
use syn::Generics;

use crate::derives::gpui_form::form_state::list_methods::list_facade_methods;
use crate::derives::gpui_form::form_state::validation::{ValidationParts, validation_parts};
use crate::derives::gpui_form::form_state::{FormStateNames, path_ctor_ident};
use crate::derives::gpui_form::structs::{FieldComposition, FieldOptionality};

pub(super) fn facade_tokens(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
    enable_validation: bool,
) -> TokenStream {
    let validation = validation_parts(names, generics, fields, enable_validation);
    let state_struct = state_struct_tokens(names, generics, &validation);
    let state_impl = state_impl_tokens(names, generics, fields, &validation);
    quote! {
        #state_struct
        #state_impl
    }
}

fn state_struct_tokens(
    names: &FormStateNames,
    generics: &Generics,
    validation: &ValidationParts,
) -> TokenStream {
    let state_ident = &names.state;
    let holder_ident = &names.holder;
    let (_, ty_generics, where_clause) = generics.split_for_impl();
    let state_struct_doc = &validation.state_struct_doc;
    let validation_field = &validation.field;
    quote! {
        #state_struct_doc
        pub struct #state_ident #generics #where_clause {
            state: ::gpui_form::core::FormState<#holder_ident #ty_generics>,
            touched: ::gpui_form::core::TouchedFields,
            #validation_field
        }
    }
}

fn state_impl_tokens(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
    validation: &ValidationParts,
) -> TokenStream {
    let state_ident = &names.state;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let new_method = &validation.new_method;
    let accessor_methods = accessor_methods(names, generics, validation);
    let baseline_methods = baseline_methods(validation);
    let dirtiness_methods = dirtiness_methods(names, generics, fields);
    let validation_methods = &validation.methods;
    let touched_methods = touched_methods(names, fields);
    let reset_field_method = reset_field_method(names, fields);
    let list_facade_methods = fields.iter().filter_map(|field| list_facade_methods(field));

    quote! {
        impl #impl_generics #state_ident #ty_generics #where_clause {
            #new_method

            #accessor_methods

            #baseline_methods

            #dirtiness_methods

            #validation_methods

            #touched_methods

            #reset_field_method

            #(#list_facade_methods)*
        }
    }
}

fn accessor_methods(
    names: &FormStateNames,
    generics: &Generics,
    validation: &ValidationParts,
) -> TokenStream {
    let holder_ident = &names.holder;
    let (_, ty_generics, _) = generics.split_for_impl();
    let state_mut_method = &validation.state_mut_method;
    let invalidate_stmt = &validation.invalidate_stmt;
    quote! {
        /// Borrow the wrapped core state.
        pub fn state(&self) -> &::gpui_form::core::FormState<#holder_ident #ty_generics> {
            &self.state
        }

        #state_mut_method

        /// Borrow the live (`current`) holder value.
        pub fn current(&self) -> &#holder_ident #ty_generics {
            self.state.current()
        }

        /// Mutably borrow the live holder value; touched tracking is event-driven — call [`Self::touch`] from the change handler.
        pub fn current_mut(&mut self) -> &mut #holder_ident #ty_generics {
            #invalidate_stmt
            self.state.current_mut()
        }

        /// Borrow the saved (`baseline`) holder value.
        pub fn baseline(&self) -> &#holder_ident #ty_generics {
            self.state.baseline()
        }

        /// Overwrite `current` with `holder`; the baseline and the touched set are untouched.
        pub fn replace_current(&mut self, holder: #holder_ident #ty_generics) {
            #invalidate_stmt
            self.state.replace_current(holder);
        }

        /// Consume the facade and return the live holder value.
        pub fn into_current(self) -> #holder_ident #ty_generics {
            self.state.into_current()
        }
    }
}

fn baseline_methods(validation: &ValidationParts) -> TokenStream {
    let invalidate_stmt = &validation.invalidate_stmt;
    quote! {
        /// Reset `current` to the baseline, discard edits, and clear the touched set (a fresh canvas).
        pub fn reset_to_baseline(&mut self) {
            #invalidate_stmt
            self.state.reset_to_baseline();
            self.touched.clear_all();
        }

        /// Reset `current` to the baseline but keep the touched set (undo-style revert).
        pub fn reset_to_baseline_keeping_touched(&mut self) {
            #invalidate_stmt
            self.state.reset_to_baseline();
        }

        /// Snapshot `current` into `baseline` (call after a successful save); the touched set is untouched.
        pub fn sync_baseline(&mut self) {
            self.state.sync_baseline();
        }
    }
}

fn dirtiness_methods(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
) -> TokenStream {
    let path_ident = &names.path;
    let patch_ident = &names.patch;
    let (_, ty_generics, _) = generics.split_for_impl();
    let is_field_dirty_arms = fields.iter().map(|field| is_field_dirty_arm(field));
    let is_field_dirty_unknown_arm = if fields.is_empty() {
        quote! { _ => false, }
    } else {
        quote! {
            _ => {
                ::core::debug_assert!(
                    false,
                    "is_field_dirty: path is not a field of this form"
                );
                false
            },
        }
    };
    quote! {
        /// Whether the live holder differs from the baseline (whole-value comparison).
        pub fn is_dirty(&self) -> bool {
            self.state.is_dirty()
        }

        /// Whether one specific field differs between baseline and current; unknown paths return `false` (debug-asserted).
        pub fn is_field_dirty(&self, field: &#path_ident) -> bool {
            match field.path().segments() {
                #(#is_field_dirty_arms)*
                #is_field_dirty_unknown_arm
            }
        }

        /// Paths of the fields that differ between baseline and current, in declaration order.
        pub fn changed_fields(&self) -> Vec<#path_ident> {
            self.patch().changed_fields()
        }

        /// The field-level diff of baseline to current.
        pub fn patch(&self) -> #patch_ident #ty_generics {
            #patch_ident::between(self.state.baseline(), self.state.current())
        }
    }
}

fn is_field_dirty_arm(field: &FieldOptionality) -> TokenStream {
    let field_name = &field.field_name;
    let field_name_str = field_name.to_string();
    let compare = quote! {
        self.state.current().#field_name != self.state.baseline().#field_name
    };
    match &field.composition {
        FieldComposition::Flat => quote! {
            [::gpui_form::core::PathSegment::Name(#field_name_str)] => {
                #compare
            },
        },
        FieldComposition::Nested { .. } | FieldComposition::List { .. } => quote! {
            [::gpui_form::core::PathSegment::Name(#field_name_str), ..] => {
                #compare
            },
        },
    }
}

fn known_multi_segment_guard(fields: &[&FieldOptionality]) -> TokenStream {
    let known_field_names: Vec<String> = fields
        .iter()
        .filter(|f| !f.composition.is_flat())
        .map(|f| f.field_name.to_string())
        .collect();
    if known_field_names.is_empty() {
        return quote! { field.path().segments().len() > 1 && false };
    }
    quote! {
        field.path().segments().len() > 1
            && matches!(
                field.path().segments().first(),
                Some(::gpui_form::core::PathSegment::Name(#(#known_field_names)|*))
            )
    }
}

fn touched_methods(names: &FormStateNames, fields: &[&FieldOptionality]) -> TokenStream {
    let path_ident = &names.path;
    let marking_methods = touch_marking_methods(names, fields);
    quote! {
        #marking_methods

        /// Clear the whole touched set.
        pub fn clear_all_touched(&mut self) {
            self.touched.clear_all();
        }

        /// Touched field paths: root paths in declaration order, then
        /// nested/list-item paths in sorted order. With only root
        /// paths touched this is exactly the declaration-order list.
        pub fn touched_fields(&self) -> Vec<#path_ident> {
            let mut touched: Vec<#path_ident> = self
                .touched
                .touched_indices()
                .filter_map(#path_ident::path_for_index)
                .collect();
            touched.extend(
                self.touched
                    .touched_paths()
                    .map(|path| #path_ident::from_field_path(path.clone())),
            );
            touched
        }

        /// Whether any field is touched.
        pub fn is_any_touched(&self) -> bool {
            self.touched.is_any_touched()
        }
    }
}

fn touch_marking_methods(names: &FormStateNames, fields: &[&FieldOptionality]) -> TokenStream {
    let path_ident = &names.path;
    let known_multi_guard = known_multi_segment_guard(fields);
    quote! {
        /// Mark a field touched (from a blur or change event). Root
        /// paths use the dense touched index; multi-segment (nested /
        /// list-item) paths are recorded by full path.
        pub fn touch(&mut self, field: &#path_ident) {
            if let Some(index) = field.field_index() {
                self.touched.touch_index(index);
            } else if #known_multi_guard {
                self.touched.touch_path(field.path().clone());
            }
        }

        /// Whether a field is touched.
        pub fn is_touched(&self, field: &#path_ident) -> bool {
            match field.field_index() {
                Some(index) => self.touched.is_touched_index(index),
                None => #known_multi_guard && self.touched.is_touched_path(field.path()),
            }
        }

        /// Clear the touched flag for one field (root index or full
        /// nested path).
        pub fn clear_touched(&mut self, field: &#path_ident) {
            if let Some(index) = field.field_index() {
                self.touched.clear_index(index);
            } else if #known_multi_guard {
                self.touched.clear_path(field.path());
            }
        }
    }
}

fn reset_field_method(names: &FormStateNames, fields: &[&FieldOptionality]) -> TokenStream {
    let path_ident = &names.path;
    let reset_field_arms = fields.iter().map(|field| {
        let field_name = &field.field_name;
        let field_name_str = field_name.to_string();
        let ctor_ident = path_ctor_ident(field);
        quote! {
            [::gpui_form::core::PathSegment::Name(#field_name_str), ..] => {
                let value = self.state.baseline().#field_name.clone();
                self.current_mut().#field_name = value;
                if let Some(index) = #path_ident::#ctor_ident().field_index() {
                    self.touched.clear_index(index);
                }
                self.touched.clear_paths_with_prefix(#field_name_str);
            },
        }
    });
    quote! {
        /// Reset one field (by its root path segment) to its baseline
        /// value and clear its touched state (root index and any
        /// nested/item paths under it). Unknown paths are a no-op.
        pub fn reset_field(&mut self, field: &#path_ident) {
            match field.path().segments() {
                #(#reset_field_arms)*
                _ => {}
            }
        }
    }
}
