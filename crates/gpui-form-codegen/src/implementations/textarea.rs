use crate::components::*;
use proc_macro2::TokenStream;
use quote::quote;

impl super::ComponentLayout for TextareaComponent {
    fn field_tokens(
        &self,
        field_structure_tokens: &mut TokenStream,
        field_base_declarations_tokens: &mut TokenStream,
    ) {
        let FieldInformation::<TextareaOptions> {
            options,
            name,
            r#type: _,
        } = &self.0;

        let field_name_ident = crate::component_field_name!(name);

        let field_structure_definition = quote! {
            pub #field_name_ident: ::gpui::Entity<::gpui_kit::component::input::TextareaState>,
        };

        // why: auto_grow is TextareaState's only public row bound, and its max is only a clamp.
        let auto_grow_chain = match (options.min_rows, options.max_rows) {
            (Some(min_rows), Some(max_rows)) => {
                quote! { .auto_grow(#min_rows, #max_rows) }
            },
            (Some(min_rows), None) => quote! { .auto_grow(#min_rows, usize::MAX) },
            (None, Some(max_rows)) => quote! { .auto_grow(1, #max_rows) },
            (None, None) => quote! {},
        };

        let field_base_declaration = quote! {
            pub fn #field_name_ident(
                window: &mut ::gpui::Window,
                cx: &mut ::gpui::Context<'_, ::gpui_kit::component::input::TextareaState>
            ) -> ::gpui_kit::component::input::TextareaState {
                ::gpui_kit::component::input::TextareaState::new(window, cx)#auto_grow_chain
            }
        };

        field_structure_tokens.extend(field_structure_definition);
        field_base_declarations_tokens.extend(field_base_declaration);
    }
}
