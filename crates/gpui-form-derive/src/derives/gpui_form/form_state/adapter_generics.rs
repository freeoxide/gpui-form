use proc_macro2::TokenStream;
use quote::{ToTokens as _, format_ident, quote};
use std::collections::{HashMap, HashSet};
use syn::parse::Parser as _;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PatchAdapterKind {
    Serialize,
    Deserialize,
}

fn generic_param_key(param: &syn::GenericParam) -> String {
    match param {
        syn::GenericParam::Type(param) => param.ident.to_string(),
        syn::GenericParam::Const(param) => param.ident.to_string(),
        syn::GenericParam::Lifetime(param) => format!("'{}", param.lifetime.ident),
    }
}

pub(super) fn generic_param_keys(generics: &syn::Generics) -> HashSet<String> {
    generics.params.iter().map(generic_param_key).collect()
}

fn collect_token_refs(tokens: &TokenStream) -> (HashSet<String>, HashSet<String>) {
    fn walk(
        stream: proc_macro2::TokenStream,
        idents: &mut HashSet<String>,
        lifetimes: &mut HashSet<String>,
    ) {
        let mut iter = stream.into_iter();
        while let Some(tree) = iter.next() {
            match tree {
                proc_macro2::TokenTree::Group(group) => walk(group.stream(), idents, lifetimes),
                proc_macro2::TokenTree::Ident(ident) => {
                    idents.insert(ident.to_string());
                },
                // why: proc_macro2 yields a lifetime as a `'` punct followed by an ident.
                proc_macro2::TokenTree::Punct(punct) if punct.as_char() == '\'' => {
                    if let Some(proc_macro2::TokenTree::Ident(ident)) = iter.next() {
                        lifetimes.insert(ident.to_string());
                    }
                },
                _ => {},
            }
        }
    }
    let mut idents = HashSet::new();
    let mut lifetimes = HashSet::new();
    walk(tokens.clone(), &mut idents, &mut lifetimes);
    (idents, lifetimes)
}

pub(super) fn referenced_param_keys(
    tokens: &TokenStream,
    all_keys: &HashSet<String>,
) -> HashSet<String> {
    let (idents, lifetimes) = collect_token_refs(tokens);
    let mut referenced = HashSet::new();
    for key in all_keys {
        if let Some(lifetime) = key.strip_prefix('\'') {
            if lifetimes.contains(lifetime) {
                referenced.insert(key.clone());
            }
        } else if idents.contains(key) {
            referenced.insert(key.clone());
        }
    }
    referenced
}

pub(super) fn bound_strings_reference_params(
    strings: &[String],
    all_keys: &HashSet<String>,
) -> bool {
    strings.iter().any(|string| {
        let Ok(tokens) = string.parse::<TokenStream>() else {
            return false;
        };
        !referenced_param_keys(&tokens, all_keys).is_empty()
    })
}

fn refs_subset_of(
    tokens: &TokenStream,
    all_keys: &HashSet<String>,
    available: &HashSet<String>,
) -> bool {
    referenced_param_keys(tokens, all_keys).is_subset(available)
}

fn parse_bound_string(string: &str) -> Vec<syn::WherePredicate> {
    let list =
        syn::punctuated::Punctuated::<syn::WherePredicate, syn::token::Comma>::parse_terminated
            .parse_str(string);
    match list {
        Ok(list) => list.into_iter().collect(),
        Err(_) => syn::parse_str::<syn::WherePredicate>(string)
            .into_iter()
            .collect(),
    }
}

fn parse_bound_predicates(
    strings: &[String],
    all_keys: &HashSet<String>,
    available: &HashSet<String>,
    existing: &[syn::WherePredicate],
    inline_bounds: &HashMap<String, HashSet<String>>,
) -> Vec<syn::WherePredicate> {
    let mut seen: HashSet<String> = existing
        .iter()
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect();
    let mut predicates = Vec::new();
    for predicate in strings.iter().flat_map(|string| parse_bound_string(string)) {
        if !refs_subset_of(&predicate.to_token_stream(), all_keys, available) {
            continue;
        }
        let predicate = strip_inline_duplicate_bounds(predicate, inline_bounds);
        let Some(predicate) = predicate else { continue };
        let text = predicate.to_token_stream().to_string();
        if seen.insert(text) {
            predicates.push(predicate);
        }
    }
    predicates
}

