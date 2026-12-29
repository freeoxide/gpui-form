use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Type};

use crate::derives::gpui_form::structs::{FieldComposition, FieldOptionality};
use crate::derives::gpui_form::value_holder::effective_list_item_type;

struct ListMethodNames {
    field: Ident,
    field_str: String,
    add: Ident,
    remove: Ident,
    insert: Ident,
    move_to: Ident,
    swap: Ident,
}

impl ListMethodNames {
    fn new(field_name: &Ident) -> Self {
        Self {
            field: field_name.clone(),
            field_str: field_name.to_string(),
            add: format_ident!("add_{}", field_name),
            remove: format_ident!("remove_{}", field_name),
            insert: format_ident!("insert_{}", field_name),
            move_to: format_ident!("move_{}", field_name),
            swap: format_ident!("swap_{}", field_name),
        }
    }
}

pub(super) fn list_facade_methods(field: &FieldOptionality) -> Option<TokenStream> {
    let FieldComposition::List { holder_item, .. } = &field.composition else {
        return None;
    };
    let holder_item = effective_list_item_type(field, holder_item);
    let names = ListMethodNames::new(&field.field_name);
    if field.was_optional {
        Some(optional_list_methods(&names, &holder_item))
    } else {
        Some(required_list_methods(&names, &holder_item))
    }
}

fn optional_list_methods(names: &ListMethodNames, holder_item: &Type) -> TokenStream {
    let ListMethodNames {
        field: field_name,
        field_str: field_name_str,
        add: add_name,
        remove: remove_name,
        insert: insert_name,
        move_to: move_name,
        swap: swap_name,
    } = names;
    quote! {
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
    }
}

fn required_list_methods(names: &ListMethodNames, holder_item: &Type) -> TokenStream {
    let ListMethodNames {
        field_str: field_name_str,
        add: add_name,
        remove: remove_name,
        insert: insert_name,
        move_to: move_name,
        swap: swap_name,
        ..
    } = names;
    quote! {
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
    }
}
