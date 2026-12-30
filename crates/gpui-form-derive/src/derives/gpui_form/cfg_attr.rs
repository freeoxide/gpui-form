use proc_macro2::{TokenStream, TokenTree};
use syn::{Attribute, DeriveInput, Meta};

pub fn flatten_cfg_attr_in_derive_input(mut input: DeriveInput) -> DeriveInput {
    input.attrs = flatten_attrs(input.attrs);

    if let syn::Data::Struct(ref mut data_struct) = input.data {
        for field in data_struct.fields.iter_mut() {
            field.attrs = flatten_attrs(field.attrs.clone());
        }
    }

    input
}

pub fn flatten_attrs(attrs: Vec<Attribute>) -> Vec<Attribute> {
    let mut out = Vec::new();
    let mut conditions: Vec<TokenStream> = Vec::new();
    for attr in attrs {
        flatten_one(attr, &mut conditions, &mut out);
    }
    out
}

fn flatten_one(attr: Attribute, conditions: &mut Vec<TokenStream>, out: &mut Vec<Attribute>) {
    if !attr.path().is_ident("cfg_attr") {
        out.push(attr);
        return;
    }
    let tokens = match &attr.meta {
        Meta::List(list) => list.tokens.clone(),
        _ => return,
    };
    let chunks = split_top_level_commas(tokens);
    if chunks.len() < 2 {
        return;
    }
    let mut iter = chunks.into_iter();
    let Some(condition) = iter.next() else {
        return;
    };
    conditions.push(condition);
    for chunk in iter {
        if evaluate_conditions(conditions) == Some(false) {
            continue;
        }
        let Ok(meta) = syn::parse2::<Meta>(chunk) else {
            continue;
        };
        if meta.path().is_ident("cfg_attr") {
            let synthetic = Attribute {
                pound_token: Default::default(),
                style: syn::AttrStyle::Outer,
                bracket_token: Default::default(),
                meta,
            };
            flatten_one(synthetic, conditions, out);
        } else {
            out.push(Attribute {
                pound_token: Default::default(),
                style: syn::AttrStyle::Outer,
                bracket_token: Default::default(),
                meta,
            });
        }
    }
    conditions.pop();
}

fn split_top_level_commas(tokens: TokenStream) -> Vec<TokenStream> {
    let mut chunks = Vec::new();
    let mut current = TokenStream::new();
    for tree in tokens {
        match &tree {
            TokenTree::Punct(punct) if punct.as_char() == ',' => {
                chunks.push(current);
                current = TokenStream::new();
            },
            _ => current.extend(std::iter::once(tree)),
        }
    }
    chunks.push(current);
    chunks
}

/// Evaluate all enclosing cfg_attr predicates combined with AND.
/// Some(false) if any is statically false, Some(true) if all are
/// statically true, otherwise None (unevaluable, e.g. consumer features).
fn evaluate_conditions(conditions: &[TokenStream]) -> Option<bool> {
    let mut all_true = true;
    for condition in conditions {
        match evaluate_condition(condition) {
            Some(false) => return Some(false),
            Some(true) => {},
            None => all_true = false,
        }
    }
    if all_true { Some(true) } else { None }
}

fn evaluate_condition(tokens: &TokenStream) -> Option<bool> {
    if tokens.is_empty() {
        return None;
    }
    // why: syn::Meta cannot parse the boolean literals `true`/`false`.
    let rendered = tokens.to_string();
    let compact: String = rendered.chars().filter(|ch| !ch.is_whitespace()).collect();
    if compact == "true" {
        return Some(true);
    }
    if compact == "false" {
        return Some(false);
    }
    let meta: Meta = syn::parse2(tokens.clone()).ok()?;
    evaluate_meta(&meta)
}