fn filter_punctuated<T, P>(
    input: &syn::punctuated::Punctuated<T, P>,
    keep: impl Fn(&T) -> bool,
) -> syn::punctuated::Punctuated<T, P>
where
    T: Clone,
    P: Default,
{
    let mut out = syn::punctuated::Punctuated::new();
    for value in input {
        if keep(value) {
            out.push(value.clone());
        }
    }
    out
}

fn strip_inline_duplicate_bounds(
    predicate: syn::WherePredicate,
    inline_bounds: &HashMap<String, HashSet<String>>,
) -> Option<syn::WherePredicate> {
    let syn::WherePredicate::Type(mut predicate_type) = predicate else {
        return Some(predicate);
    };
    let syn::Type::Path(type_path) = &predicate_type.bounded_ty else {
        return Some(syn::WherePredicate::Type(predicate_type));
    };
    if type_path.qself.is_some() || type_path.path.segments.len() != 1 {
        return Some(syn::WherePredicate::Type(predicate_type));
    }
    let name = type_path.path.segments[0].ident.to_string();
    let Some(inline) = inline_bounds.get(&name) else {
        return Some(syn::WherePredicate::Type(predicate_type));
    };
    let filtered = filter_punctuated(&predicate_type.bounds, |bound| {
        !inline.contains(&bound.to_token_stream().to_string())
    });
    predicate_type.bounds = filtered;
    if predicate_type.bounds.is_empty() {
        return None;
    }
    Some(syn::WherePredicate::Type(predicate_type))
}

struct AdapterScope {
    all_keys: HashSet<String>,
    kept_keys: HashSet<String>,
    available_keys: HashSet<String>,
}

impl AdapterScope {
    fn new(generics: &syn::Generics, kind: PatchAdapterKind, holder_type: &TokenStream) -> Self {
        let all_keys = generic_param_keys(generics);
        let kept_keys = referenced_param_keys(holder_type, &all_keys);
        let mut available_keys = kept_keys.clone();
        if matches!(kind, PatchAdapterKind::Deserialize) {
            available_keys.insert("'de".to_string());
        }
        Self {
            all_keys,
            kept_keys,
            available_keys,
        }
    }
}

fn adapter_param_ident(generics: &syn::Generics, kind: PatchAdapterKind) -> syn::Ident {
    let (preferred, fallback) = match kind {
        PatchAdapterKind::Serialize => ("S", "__gpui_form_serializer"),
        PatchAdapterKind::Deserialize => ("D", "__gpui_form_deserializer"),
    };
    let has_type_param = |name: &str| {
        generics
            .params
            .iter()
            .any(|param| matches!(param, syn::GenericParam::Type(param) if param.ident == name))
    };
    if !has_type_param(preferred) {
        format_ident!("{preferred}")
    } else if !has_type_param(fallback) {
        format_ident!("{fallback}")
    } else {
        format_ident!("{fallback}_type")
    }
}

fn kept_param(
    mut param: syn::GenericParam,
    scope: &AdapterScope,
    inline_bounds: &mut HashMap<String, HashSet<String>>,
) -> syn::GenericParam {
    match &mut param {
        syn::GenericParam::Type(type_param) => {
            let filtered = filter_punctuated(&type_param.bounds, |bound| {
                refs_subset_of(
                    &bound.to_token_stream(),
                    &scope.all_keys,
                    &scope.available_keys,
                )
            });
            type_param.bounds = filtered;
            // why: Rust rejects generic parameter defaults on functions.
            type_param.eq_token = None;
            type_param.default = None;
            inline_bounds.insert(
                type_param.ident.to_string(),
                type_param
                    .bounds
                    .iter()
                    .map(|bound| bound.to_token_stream().to_string())
                    .collect(),
            );
        },
        syn::GenericParam::Lifetime(lifetime_param) => {
            let filtered = filter_punctuated(&lifetime_param.bounds, |bound| {
                let bound_key = format!("'{}", bound.ident);
                !scope.all_keys.contains(&bound_key) || scope.available_keys.contains(&bound_key)
            });
            lifetime_param.bounds = filtered;
        },
        syn::GenericParam::Const(_) => {},
    }
    param
}

