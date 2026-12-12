use proc_macro2::TokenStream;
use quote::{ToTokens as _, format_ident, quote};
use std::collections::HashSet;
use syn::DeriveInput;
use syn::parse::Parser as _;

use crate::derives::gpui_form::errors::participates_in_field_errors;
use crate::derives::gpui_form::structs::{FieldComposition, FieldOptionality, SerdeStructAttrs};

use crate::derives::gpui_form::value_holder::{
    effective_list_item_type, form_base_type, form_field_type_tokens, should_wrap,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PatchAdapterKind {
    Serialize,
    Deserialize,
}

/// Stable key for a generic parameter: the bare name for type/const
/// parameters and the quoted name for lifetimes.
fn generic_param_key(param: &syn::GenericParam) -> String {
    match param {
        syn::GenericParam::Type(param) => param.ident.to_string(),
        syn::GenericParam::Const(param) => param.ident.to_string(),
        syn::GenericParam::Lifetime(param) => format!("'{}", param.lifetime.ident),
    }
}

fn generic_param_keys(generics: &syn::Generics) -> HashSet<String> {
    generics.params.iter().map(generic_param_key).collect()
}

/// Identifiers and lifetime names appearing in a token stream. A quote
/// punct followed by an ident is a lifetime and is consumed as such, so
/// its name never also registers as a plain identifier.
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

/// Subset of `all_keys` (form generic parameter keys) referenced by a
/// token stream: plain identifiers for type/const parameters and quoted
/// names for lifetimes.
fn referenced_param_keys(tokens: &TokenStream, all_keys: &HashSet<String>) -> HashSet<String> {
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

/// Whether any bound string mentions a form generic parameter (the
/// string content is tokenized, so identifiers and lifetimes inside it
/// are visible).
fn bound_strings_reference_params(strings: &[String], all_keys: &HashSet<String>) -> bool {
    strings.iter().any(|string| {
        let Ok(tokens) = string.parse::<TokenStream>() else {
            return false;
        };
        !referenced_param_keys(&tokens, all_keys).is_empty()
    })
}

/// Whether every form parameter referenced by `tokens` is in `available`.
fn refs_subset_of(
    tokens: &TokenStream,
    all_keys: &HashSet<String>,
    available: &HashSet<String>,
) -> bool {
    referenced_param_keys(tokens, all_keys).is_subset(available)
}

/// Parse user bound strings into where predicates, keeping only
/// predicates whose referenced form parameters are all available, and
/// dropping exact duplicates of `existing` (by token text) plus bounds
/// already present inline on the kept parameter a predicate bounds.
/// `inline_bounds` maps a kept type parameter name to the token text of
/// its inline bounds.
fn parse_bound_predicates(
    strings: &[String],
    all_keys: &HashSet<String>,
    available: &HashSet<String>,
    existing: &[syn::WherePredicate],
    inline_bounds: &std::collections::HashMap<String, HashSet<String>>,
) -> Vec<syn::WherePredicate> {
    let mut seen: HashSet<String> = existing
        .iter()
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect();
    let mut predicates = Vec::new();
    for string in strings {
        let parsed: Vec<syn::WherePredicate> = match syn::punctuated::Punctuated::<
            syn::WherePredicate,
            syn::token::Comma,
        >::parse_terminated
            .parse_str(string)
        {
            Ok(list) => list.into_iter().collect(),
            Err(_) => match syn::parse_str::<syn::WherePredicate>(string) {
                Ok(predicate) => vec![predicate],
                Err(_) => continue,
            },
        };
        for predicate in parsed {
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
    }
    predicates
}

/// Rebuild a punctuated sequence keeping only values `keep` accepts.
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

/// Drop bounds of a type predicate that merely repeat the inline bounds
/// of the (single-ident) parameter it bounds, so an adapter never
/// carries duplicate bounds.
fn strip_inline_duplicate_bounds(
    predicate: syn::WherePredicate,
    inline_bounds: &std::collections::HashMap<String, HashSet<String>>,
) -> Option<syn::WherePredicate> {
    match predicate {
        syn::WherePredicate::Type(mut predicate_type) => {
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
                None
            } else {
                Some(syn::WherePredicate::Type(predicate_type))
            }
        },
        other => Some(other),
    }
}

/// Generics for a generated patch serde adapter: only the form generic
/// parameters actually referenced by `holder_type` (so serde can infer
/// every parameter from the field value or deserializer it passes),
/// merged with the serde trait parameter. Where predicates and inline
/// bounds referencing a dropped parameter are filtered out, and user
/// `bound` predicates for this direction (`extra_bound_strings`, from
/// struct- and field-level `#[gpui_form(serde(bound = ...))]`) whose
/// parameters are all kept are appended to the where clause. Returns
/// the serde parameter ident along with the angle-bracketed generics
/// and where clause tokens.
fn patch_adapter_generics(
    original_generics: &syn::Generics,
    kind: PatchAdapterKind,
    holder_type: &TokenStream,
    extra_bound_strings: &[String],
) -> (syn::Ident, TokenStream, TokenStream) {
    let (preferred, fallback) = match kind {
        PatchAdapterKind::Serialize => ("S", "__gpui_form_serializer"),
        PatchAdapterKind::Deserialize => ("D", "__gpui_form_deserializer"),
    };
    let has_type_param = |name: &str| {
        original_generics
            .params
            .iter()
            .any(|param| matches!(param, syn::GenericParam::Type(param) if param.ident == name))
    };
    let param_ident = if !has_type_param(preferred) {
        format_ident!("{preferred}")
    } else if !has_type_param(fallback) {
        format_ident!("{fallback}")
    } else {
        format_ident!("{fallback}_type")
    };

    let all_keys = generic_param_keys(original_generics);
    let kept_keys = referenced_param_keys(holder_type, &all_keys);
    let mut available_keys = kept_keys.clone();
    if matches!(kind, PatchAdapterKind::Deserialize) {
        available_keys.insert("'de".to_string());
    }

    // Keep only parameters referenced by holder_type. Within a kept
    // parameter, drop inline bounds (and any default; function
    // parameters cannot carry defaults) that reference a dropped form
    // parameter, so such a bound can never resurrect an uninferable
    // parameter in the adapter signature.
    let mut inline_bounds: std::collections::HashMap<String, HashSet<String>> =
        std::collections::HashMap::new();
    let mut kept_params: Vec<syn::GenericParam> = Vec::new();
    for param in &original_generics.params {
        let key = generic_param_key(param);
        if !kept_keys.contains(&key) {
            continue;
        }
        let mut param = param.clone();
        match &mut param {
            syn::GenericParam::Type(type_param) => {
                let filtered = filter_punctuated(&type_param.bounds, |bound| {
                    refs_subset_of(&bound.to_token_stream(), &all_keys, &available_keys)
                });
                type_param.bounds = filtered;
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
                    !all_keys.contains(&bound_key) || available_keys.contains(&bound_key)
                });
                lifetime_param.bounds = filtered;
            },
            syn::GenericParam::Const(_) => {},
        }
        kept_params.push(param);
    }

    let mut generics = original_generics.clone();
    generics.params = kept_params.into_iter().collect();
    generics.where_clause = None;
    if kind == PatchAdapterKind::Deserialize {
        let has_de = generics.params.iter().any(|param| {
            matches!(param, syn::GenericParam::Lifetime(param) if param.lifetime.ident == "de")
        });
        if !has_de {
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

    // Form where predicates survive only when every form parameter
    // they mention is kept (or is the deserialize lifetime), followed
    // by the user bound predicates for this direction.
    let mut predicates: Vec<syn::WherePredicate> = Vec::new();
    if let Some(original_where) = &original_generics.where_clause {
        for predicate in &original_where.predicates {
            if refs_subset_of(&predicate.to_token_stream(), &all_keys, &available_keys) {
                predicates.push(predicate.clone());
            }
        }
    }
    predicates.extend(parse_bound_predicates(
        extra_bound_strings,
        &all_keys,
        &available_keys,
        &predicates,
        &inline_bounds,
    ));

    let predicate: syn::WherePredicate = match kind {
        PatchAdapterKind::Serialize => {
            syn::parse_quote!(#param_ident: ::serde::ser::Serializer)
        },
        PatchAdapterKind::Deserialize => {
            syn::parse_quote!(#param_ident: ::serde::Deserializer<'de>)
        },
    };
    predicates.push(predicate);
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
/// Generates `<Name>FormState` and `<Name>FormPatch` for one form, spliced into
/// the derive output. `enable_validation` gates the koruma validation cache and
/// its methods; callers pass the holder's `needs_koruma_derive` gate, non-generic only.
pub fn generate_form_state(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    enable_validation: bool,
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    let original_ident = &original_input.ident;
    let holder_ident = format_ident!("{}FormValueHolder", original_ident);
    let path_ident = format_ident!("{}FormPath", original_ident);
    let state_ident = format_ident!("{}FormState", original_ident);
    let patch_ident = format_ident!("{}FormPatch", original_ident);
    let errors_ident = format_ident!("{}FormFieldErrors", original_ident);
    let error_enum_ident = format_ident!("{}FormFieldError", original_ident);

    let generics = &original_input.generics;
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();

    let non_skipped: Vec<&FieldOptionality> = fields.iter().filter(|f| !f.skip).collect();

    // A zero-variant enum cannot reference `'a` (E0392); carry the lifetime only
    // when at least one field participates (mirrors errors.rs).
    let error_enum_has_variants = fields.iter().any(participates_in_field_errors);
    let error_enum_lifetime = if error_enum_has_variants {
        quote! { <'_> }
    } else {
        quote! {}
    };
    let validation_field = if enable_validation {
        quote! {
            /// Outcome cache for a live `is_valid` (fresh iff `current == validated snapshot`).
            validation: ::gpui_form::core::ValidationCache<#holder_ident #ty_generics, #errors_ident>,
        }
    } else {
        quote! {}
    };
    let validation_init = if enable_validation {
        quote! { validation: ::gpui_form::core::ValidationCache::new(), }
    } else {
        quote! {}
    };
    let invalidate_stmt = if enable_validation {
        quote! { self.validation.invalidate(); }
    } else {
        quote! {}
    };
    let state_struct_doc = if enable_validation {
        quote! {
            /// Per-form state facade composing the standalone core primitives (`FormState`, `TouchedFields`, and the validation-outcome cache), keyed by typed `<Name>FormPath` values.
        }
    } else {
        quote! {
            /// Per-form state facade composing the standalone core primitives (`FormState`, `TouchedFields`), keyed by typed `<Name>FormPath` values.
        }
    };
    let new_method = if enable_validation {
        quote! {
            /// Create a facade whose baseline and current both start as `holder`, with an empty touched set and validation cache.
            pub fn new(holder: #holder_ident #ty_generics) -> Self {
                Self {
                    state: ::gpui_form::core::FormState::new(holder),
                    touched: ::gpui_form::core::TouchedFields::new(#path_ident::FIELD_COUNT),
                    #validation_init
                }
            }
        }
    } else {
        quote! {
            /// Create a facade whose baseline and current both start as `holder` and whose touched set starts empty.
            pub fn new(holder: #holder_ident #ty_generics) -> Self {
                Self {
                    state: ::gpui_form::core::FormState::new(holder),
                    touched: ::gpui_form::core::TouchedFields::new(#path_ident::FIELD_COUNT),
                }
            }
        }
    };
    let validation_methods = if enable_validation {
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
    } else {
        quote! {}
    };
    let state_mut_method = if enable_validation {
        quote! {
            /// Mutably borrow the wrapped core state (escape hatch: no touched-set or validation-cache invalidation).
            pub fn state_mut(
                &mut self,
            ) -> &mut ::gpui_form::core::FormState<#holder_ident #ty_generics> {
                &mut self.state
            }
        }
    } else {
        quote! {
            /// Mutably borrow the wrapped core state (escape hatch: does not touch the touched set).
            pub fn state_mut(
                &mut self,
            ) -> &mut ::gpui_form::core::FormState<#holder_ident #ty_generics> {
                &mut self.state
            }
        }
    };

    let is_field_dirty_arms: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            let field_name_str = field_name.to_string();
            let compare = quote! {
                self.state.current().#field_name != self.state.baseline().#field_name
            };
            match &f.composition {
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
        })
        .collect();
    let is_field_dirty_unknown_arm = if is_field_dirty_arms.is_empty() {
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

    let list_facade_methods: Vec<TokenStream> = non_skipped
        .iter()
        .filter_map(|f| match &f.composition {
            FieldComposition::List { holder_item, .. } => {
                let holder_item = effective_list_item_type(f, holder_item);
                let field_name = &f.field_name;
                let field_name_str = field_name.to_string();
                let add_name = format_ident!("add_{}", field_name);
                let remove_name = format_ident!("remove_{}", field_name);
                let insert_name = format_ident!("insert_{}", field_name);
                let move_name = format_ident!("move_{}", field_name);
                let swap_name = format_ident!("swap_{}", field_name);
                if f.was_optional {
                    Some(quote! {
                        /// Append one item to this list field (delegates to the holder).
                        pub fn #add_name(&mut self, value: #holder_item) {
                            self.current_mut().#add_name(value);
                        }

                        /// Remove the item at `index`, remapping per-item touched paths. No-op (no remap) when the optional list is `None`.
                        pub fn #remove_name(&mut self, index: usize) {
                            if self.state.current().#field_name.is_some() {
                                self.current_mut().#remove_name(index);
                                self.touched.on_list_remove(#field_name_str, index);
                            }
                        }

                        /// Insert one item at `index` (creating the list if the field was `None`), remapping per-item touched paths only when a list already existed.
                        pub fn #insert_name(&mut self, index: usize, value: #holder_item) {
                            let had_list = self.state.current().#field_name.is_some();
                            self.current_mut().#insert_name(index, value);
                            if had_list {
                                self.touched.on_list_insert(#field_name_str, index);
                            }
                        }

                        /// Move the item at `from` to `to`, remapping per-item touched paths. No-op (no remap) when the optional list is `None`.
                        pub fn #move_name(&mut self, from: usize, to: usize) {
                            if self.state.current().#field_name.is_some() {
                                self.current_mut().#move_name(from, to);
                                self.touched.on_list_move(#field_name_str, from, to);
                            }
                        }

                        /// Swap the items at `a` and `b`, remapping per-item touched paths. No-op (no remap) when the optional list is `None`.
                        pub fn #swap_name(&mut self, a: usize, b: usize) {
                            if self.state.current().#field_name.is_some() {
                                self.current_mut().#swap_name(a, b);
                                self.touched.on_list_swap(#field_name_str, a, b);
                            }
                        }
                    })
                } else {
                    Some(quote! {
                        /// Append one item to this list field (delegates to the holder).
                        pub fn #add_name(&mut self, value: #holder_item) {
                            self.current_mut().#add_name(value);
                        }

                        /// Remove the item at `index`, remapping per-item touched paths.
                        pub fn #remove_name(&mut self, index: usize) {
                            self.current_mut().#remove_name(index);
                            self.touched.on_list_remove(#field_name_str, index);
                        }

                        /// Insert one item at `index`, remapping per-item touched paths.
                        pub fn #insert_name(&mut self, index: usize, value: #holder_item) {
                            self.current_mut().#insert_name(index, value);
                            self.touched.on_list_insert(#field_name_str, index);
                        }

                        /// Move the item at `from` to `to`, remapping per-item touched paths.
                        pub fn #move_name(&mut self, from: usize, to: usize) {
                            self.current_mut().#move_name(from, to);
                            self.touched.on_list_move(#field_name_str, from, to);
                        }

                        /// Swap the items at `a` and `b`, remapping per-item touched paths.
                        pub fn #swap_name(&mut self, a: usize, b: usize) {
                            self.current_mut().#swap_name(a, b);
                            self.touched.on_list_swap(#field_name_str, a, b);
                        }
                    })
                }
            },
            _ => None,
        })
        .collect();

    let reset_field_arms: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            let field_name_str = field_name.to_string();
            let ctor_ident = if f.composition.is_flat() {
                field_name.clone()
            } else {
                format_ident!("{}_root", field_name)
            };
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
        })
        .collect();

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
    let patch_struct_serde_attr: TokenStream = if cfg!(feature = "serde") {
        struct_serde
            .map(SerdeStructAttrs::patch_tokens)
            .unwrap_or_default()
    } else {
        TokenStream::new()
    };

    let patch_between_fields: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            quote! {
                #field_name: (from.#field_name != to.#field_name)
                    .then(|| to.#field_name.clone())
            }
        })
        .collect();

    let patch_is_empty_checks: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            quote! { self.#field_name.is_none() }
        })
        .collect();
    let patch_is_empty_body = if patch_is_empty_checks.is_empty() {
        quote! { true }
    } else {
        quote! { #(#patch_is_empty_checks)&&* }
    };

    let patch_changed_fields_pushes: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            let ctor_ident = if f.composition.is_flat() {
                field_name.clone()
            } else {
                format_ident!("{}_root", field_name)
            };
            quote! {
                if self.#field_name.is_some() {
                    changed.push(#path_ident::#ctor_ident());
                }
            }
        })
        .collect();

    let patch_apply_stmts: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            quote! {
                if let Some(value) = self.#field_name {
                    holder.#field_name = value;
                }
            }
        })
        .collect();

    let double_option_helper_ident =
        format_ident!("__gpui_form_patch_de_double_option_{}", original_ident);
    let mut patch_helper_tokens: Vec<TokenStream> = Vec::new();
    let mut patch_needs_double_helper = false;
    if cfg!(feature = "serde") {
        for f in &non_skipped {
            let Some(serde_attrs) = &f.serde else {
                if should_wrap(f) {
                    patch_needs_double_helper = true;
                }
                continue;
            };
            let skip = serde_attrs.has("skip");
            let skip_serializing = skip || serde_attrs.has("skip_serializing");
            let skip_deserializing = skip || serde_attrs.has("skip_deserializing");
            let with_path = serde_attrs.lit_str_value("with");
            let serialize_with = serde_attrs.lit_str_value("serialize_with");
            let deserialize_with = serde_attrs.lit_str_value("deserialize_with");
            let holder_type = form_field_type_tokens(f);
            let mut serialize_bound_strings = struct_serde
                .map(|attrs| attrs.bound_strings_for(true))
                .unwrap_or_default();
            serialize_bound_strings.extend(serde_attrs.bound_strings_for(true));
            let mut deserialize_bound_strings = struct_serde
                .map(|attrs| attrs.bound_strings_for(false))
                .unwrap_or_default();
            deserialize_bound_strings.extend(serde_attrs.bound_strings_for(false));
            if !skip_serializing
                && let Some(ser_str) = serialize_with
                    .or_else(|| with_path.clone().map(|path| format!("{path}::serialize")))
                && let Ok(ser_path) = syn::parse_str::<syn::Path>(&ser_str)
            {
                let adapter_ident = format_ident!(
                    "__gpui_form_patch_serialize_{}_{}",
                    original_ident,
                    f.field_name
                );
                let (serializer_ident, adapter_generics, adapter_where) = patch_adapter_generics(
                    &original_input.generics,
                    PatchAdapterKind::Serialize,
                    &holder_type,
                    &serialize_bound_strings,
                );
                patch_helper_tokens.push(quote! {
                    #[doc(hidden)]
                    #[allow(dead_code, non_snake_case, non_camel_case_types)]
                    fn #adapter_ident #adapter_generics(
                        value: &::core::option::Option<#holder_type>,
                        serializer: #serializer_ident,
                    ) -> ::core::result::Result<#serializer_ident::Ok, #serializer_ident::Error>
                    #adapter_where
                    {
                        match value {
                            ::core::option::Option::Some(v) => #ser_path(v, serializer),
                            ::core::option::Option::None => serializer.serialize_none(),
                        }
                    }
                });
            }
            if !skip_deserializing
                && let Some(de_str) = deserialize_with
                    .clone()
                    .or_else(|| with_path.clone().map(|path| format!("{path}::deserialize")))
                && let Ok(de_path) = syn::parse_str::<syn::Path>(&de_str)
            {
                let adapter_ident = format_ident!(
                    "__gpui_form_patch_deserialize_{}_{}",
                    original_ident,
                    f.field_name
                );
                let (deserializer_ident, adapter_generics, adapter_where) = patch_adapter_generics(
                    &original_input.generics,
                    PatchAdapterKind::Deserialize,
                    &holder_type,
                    &deserialize_bound_strings,
                );
                patch_helper_tokens.push(quote! {
                    #[doc(hidden)]
                    #[allow(dead_code, non_snake_case, non_camel_case_types)]
                    fn #adapter_ident #adapter_generics(
                        deserializer: #deserializer_ident,
                    ) -> ::core::result::Result<
                        ::core::option::Option<#holder_type>,
                        #deserializer_ident::Error,
                    >
                    #adapter_where
                    {
                        #de_path(deserializer).map(::core::option::Option::Some)
                    }
                });
            }
            if !skip_deserializing
                && deserialize_with.is_none()
                && with_path.is_none()
                && should_wrap(f)
            {
                patch_needs_double_helper = true;
            }
        }
    }
    let double_option_helper_tokens = if cfg!(feature = "serde") && patch_needs_double_helper {
        let helper_ident = &double_option_helper_ident;
        quote! {
            #[doc(hidden)]
            #[allow(dead_code, non_snake_case)]
            fn #helper_ident<'de, D, T>(
                deserializer: D,
            ) -> ::core::result::Result<
                ::core::option::Option<::core::option::Option<T>>,
                D::Error,
            >
            where
                D: ::serde::Deserializer<'de>,
                T: ::serde::Deserialize<'de>,
            {
                ::serde::Deserialize::deserialize(deserializer).map(::core::option::Option::Some)
            }
        }
    } else {
        TokenStream::new()
    };

    let form_param_keys = generic_param_keys(&original_input.generics);
    let struct_has_deserialize_bound =
        struct_serde.is_some_and(|attrs| !attrs.bound_strings_for(false).is_empty());

    let patch_struct_fields: Vec<TokenStream> = non_skipped
        .iter()
        .map(|f| {
            let field_name = &f.field_name;
            let field_type = form_field_type_tokens(f);
            let serde_attr: TokenStream = if cfg!(feature = "serde") {
                let mut segments: Vec<TokenStream> = f
                    .serde
                    .as_ref()
                    .map(|s| s.patch_segments())
                    .unwrap_or_default();
                let has_segment = |key: &str| f.serde.as_ref().is_some_and(|attrs| attrs.has(key));
                let serde_skip = has_segment("skip");
                let skip_serializing = serde_skip || has_segment("skip_serializing");
                let skip_deserializing = serde_skip || has_segment("skip_deserializing");
                let has_custom_serialize = has_segment("serialize_with") || has_segment("with");
                let has_custom_deserialize = has_segment("deserialize_with") || has_segment("with");
                if has_custom_serialize && !skip_serializing {
                    let adapter_name = format_ident!(
                        "__gpui_form_patch_serialize_{}_{}",
                        original_ident,
                        f.field_name
                    )
                    .to_string();
                    segments.push(quote! { serialize_with = #adapter_name });
                }
                if has_custom_deserialize && !skip_deserializing {
                    let adapter_name = format_ident!(
                        "__gpui_form_patch_deserialize_{}_{}",
                        original_ident,
                        f.field_name
                    )
                    .to_string();
                    segments.push(quote! { deserialize_with = #adapter_name });
                } else if !skip_deserializing && should_wrap(f) {
                    let helper_name = double_option_helper_ident.to_string();
                    segments.push(quote! { deserialize_with = #helper_name });
                }
                // Field-level deserialize bound for the double-option
                // helper: serde suppresses inferred bounds for
                // deserialize_with fields, so a wrapped field whose
                // base type mentions a form parameter needs this bound
                // on the field itself (never struct-wide, which would
                // suppress inference for plain generic fields). Skipped
                // only when the user already supplied a *deserialize*
                // bound (field or struct, plain or split) that the
                // patch mirrors; a serialize-only bound does not
                // satisfy the helper. A user field bound is mirrored
                // verbatim when the field has a custom serde adapter
                // or mentions a form parameter. When a mirrored field
                // bound is serialize-only and the generated deserialize
                // bound is needed, merge both into a single bound(...)
                // segment (serde rejects duplicate field bounds);
                // otherwise the generated deserialize-only bound can
                // sit alongside a struct-level serialize-only bound.
                let field_has_bound = f.serde.as_ref().is_some_and(|attrs| attrs.has_bound());
                let field_has_deserialize_bound = f
                    .serde
                    .as_ref()
                    .is_some_and(|attrs| !attrs.bound_strings_for(false).is_empty());
                let field_bound_refs_params = f.serde.as_ref().is_some_and(|attrs| {
                    let mut strings = attrs.bound_strings_for(true);
                    strings.extend(attrs.bound_strings_for(false));
                    bound_strings_reference_params(&strings, &form_param_keys)
                });
                let mirror_field_bound = field_has_bound
                    && (has_custom_serialize
                        || has_custom_deserialize
                        || field_bound_refs_params);
                let generated_deserialize_bound: Option<String> = if !has_custom_deserialize
                    && !field_has_deserialize_bound
                    && !struct_has_deserialize_bound
                    && !skip_deserializing
                    && should_wrap(f)
                {
                    let base_type = form_base_type(f);
                    let base_tokens = quote! { #base_type };
                    if !referenced_param_keys(&base_tokens, &form_param_keys).is_empty() {
                        Some(format!("{}: ::serde::Deserialize<'de>", base_tokens))
                    } else {
                        None
                    }
                } else {
                    None
                };
                if mirror_field_bound
                    && let Some(deserialize_bound) = &generated_deserialize_bound
                {
                    // Serialize-only here: no deserialize bound above.
                    let deserialize_bound = deserialize_bound.as_str();
                    let serialize_bound_strings = f
                        .serde
                        .as_ref()
                        .map(|attrs| attrs.bound_strings_for(true))
                        .unwrap_or_default();
                    if serialize_bound_strings.is_empty() {
                        segments.push(quote! { bound(deserialize = #deserialize_bound) });
                    } else {
                        let serialize_bound = serialize_bound_strings.join(", ");
                        segments.push(
                            quote! { bound(serialize = #serialize_bound, deserialize = #deserialize_bound) },
                        );
                    }
                } else {
                    if mirror_field_bound
                        && let Some(bound_token) =
                            f.serde.as_ref().and_then(|attrs| attrs.bound_token())
                    {
                        segments.push(bound_token);
                    }
                    if let Some(deserialize_bound) = &generated_deserialize_bound {
                        let deserialize_bound = deserialize_bound.as_str();
                        segments.push(quote! { bound(deserialize = #deserialize_bound) });
                    }
                }
                if !serde_skip && !skip_serializing {
                    segments.push(quote! { skip_serializing_if = "Option::is_none" });
                }
                if !serde_skip {
                    segments.push(quote! { default });
                }
                if segments.is_empty() {
                    TokenStream::new()
                } else {
                    quote! { #[serde(#(#segments),*)] }
                }
            } else {
                TokenStream::new()
            };
            quote! {
                #serde_attr pub #field_name: Option<#field_type>
            }
        })
        .collect();

    let known_field_names: Vec<String> = non_skipped
        .iter()
        .filter(|f| !f.composition.is_flat())
        .map(|f| f.field_name.to_string())
        .collect();
    let known_multi_guard = if known_field_names.is_empty() {
        quote! { field.path().segments().len() > 1 && false }
    } else {
        quote! {
            field.path().segments().len() > 1
                && matches!(
                    field.path().segments().first(),
                    Some(::gpui_form::core::PathSegment::Name(#(#known_field_names)|*))
                )
        }
    };

    quote! {
        #double_option_helper_tokens
        #(#patch_helper_tokens)*

        /// Per-form patch: changed holder-typed field values between two holders (`Option` per field; `Some(None)` = changed to cleared; skipped fields absent).
        #[allow(clippy::derive_partial_eq_without_eq)]
        #[derive(#(#patch_derives),*)]
        #patch_struct_serde_attr
        pub struct #patch_ident #generics #where_clause {
            #(#patch_struct_fields),*
        }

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

        #state_struct_doc
        pub struct #state_ident #generics #where_clause {
            state: ::gpui_form::core::FormState<#holder_ident #ty_generics>,
            touched: ::gpui_form::core::TouchedFields,
            #validation_field
        }

        impl #impl_generics #state_ident #ty_generics #where_clause {
            #new_method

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

            #validation_methods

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

            /// Reset one field (by its root path segment) to its baseline
            /// value and clear its touched state (root index and any
            /// nested/item paths under it). Unknown paths are a no-op.
            pub fn reset_field(&mut self, field: &#path_ident) {
                match field.path().segments() {
                    #(#reset_field_arms)*
                    _ => {}
                }
            }

            #(#list_facade_methods)*
        }
    }
}
