use crate::components::*;
use proc_macro2::TokenStream;
use quote::quote;

impl super::ComponentLayout for InputComponent {
    fn field_tokens(
        &self,
        field_structure_tokens: &mut TokenStream,
        field_base_declarations_tokens: &mut TokenStream,
    ) {
        let FieldInformation::<InputOptions> {
            options: _,
            name,
            r#type: _,
        } = &self.0;

        let field_name_ident = crate::component_field_name!(name);

        let field_structure_definition = quote! {
            pub #field_name_ident: ::gpui::Entity<::gpui_kit::component::input::InputState>,
        };

        // No per-keystroke .validate(...) gate: InputState::validate runs
        // on every keystroke in gpui-base 0.13, so a full parse check
        // (value.parse::<T>().is_ok()) would reject partial prefixes
        // (e.g. "192." for Ipv4Addr) and revert typing. General text
        // inputs stay ungated; numeric inputs use NumberInputComponent
        // with prefix-safe validate_unsigned/signed_numeric.
        let field_base_declaration = quote! {
            pub fn #field_name_ident(
                window: &mut ::gpui::Window,
                cx: &mut ::gpui::Context<'_, ::gpui_kit::component::input::InputState>
            ) -> ::gpui_kit::component::input::InputState {
                ::gpui_kit::component::input::InputState::new(window, cx)
            }
        };

        field_structure_tokens.extend(field_structure_definition);
        field_base_declarations_tokens.extend(field_base_declaration);
    }
}
