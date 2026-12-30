use heck::ToUpperCamelCase as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Type};

use crate::derives::gpui_form::errors::FormErrorNames;
use crate::derives::gpui_form::errors::list_slot::list_slot;
use crate::derives::gpui_form::errors::nested_list_slot::nested_list_slot;
use crate::derives::gpui_form::errors::validators::{field_key_checks, mirrored_validators};
use crate::derives::gpui_form::structs::{FieldComposition, FieldOptionality};
use crate::derives::gpui_form::value_holder::{
    effective_list_item_type, form_base_type, should_wrap,
};

enum FieldErrorSlot {
    Wrapper,
    Nested {
        inner: Type,
    },
    BareNewtype {
        inner: Type,
        optional_getter: bool,
    },
    List {
        element_error: Ident,
        has_element_validators: bool,
    },
    NestedList {
        holder_item: Type,
        wrapper: Ident,
        has_element_validators: bool,
    },
}

#[derive(Clone, Copy)]
pub(super) enum SlotRouting {
    Exact,
    Prefix,
    PrefixFlat,
    List { indexed: bool },
    NestedList { has_element_validators: bool },
}

impl SlotRouting {
    pub(super) fn root_ctor(self, name: &Ident) -> Ident {
        match self {
            Self::Exact | Self::PrefixFlat => name.clone(),
            Self::Prefix | Self::List { .. } | Self::NestedList { .. } => {
                format_ident!("{}_root", name)
            },
        }
    }
}

pub(super) enum SlotLookup {
    /// Expression over `errors`, the whole koruma error, giving
    /// `Option<&slot_inner>` for a failing field.
    Borrowed(TokenStream),
    /// Expression over `source`, the shared koruma error, giving the
    /// `Option<slot_inner>` the map stores.
    Stored(TokenStream),
}

pub(super) struct FieldSlot {
    pub(super) name: Ident,
    pub(super) variant: Ident,
    pub(super) slot_inner: TokenStream,
    pub(super) lookup: SlotLookup,
    pub(super) issue_keys_body: TokenStream,
    pub(super) routing: SlotRouting,
    pub(super) accessors: Vec<TokenStream>,
    pub(super) failing_push: Option<TokenStream>,
    pub(super) slot_struct: Option<TokenStream>,
}

impl FieldSlot {
    pub(super) fn new(
        name: &Ident,
        slot_inner: TokenStream,
        lookup: SlotLookup,
        issue_keys_body: TokenStream,
        routing: SlotRouting,
    ) -> Self {
        Self {
            name: name.clone(),
            variant: variant_ident(name),
            slot_inner,
            lookup,
            issue_keys_body,
            routing,
            accessors: Vec::new(),
            failing_push: None,
            slot_struct: None,
        }
    }
}

pub(super) fn variant_ident(name: &Ident) -> Ident {
    format_ident!("{}", name.to_string().to_upper_camel_case())
}

pub(super) fn field_slot(names: &FormErrorNames, field: &FieldOptionality) -> FieldSlot {
    match classify(names, field) {
        FieldErrorSlot::Wrapper => wrapper_slot(names, field),
        FieldErrorSlot::Nested { inner } => nested_slot(field, &inner),
        FieldErrorSlot::BareNewtype {
            inner,
            optional_getter,
        } => bare_newtype_slot(field, &inner, optional_getter),
        FieldErrorSlot::NestedList {
            holder_item,
            wrapper,
            has_element_validators,
        } => nested_list_slot(names, field, &holder_item, &wrapper, has_element_validators),
        FieldErrorSlot::List {
            element_error,
            has_element_validators,
        } => list_slot(names, field, &element_error, has_element_validators),
    }
}

fn classify(names: &FormErrorNames, field: &FieldOptionality) -> FieldErrorSlot {
    let holder_ident = &names.holder;
    let name = &field.field_name;
    match &field.composition {
        FieldComposition::List {
            holder_item,
            is_nested: true,
            ..
        } if field.validation.is_nested => FieldErrorSlot::NestedList {
            holder_item: effective_list_item_type(field, holder_item),
            wrapper: format_ident!(
                "{}{}KorumaValidationError",
                holder_ident,
                name.to_string().to_upper_camel_case()
            ),
            has_element_validators: !field.validation.element_validators.is_empty(),
        },
        FieldComposition::List { .. } => FieldErrorSlot::List {
            element_error: format_ident!(
                "{}{}ElementKorumaValidationError",
                holder_ident,
                name.to_string().to_upper_camel_case()
            ),
            has_element_validators: !field.validation.element_validators.is_empty(),
        },
        FieldComposition::Flat | FieldComposition::Nested { .. } if field.validation.is_nested => {
            FieldErrorSlot::Nested {
                inner: form_base_type(field),
            }
        },
        FieldComposition::Flat if field.validation.is_newtype && !newtype_has_validators(field) => {
            FieldErrorSlot::BareNewtype {
                inner: form_base_type(field),
                optional_getter: should_wrap(field),
            }
        },
        _ => FieldErrorSlot::Wrapper,
    }
}