fn evaluate_meta(meta: &Meta) -> Option<bool> {
    match meta {
        Meta::Path(path) => {
            if path.is_ident("true") {
                Some(true)
            } else if path.is_ident("false") {
                Some(false)
            } else {
                None
            }
        },
        Meta::List(list) => {
            let children: Vec<TokenStream> = split_top_level_commas(list.tokens.clone())
                .into_iter()
                .filter(|chunk| !chunk.is_empty())
                .collect();
            if list.path.is_ident("all") {
                evaluate_all(&children)
            } else if list.path.is_ident("any") {
                evaluate_any(&children)
            } else if list.path.is_ident("not") {
                if children.len() == 1 {
                    evaluate_condition(&children[0]).map(|b| !b)
                } else {
                    None
                }
            } else {
                None
            }
        },
        Meta::NameValue(_) => None,
    }
}

fn evaluate_all(children: &[TokenStream]) -> Option<bool> {
    let mut all_true = true;
    for child in children {
        match evaluate_condition(child) {
            Some(false) => return Some(false),
            Some(true) => {},
            None => all_true = false,
        }
    }
    if all_true { Some(true) } else { None }
}

fn evaluate_any(children: &[TokenStream]) -> Option<bool> {
    let mut all_false = true;
    for child in children {
        match evaluate_condition(child) {
            Some(true) => return Some(true),
            Some(false) => {},
            None => all_false = false,
        }
    }
    if all_false { Some(false) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    fn eval(tokens: TokenStream) -> Option<bool> {
        evaluate_condition(&tokens)
    }

    #[test]
    fn static_predicates_evaluate() {
        assert_eq!(eval(quote!(all())), Some(true));
        assert_eq!(eval(quote!(any())), Some(false));
        assert_eq!(eval(quote!(true)), Some(true));
        assert_eq!(eval(quote!(false)), Some(false));
        assert_eq!(eval(quote!(not(all()))), Some(false));
        assert_eq!(eval(quote!(not(any()))), Some(true));
        assert_eq!(eval(quote!(not(true))), Some(false));
        assert_eq!(eval(quote!(all(any(), feature = "foo"))), Some(false));
        assert_eq!(eval(quote!(any(all(), feature = "foo"))), Some(true));
        assert_eq!(eval(quote!(all(true, feature = "foo"))), None);
        assert_eq!(eval(quote!(any(false, feature = "foo"))), None);
        assert_eq!(eval(quote!(feature = "ui")), None);
        assert_eq!(eval(quote!(target_os = "linux")), None);
        assert_eq!(eval(quote!(any(true, feature = "foo"))), Some(true));
        assert_eq!(eval(quote!(all(false, feature = "foo"))), Some(false));
    }

    #[test]
    fn statically_false_cfg_attr_is_dropped() {
        let attrs: Vec<Attribute> = vec![
            syn::parse_quote!(#[cfg_attr(any(), gpui_form(skip))]),
            syn::parse_quote!(#[cfg_attr(not(all()), gpui_form(serde(rename = "bad")))]),
            syn::parse_quote!(#[cfg_attr(all(any(), feature = "foo"), gpui_form(skip))]),
            syn::parse_quote!(#[cfg_attr(all(), gpui_form(skip))]),
            syn::parse_quote!(#[cfg_attr(not(any()), gpui_form(skip))]),
            syn::parse_quote!(#[cfg_attr(feature = "ui", gpui_form(skip))]),
            syn::parse_quote!(#[cfg_attr(all(), cfg_attr(any(), gpui_form(skip)))]),
            syn::parse_quote!(#[cfg_attr(any(), cfg_attr(all(), gpui_form(skip)))]),
            syn::parse_quote!(#[gpui_form(component(input))]),
        ];
        let flat = flatten_attrs(attrs);
        let rendered: Vec<String> = flat
            .iter()
            .map(|a| {
                use quote::ToTokens as _;
                a.to_token_stream().to_string()
            })
            .collect();
        assert_eq!(rendered.len(), 4, "{rendered:?}");
        assert!(rendered.iter().all(|r| !r.contains("bad")), "{rendered:?}");
    }
}
