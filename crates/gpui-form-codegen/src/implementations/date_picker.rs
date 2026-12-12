use crate::components::*;
use proc_macro2::TokenStream;
use quote::quote;

impl super::ComponentLayout for DatePickerComponent {
    fn field_tokens(
        &self,
        field_structure_tokens: &mut TokenStream,
        field_base_declarations_tokens: &mut TokenStream,
    ) {
        let FieldInformation::<DatePickerOptions> {
            options,
            name,
            r#type: _,
        } = &self.0;

        let field_name_ident = crate::component_field_name!(name);

        let field_structure_definition = quote! {
            pub #field_name_ident: ::gpui::Entity<::gpui_form::runtime::date_picker::DatePickerState>,
        };

        let min_chain = match &options.min {
            Some(DateBound::Iso {
                year, month, day, ..
            }) => {
                quote! { .min_date(::gpui_form::runtime::date_picker::civil_date(#year, #month, #day)) }
            },
            Some(DateBound::Expr { expr, .. }) => {
                let expr = &**expr;
                quote! { .min_date(#expr) }
            },
            None => quote! {},
        };
        let max_chain = match &options.max {
            Some(DateBound::Iso {
                year, month, day, ..
            }) => {
                quote! { .max_date(::gpui_form::runtime::date_picker::civil_date(#year, #month, #day)) }
            },
            Some(DateBound::Expr { expr, .. }) => {
                let expr = &**expr;
                quote! { .max_date(#expr) }
            },
            None => quote! {},
        };

        let field_base_declaration = quote! {
            pub fn #field_name_ident(
                window: &mut ::gpui::Window,
                cx: &mut ::gpui::Context<'_, ::gpui_form::runtime::date_picker::DatePickerState>,
            ) -> ::gpui_form::runtime::date_picker::DatePickerState {
                ::gpui_form::runtime::date_picker::DatePickerState::new(window, cx) #min_chain #max_chain
            }
        };

        field_structure_tokens.extend(field_structure_definition);
        field_base_declarations_tokens.extend(field_base_declaration);
    }
}
