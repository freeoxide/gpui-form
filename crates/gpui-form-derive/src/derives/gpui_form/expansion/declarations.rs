use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, GenericParam, Generics, WhereClause};

pub(super) fn component_declarations(
    original_input: &DeriveInput,
    struct_name: &syn::Ident,
    field_structure_tokens: &[TokenStream],
    field_base_declarations_tokens: &[TokenStream],
) -> (TokenStream, TokenStream) {
    let components_holder_name = format_ident!("{}FormFields", struct_name);
    let components_base_declarations_name = format_ident!("{}FormComponents", struct_name);
    let generics = &original_input.generics;
    let generic_param_idents = generic_param_idents(generics);
    let where_clause = generics.where_clause.as_ref();

    let components_holder_decl = if uses_generics(field_structure_tokens, &generic_param_idents) {
        quote! {
            pub struct #components_holder_name #generics #where_clause {
                #(#field_structure_tokens)*
            }
        }
    } else {
        quote! {
            pub struct #components_holder_name {
                #(#field_structure_tokens)*
            }
        }
    };
    let components_base_decl =
        if uses_generics(field_base_declarations_tokens, &generic_param_idents) {
            generic_base_declarations(
                generics,
                &components_base_declarations_name,
                field_base_declarations_tokens,
            )
        } else {
            quote! {
                pub struct #components_base_declarations_name;

                impl #components_base_declarations_name {
                  #(#field_base_declarations_tokens)*
                }
            }
        };

    (components_holder_decl, components_base_decl)
}

fn generic_base_declarations(
    generics: &Generics,
    name: &syn::Ident,
    declarations: &[TokenStream],
) -> TokenStream {
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    // why: unused struct generics are E0392; generated `value.parse::<T>()` closures need FromStr.
    let phantom_args = phantom_args(generics);
    let impl_where_clause = with_from_str_bounds(generics, where_clause);
    quote! {
        pub struct #name #generics(
            ::core::marker::PhantomData<(#(#phantom_args),*)>
        ) #where_clause;

        impl #impl_generics #name #ty_generics #impl_where_clause {
          #(#declarations)*
        }
    }
}

fn phantom_args(generics: &Generics) -> Vec<TokenStream> {
    generics
        .params
        .iter()
        .map(|param| match param {
            GenericParam::Type(type_param) => {
                let ident = &type_param.ident;
                quote! { #ident }
            },
            GenericParam::Lifetime(lifetime_param) => {
                let lifetime = &lifetime_param.lifetime;
                quote! { &#lifetime () }
            },
            GenericParam::Const(_) => quote! { () },
        })
        .collect()
}

fn with_from_str_bounds(
    generics: &Generics,
    where_clause: Option<&WhereClause>,
) -> Option<WhereClause> {
    let mut bounded: Option<WhereClause> = where_clause.cloned();
    let clause = bounded.get_or_insert_with(|| syn::parse_quote!(where));
    for param in &generics.params {
        if let GenericParam::Type(type_param) = param {
            let ident = &type_param.ident;
            clause
                .predicates
                .push(syn::parse_quote!(#ident: ::core::str::FromStr));
        }
    }
    bounded
}

fn generic_param_idents(generics: &Generics) -> Vec<syn::Ident> {
    generics
        .params
        .iter()
        .map(|param| match param {
            GenericParam::Type(type_param) => type_param.ident.clone(),
            GenericParam::Lifetime(lifetime_param) => lifetime_param.lifetime.ident.clone(),
            GenericParam::Const(const_param) => const_param.ident.clone(),
        })
        .collect()
}

fn uses_generics(token_streams: &[TokenStream], idents: &[syn::Ident]) -> bool {
    !idents.is_empty()
        && token_streams
            .iter()
            .any(|tokens| token_stream_contains_idents(tokens, idents))
}

fn token_stream_contains_idents(tokens: &TokenStream, idents: &[syn::Ident]) -> bool {
    for tree in tokens.clone() {
        match tree {
            proc_macro2::TokenTree::Ident(ident) => {
                if idents.iter().any(|candidate| candidate == &ident) {
                    return true;
                }
            },
            proc_macro2::TokenTree::Group(group)
                if token_stream_contains_idents(&group.stream(), idents) =>
            {
                return true;
            },
            _ => {},
        }
    }
    false
}