fn insert_de_lifetime(generics: &mut syn::Generics) {
    let has_de = generics.params.iter().any(
        |param| matches!(param, syn::GenericParam::Lifetime(param) if param.lifetime.ident == "de"),
    );
    if has_de {
        return;
    }
    generics.params.insert(
        0,
        syn::GenericParam::Lifetime(syn::LifetimeParam {
            attrs: Vec::new(),
            lifetime: syn::Lifetime::new("'de", proc_macro2::Span::call_site()),
            colon_token: None,
            bounds: syn::punctuated::Punctuated::new(),
        }),
    );
}

fn serde_trait_predicate(kind: PatchAdapterKind, param_ident: &syn::Ident) -> syn::WherePredicate {
    match kind {
        PatchAdapterKind::Serialize => {
            syn::parse_quote!(#param_ident: ::serde::ser::Serializer)
        },
        PatchAdapterKind::Deserialize => {
            syn::parse_quote!(#param_ident: ::serde::Deserializer<'de>)
        },
    }
}

fn surviving_predicates(
    original_generics: &syn::Generics,
    scope: &AdapterScope,
    extra_bound_strings: &[String],
    inline_bounds: &HashMap<String, HashSet<String>>,
) -> Vec<syn::WherePredicate> {
    let mut predicates: Vec<syn::WherePredicate> = Vec::new();
    if let Some(original_where) = &original_generics.where_clause {
        for predicate in &original_where.predicates {
            if refs_subset_of(
                &predicate.to_token_stream(),
                &scope.all_keys,
                &scope.available_keys,
            ) {
                predicates.push(predicate.clone());
            }
        }
    }
    predicates.extend(parse_bound_predicates(
        extra_bound_strings,
        &scope.all_keys,
        &scope.available_keys,
        &predicates,
        inline_bounds,
    ));
    predicates
}

// why: serde calls the adapter without a turbofish, so every generic must be inferable from its arguments.
pub(super) fn patch_adapter_generics(
    original_generics: &syn::Generics,
    kind: PatchAdapterKind,
    holder_type: &TokenStream,
    extra_bound_strings: &[String],
) -> (syn::Ident, TokenStream, TokenStream) {
    let param_ident = adapter_param_ident(original_generics, kind);
    let scope = AdapterScope::new(original_generics, kind, holder_type);

    let mut inline_bounds: HashMap<String, HashSet<String>> = HashMap::new();
    let mut kept_params: Vec<syn::GenericParam> = Vec::new();
    for param in &original_generics.params {
        if !scope.kept_keys.contains(&generic_param_key(param)) {
            continue;
        }
        kept_params.push(kept_param(param.clone(), &scope, &mut inline_bounds));
    }

    let mut generics = original_generics.clone();
    generics.params = kept_params.into_iter().collect();
    generics.where_clause = None;
    if kind == PatchAdapterKind::Deserialize {
        insert_de_lifetime(&mut generics);
    }
    generics
        .params
        .push(syn::GenericParam::Type(syn::TypeParam {
            attrs: Vec::new(),
            ident: param_ident.clone(),
            colon_token: None,
            bounds: syn::punctuated::Punctuated::new(),
            eq_token: None,
            default: None,
        }));

    let mut predicates = surviving_predicates(
        original_generics,
        &scope,
        extra_bound_strings,
        &inline_bounds,
    );
    predicates.push(serde_trait_predicate(kind, &param_ident));
    let where_clause = generics
        .where_clause
        .get_or_insert_with(|| syn::WhereClause {
            where_token: syn::token::Where {
                span: proc_macro2::Span::call_site(),
            },
            predicates: syn::punctuated::Punctuated::new(),
        });
    where_clause.predicates.extend(predicates);

    let (impl_generics, _ty_generics, where_clause) = generics.split_for_impl();
    let where_tokens = where_clause
        .map(|where_clause| quote! { #where_clause })
        .unwrap_or_default();
    (param_ident, quote! { #impl_generics }, where_tokens)
}
