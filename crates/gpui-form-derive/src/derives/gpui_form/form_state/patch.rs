use proc_macro2::TokenStream;
use quote::quote;
use syn::Generics;

use crate::derives::gpui_form::form_state::patch_serde::patch_struct_field;
use crate::derives::gpui_form::form_state::{FormStateNames, path_ctor_ident};
use crate::derives::gpui_form::structs::{FieldOptionality, SerdeStructAttrs};

pub(super) fn patch_tokens(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    let patch_struct = patch_struct_tokens(names, generics, fields, struct_serde);
    let patch_impl = patch_impl_tokens(names, generics, fields);
    quote! {
        #patch_struct
        #patch_impl
    }
}

fn patch_struct_tokens(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    let patch_ident = &names.patch;
    let where_clause = generics.where_clause.as_ref();
    let patch_derives = patch_derives();
    let patch_struct_serde_attr: TokenStream = if cfg!(feature = "serde") {
        struct_serde
            .map(SerdeStructAttrs::patch_tokens)
            .unwrap_or_default()
    } else {
        TokenStream::new()
    };
    let patch_struct_fields: Vec<TokenStream> = fields
        .iter()
        .map(|f| patch_struct_field(names, f, struct_serde, generics))
        .collect();

    quote! {
        /// Per-form patch: changed holder-typed field values between two holders (`Option` per field; `Some(None)` = changed to cleared; skipped fields absent).
        #[allow(clippy::derive_partial_eq_without_eq)]
        #[derive(#(#patch_derives),*)]
        #patch_struct_serde_attr
        pub struct #patch_ident #generics #where_clause {
            #(#patch_struct_fields),*
        }
    }
}

fn patch_derives() -> Vec<TokenStream> {
    let mut patch_derives = vec![
        quote! { Clone },
        quote! { Debug },
        quote! { Default },
        quote! { ::core::cmp::PartialEq },
    ];
    if cfg!(feature = "serde") {
        patch_derives.push(quote! { ::serde::Serialize });
        patch_derives.push(quote! { ::serde::Deserialize });
    }
    patch_derives
}

fn patch_impl_tokens(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
) -> TokenStream {
    let patch_ident = &names.patch;
    let holder_ident = &names.holder;
    let path_ident = &names.path;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let patch_between_fields = fields.iter().map(|f| {
        let field_name = &f.field_name;
        quote! {
            #field_name: (from.#field_name != to.#field_name)
                .then(|| to.#field_name.clone())
        }
    });
    let patch_is_empty_body = patch_is_empty_body(fields);
    let patch_changed_fields_pushes = fields.iter().map(|f| {
        let field_name = &f.field_name;
        let ctor_ident = path_ctor_ident(f);
        quote! {
            if self.#field_name.is_some() {
                changed.push(#path_ident::#ctor_ident());
            }
        }
    });
    let patch_apply_stmts = fields.iter().map(|f| {
        let field_name = &f.field_name;
        quote! {
            if let Some(value) = self.#field_name {
                holder.#field_name = value;
            }
        }
    });

    quote! {
        impl #impl_generics #patch_ident #ty_generics #where_clause {
            /// Diff two holders field-by-field.
            pub fn between(from: &#holder_ident #ty_generics, to: &#holder_ident #ty_generics) -> Self {
                Self {
                    #(#patch_between_fields),*
                }
            }

            /// Whether no field changed.
            pub fn is_empty(&self) -> bool {
                #patch_is_empty_body
            }

            /// Paths of the changed fields in declaration order.
            pub fn changed_fields(&self) -> Vec<#path_ident> {
                let mut changed = Vec::new();
                #(#patch_changed_fields_pushes)*
                changed
            }

            /// Apply the changed fields onto `holder`; unchanged (`None`) fields are left untouched.
            pub fn apply_to(self, holder: &mut #holder_ident #ty_generics) {
                #(#patch_apply_stmts)*
            }
        }
    }
}

fn patch_is_empty_body(fields: &[&FieldOptionality]) -> TokenStream {
    if fields.is_empty() {
        return quote! { true };
    }
    let checks = fields.iter().map(|f| {
        let field_name = &f.field_name;
        quote! { self.#field_name.is_none() }
    });
    quote! { #(#checks)&&* }
}
