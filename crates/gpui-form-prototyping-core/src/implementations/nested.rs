//! Prototyping generator for `component(nested)` fields: a bordered group
//! hosting the nested form's own generated scaffold (`<Nested>Form`), resolved
//! by the `<Name>Form` / snake-case-module naming convention. `FieldLayout`
//! hints render statically: `label`/`description` on the group `field()`,
//! `disabled` as a faded container, and `collapsible` as an initially-open
//! `Collapsible` group.

use gpui_form_schema::{
    components::{ComponentsBehaviour, NestedBehaviour},
    registry::{FieldVariant, GpuiFormShape},
};
use heck::ToSnakeCase as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::imports::ImportItem;

use super::{FieldCodeGenerator, ResolvedField};

pub struct NestedCodeGenerator;

const COLLAPSIBLE_IMPORT: &str = "::gpui_kit::component::collapsible::Collapsible";

impl FieldCodeGenerator for NestedCodeGenerator {
    fn generate_imports(&self, field: &FieldVariant) -> Vec<ImportItem> {
        let mut items = Vec::new();

        if let Some(NestedBehaviour { form_struct }) = nested_behaviour(field) {
            let module = form_struct.to_snake_case();
            items.push(ImportItem::owned_path(format!(
                "crate::{module}::{form_struct}Form"
            )));
        }

        if field.layout.collapsible {
            items.push(ImportItem::path(COLLAPSIBLE_IMPORT));
        }

        if !field.layout.collapsible {
            items.push(ImportItem::path("::gpui_kit::component::v_flex"));
        }

        items
    }

    fn generate_cx_new_call(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        let var_ident = nested_form_var(field);
        let form_ident = nested_form_ident(field);
        Some(quote! {
            let #var_ident = cx.new(|cx| #form_ident::new(window, cx));
        })
    }

    fn generate_field_initializers(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_scaffold_struct_field(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        let var_ident = nested_form_var(field);
        let form_ident = nested_form_ident(field);
        Some(quote! { #var_ident: Entity<#form_ident>, })
    }

    fn generate_scaffold_struct_init(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        let var_ident = nested_form_var(field);
        Some(quote! { #var_ident, })
    }

    fn generate_render_child(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> TokenStream {
        let var_ident = nested_form_var(field);
        let label_tokens = super::generate_label_tokens(field, component);
        let layout = field.layout();

        let description_chain = match layout.description {
            Some(description) => quote! { .description(#description) },
            None => quote! {},
        };
        let disabled_chain = if layout.disabled {
            quote! { .opacity(0.5f32) }
        } else {
            quote! {}
        };

        let inner = if layout.collapsible {
            quote! {
                Collapsible::new()
                    .open(true)
                    .child(field().label(#label_tokens) #description_chain)
                    .content(self.#var_ident.clone())
            }
        } else {
            quote! {
                v_flex()
                    .gap_2()
                    .child(field().label(#label_tokens) #description_chain)
                    .child(self.#var_ident.clone())
            }
        };

        // v_form().child(_) takes impl Into<Field> (gpui-component 0.13
        // Form::child), so the group container must be wrapped in a
        // label-less field(); a bare div()/Collapsible does not convert
        // into Field. The inner field() carries the label/description
        // (Field itself is an IntoElement, so it is a valid child of
        // v_flex()/Collapsible).
        quote! {
            .child(
                field()
                    .label_indent(false)
                    .child(
                        div() #disabled_chain
                            .border_1()
                            .rounded_md()
                            .p_2()
                            .child(#inner),
                    ),
            )
        }
    }

    fn generate_focusable_cycle(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_subscription(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<super::GeneratedSubscription> {
        None
    }
}

fn nested_behaviour(field: &FieldVariant) -> Option<NestedBehaviour> {
    match &field.behaviour {
        ComponentsBehaviour::Nested(behaviour) => Some(*behaviour),
        _ => None,
    }
}

fn nested_form_var(field: &ResolvedField<'_>) -> proc_macro2::Ident {
    format_ident!("{}_nested_form", field.field_name())
}

fn nested_form_ident(field: &ResolvedField<'_>) -> proc_macro2::Ident {
    let form_struct = nested_behaviour(field.raw())
        .map(|behaviour| behaviour.form_struct.to_string())
        .unwrap_or_else(|| field.raw().value_type.to_string());
    format_ident!("{form_struct}Form")
}

#[cfg(test)]
mod tests {
    use super::NestedCodeGenerator;
    use crate::implementations::{FieldCodeGenerator as _, ResolvedField};
    use gpui_form_schema::{
        components::{ComponentsBehaviour, NestedBehaviour},
        layout::FieldLayout,
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn nested_render_respects_description_disabled_and_collapsible_hints() {
        const LAYOUT: FieldLayout = FieldLayout::new()
            .with_description(Some("Where you live"))
            .with_disabled(true)
            .with_collapsible(true);
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(NestedBehaviour {
                form_struct: "Address",
            }),
        )
        .with_layout(LAYOUT)];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = NestedCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            rendered.contains(".description(\"Whereyoulive\")"),
            "the description hint should render on the group field: {rendered}"
        );
        assert!(
            rendered.contains(".opacity(0.5f32)"),
            "the disabled hint should fade the group container: {rendered}"
        );
        assert!(
            rendered.contains("Collapsible::new().open(true)"),
            "the collapsible hint should wrap the group in an open Collapsible: {rendered}"
        );
        assert!(
            rendered.contains(".content(self.address_nested_form.clone())"),
            "the nested form should be the collapsible content via self: {rendered}"
        );
        assert!(
            rendered.contains(".child(field().label_indent(false).child(div()"),
            "the group must be wrapped in a Field so v_form().child(impl Into<Field>) accepts it: {rendered}"
        );
        assert!(
            !rendered.contains(".content(address_nested_form.clone())")
                && !rendered.contains("child(address_nested_form.clone())"),
            "the nested form entity must be reached through self, never a bare local: {rendered}"
        );

        let imports = generator.generate_imports(&FIELDS[0]);
        assert!(
            imports
                .iter()
                .any(|item| item.path == "::gpui_kit::component::collapsible::Collapsible"),
            "collapsible groups should import Collapsible: {imports:?}"
        );
    }

    #[test]
    fn nested_render_without_hints_keeps_the_plain_group() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(NestedBehaviour {
                form_struct: "Address",
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = NestedCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            !rendered.contains("Collapsible") && !rendered.contains(".opacity("),
            "no layout hints should mean no collapsible/disabled rendering: {rendered}"
        );
        assert!(
            rendered.contains(".child(self.address_nested_form.clone())"),
            "the nested form should be rendered through self in the plain group: {rendered}"
        );
        assert!(
            rendered.contains(".child(field().label_indent(false).child(div()"),
            "even the plain group must be wrapped in a Field for v_form(): {rendered}"
        );
        assert!(
            generator.generate_imports(&FIELDS[0]).len() == 2
                && generator
                    .generate_imports(&FIELDS[0])
                    .iter()
                    .any(|i| i.path.contains("v_flex")),
            "only the scaffold and v_flex imports should be emitted without hints"
        );
    }
}
