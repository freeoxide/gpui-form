use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident, Type};

use crate::derives::gpui_form::structs::{FieldComposition, FieldOptionality};
use crate::derives::gpui_form::value_holder::effective_list_item_type;

struct ListMethodNames {
    field: Ident,
    add: Ident,
    remove: Ident,
    insert: Ident,
    move_to: Ident,
    swap: Ident,
    items: Ident,
    items_mut: Ident,
}

impl ListMethodNames {
    fn new(field_name: &Ident) -> Self {
        Self {
            field: field_name.clone(),
            add: format_ident!("add_{}", field_name),
            remove: format_ident!("remove_{}", field_name),
            insert: format_ident!("insert_{}", field_name),
            move_to: format_ident!("move_{}", field_name),
            swap: format_ident!("swap_{}", field_name),
            items: format_ident!("{}_items", field_name),
            items_mut: format_ident!("{}_items_mut", field_name),
        }
    }
}

pub(super) fn list_mutation_impl(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    wrapped_ident: &Ident,
) -> TokenStream {
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let list_mutation_methods: Vec<TokenStream> = fields
        .iter()
        .filter(|f| !f.skip)
        .filter_map(list_mutation_methods)
        .collect();
    if list_mutation_methods.is_empty() {
        return quote! {};
    }
    quote! {
        impl #impl_generics #wrapped_ident #ty_generics #where_clause {
            #(#list_mutation_methods)*
        }
    }
}

fn list_mutation_methods(field: &FieldOptionality) -> Option<TokenStream> {
    let FieldComposition::List {
        holder_item: item, ..
    } = &field.composition
    else {
        return None;
    };
    let names = ListMethodNames::new(&field.field_name);
    let item = effective_list_item_type(field, item);
    if field.was_optional {
        Some(optional_list_methods(&names, &item))
    } else {
        Some(required_list_methods(&names, &item))
    }
}

fn optional_list_methods(names: &ListMethodNames, item: &Type) -> TokenStream {
    let ListMethodNames {
        field: field_name,
        add: add_name,
        remove: remove_name,
        insert: insert_name,
        move_to: move_name,
        swap: swap_name,
        items: items_name,
        items_mut: items_mut_name,
    } = names;
    quote! {
        /// Append one item, creating the list if the field was `None`.
        pub fn #add_name(&mut self, value: #item) {
            self.#field_name.get_or_insert_with(::std::vec::Vec::new).push(value);
        }

        /// Remove the item at `index` (same semantics as `Vec::remove`; a no-op when the field is `None`).
        pub fn #remove_name(&mut self, index: usize) {
            if let ::core::option::Option::Some(items) = self.#field_name.as_mut() {
                items.remove(index);
            }
        }

        /// Borrow the current items; empty when the field is `None`.
        pub fn #items_name(&self) -> &[#item] {
            self.#field_name.as_deref().unwrap_or(&[])
        }

        /// Insert one item at `index`, creating the list if the field was `None`.
        pub fn #insert_name(&mut self, index: usize, value: #item) {
            self.#field_name.get_or_insert_with(::std::vec::Vec::new).insert(index, value);
        }

        /// Move the item at `from` to `to` (no-op when `from == to` or the field is `None`).
        pub fn #move_name(&mut self, from: usize, to: usize) {
            if let ::core::option::Option::Some(items) = self.#field_name.as_mut() {
                assert!(from < items.len(), "move index `from` ({from}) out of bounds for length {}", items.len());
                assert!(to < items.len(), "move index `to` ({to}) out of bounds for length {}", items.len());
                if from == to {
                    return;
                }
                let item = items.remove(from);
                items.insert(to, item);
            }
        }

        /// Swap the items at `a` and `b` (no-op when the field is `None`).
        pub fn #swap_name(&mut self, a: usize, b: usize) {
            if let ::core::option::Option::Some(items) = self.#field_name.as_mut() {
                items.swap(a, b);
            }
        }

        /// Mutably borrow the current items, creating the list if the field was `None`.
        pub fn #items_mut_name(&mut self) -> &mut [#item] {
            self.#field_name.get_or_insert_with(::std::vec::Vec::new).as_mut_slice()
        }
    }
}

fn required_list_methods(names: &ListMethodNames, item: &Type) -> TokenStream {
    let ListMethodNames {
        field: field_name,
        add: add_name,
        remove: remove_name,
        insert: insert_name,
        move_to: move_name,
        swap: swap_name,
        items: items_name,
        items_mut: items_mut_name,
    } = names;
    quote! {
        /// Append one item.
        pub fn #add_name(&mut self, value: #item) {
            self.#field_name.push(value);
        }

        /// Remove the item at `index` (same semantics as
        /// `Vec::remove`).
        pub fn #remove_name(&mut self, index: usize) {
            self.#field_name.remove(index);
        }

        /// Borrow the current items.
        pub fn #items_name(&self) -> &[#item] {
            &self.#field_name
        }

        /// Insert one item at `index`.
        pub fn #insert_name(&mut self, index: usize, value: #item) {
            self.#field_name.insert(index, value);
        }

        /// Move the item at `from` to `to` (no-op when `from == to`).
        pub fn #move_name(&mut self, from: usize, to: usize) {
            assert!(from < self.#field_name.len(), "move index `from` ({from}) out of bounds for length {}", self.#field_name.len());
            assert!(to < self.#field_name.len(), "move index `to` ({to}) out of bounds for length {}", self.#field_name.len());
            if from == to {
                return;
            }
            let item = self.#field_name.remove(from);
            self.#field_name.insert(to, item);
        }

        /// Swap the items at `a` and `b`.
        pub fn #swap_name(&mut self, a: usize, b: usize) {
            self.#field_name.swap(a, b);
        }

        /// Mutably borrow the current items.
        pub fn #items_mut_name(&mut self) -> &mut [#item] {
            &mut self.#field_name
        }
    }
}
