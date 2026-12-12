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

        // TextareaState::auto_grow(min, max) is the only public row-bound
        // builder in gpui-kit 0.13 (rows() is doc-hidden). Mapping:
        // both bounds -> auto_grow(min, max); only min_rows ->
        // auto_grow(min, usize::MAX); only max_rows -> auto_grow(1, max).
        // In gpui-base 0.13 LayoutMode::AutoGrow stores rows/min/max and
        // update_auto_grow only clamps the wrapped line count to
        // [min, max] via set_rows -- max is purely a clamp, nothing is
        // pre-allocated per max row, and other modes report usize::MAX
        // as their max. So usize::MAX is a clean unbounded cap and the
        // textarea can grow past min_rows when the user types more lines.
        // TextareaState has no .validate(...) builder (it lives on the
        // single-line InputMode impl only), so no parse-validation chain
        // is emitted for non-String fields, unlike input.rs.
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