fn newtype_has_validators(field: &FieldOptionality) -> bool {
    field.needs_required_validation()
        || !field.validation.field_validators.is_empty()
        || !field.validation.element_validators.is_empty()
        || field.required_if.is_some()
        || field.phone_country.is_some()
}

fn wrapper_slot(names: &FormErrorNames, field: &FieldOptionality) -> FieldSlot {
    let holder_ident = &names.holder;
    let name = &field.field_name;
    let wrapper_ident = format_ident!(
        "{}{}KorumaValidationError",
        holder_ident,
        name.to_string().to_upper_camel_case()
    );
    FieldSlot::new(
        name,
        quote! { #wrapper_ident },
        failing_wrapper(name),
        wrapper_issue_keys(field),
        SlotRouting::Exact,
    )
}

pub(super) fn failing_wrapper(name: &Ident) -> SlotLookup {
    SlotLookup::Borrowed(quote! {
        ::core::option::Option::Some(errors.#name()).filter(|field| !field.is_empty())
    })
}

fn wrapper_issue_keys(field: &FieldOptionality) -> TokenStream {
    let validators = mirrored_validators(field);
    let newtype_inner_check = newtype_inner_check(field);
    if validators.is_empty() && newtype_inner_check.is_empty() {
        return quote! { Vec::new() };
    }
    let checks = field_key_checks(&quote! { field }, &validators);
    quote! {
        let mut keys = Vec::new();
        #checks
        #newtype_inner_check
        keys
    }
}

fn newtype_inner_check(field: &FieldOptionality) -> TokenStream {
    if !field.validation.is_newtype {
        return quote! {};
    }
    if should_wrap(field) {
        quote! {
            if field
                .inner()
                .is_some_and(|inner| !::koruma::ValidationError::is_empty(inner))
            {
                keys.push("validation.invalid");
            }
        }
    } else {
        quote! {
            if !::koruma::ValidationError::is_empty(field.inner()) {
                keys.push("validation.invalid");
            }
        }
    }
}

fn failing_inner(name: &Ident) -> TokenStream {
    quote! {
        errors
            .#name()
            .filter(|inner| !::koruma::ValidationError::is_empty(*inner))
    }
}

fn nested_slot(field: &FieldOptionality, inner: &Type) -> FieldSlot {
    let name = &field.field_name;
    let routing = if field.composition.is_flat() {
        SlotRouting::PrefixFlat
    } else {
        SlotRouting::Prefix
    };
    let mut slot = FieldSlot::new(
        name,
        quote! { <#inner as ::koruma::ValidateExt>::Error },
        SlotLookup::Borrowed(failing_inner(name)),
        quote! { vec!["validation.invalid"] },
        routing,
    );
    slot.accessors
        .extend(nested_form_accessor(inner, field, name));
    slot
}

fn bare_newtype_slot(field: &FieldOptionality, inner: &Type, optional_getter: bool) -> FieldSlot {
    let name = &field.field_name;
    let lookup = if optional_getter {
        failing_inner(name)
    } else {
        quote! {
            ::core::option::Option::Some(errors.#name())
                .filter(|inner| !::koruma::ValidationError::is_empty(*inner))
        }
    };
    FieldSlot::new(
        name,
        quote! { <#inner as ::koruma::ValidateExt>::Error },
        SlotLookup::Borrowed(lookup),
        quote! { vec!["validation.invalid"] },
        SlotRouting::Exact,
    )
}

pub(super) fn nested_item_errors_type(holder_item: &Type) -> Type {
    let Type::Path(type_path) = holder_item else {
        return holder_item.clone();
    };
    let mut segments = type_path.path.segments.clone();
    let Some(last) = segments.last_mut() else {
        return holder_item.clone();
    };
    let holder_name = last.ident.to_string();
    let item_name = holder_name
        .strip_suffix("FormValueHolder")
        .unwrap_or(&holder_name);
    last.ident = format_ident!("{}FormFieldErrors", item_name);
    last.arguments = syn::PathArguments::None;
    syn::Type::Path(syn::TypePath {
        attrs: Vec::new(),
        qself: type_path.qself.clone(),
        path: syn::Path {
            leading_colon: type_path.path.leading_colon,
            segments,
        },
    })
}

fn nested_form_accessor(
    inner: &Type,
    field: &FieldOptionality,
    name: &Ident,
) -> Option<TokenStream> {
    if !matches!(field.composition, FieldComposition::Nested { .. }) {
        return None;
    }
    let Type::Path(_) = inner else {
        return None;
    };
    let nested_errors_type = nested_item_errors_type(inner);
    let accessor_ident = format_ident!("{name}_errors");
    let failing = failing_inner(name);

    Some(quote! {
        /// Re-key this field's nested validation error into the nested form's
        /// own path-keyed map: `errors.#accessor_ident()?.error_for(&..FormPath::city())`.
        pub fn #accessor_ident(&self) -> ::core::option::Option<#nested_errors_type> {
            self.__koruma
                .as_ref()?
                .select(|errors| #failing)
                .map(#nested_errors_type::__from_shared)
        }
    })
}
