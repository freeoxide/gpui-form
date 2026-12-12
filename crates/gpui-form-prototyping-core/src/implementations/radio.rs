use gpui_form_schema::{
    components::{ComponentsBehaviour, RadioBehaviour},
    registry::{FieldVariant, GpuiFormShape},
};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::imports::ImportItem;

use super::{
    FieldCodeGenerator, GeneratedSubscription, ResolvedField, dependent_reset_statements,
    render_standard_field,
};

pub struct RadioCodeGenerator;

const IMPORTS: &[ImportItem] = &[
    ImportItem::aliased(
        "::strum::IntoEnumIterator",
        crate::imports::Alias::Anonymous,
    ),
    ImportItem::path("::gpui_kit::component::radio::Radio"),
    ImportItem::path("::gpui_kit::component::radio::RadioGroup"),
    ImportItem::path("::gpui_kit::component::select::SelectItem"),
];

impl FieldCodeGenerator for RadioCodeGenerator {
    fn generate_imports(&self, _field: &FieldVariant) -> Vec<ImportItem> {
        IMPORTS.to_vec()
    }

    fn generate_cx_new_call(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_field_initializers(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_render_child(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> TokenStream {
        let field_name_ident = field.field_ident();
        let field_type_path = field.value_type();
        let group_id = field.kebab_id();
        let horizontal = match field.behaviour() {
            ComponentsBehaviour::Radio(RadioBehaviour { horizontal }) => *horizontal,
            _ => false,
        };
        let group_ctor = if horizontal {
            quote! { RadioGroup::horizontal(#group_id) }
        } else {
            quote! { RadioGroup::vertical(#group_id) }
        };

        let selected_index = if field.value_holder_wraps_in_option() {
            quote! {
                self.current_data.#field_name_ident.as_ref().and_then(|current| {
                    #field_type_path::iter().position(|option| &option == current)
                })
            }
        } else {
            quote! {
                #field_type_path::iter().position(|option| &option == &self.current_data.#field_name_ident)
            }
        };

        let dependent_resets = dependent_reset_statements(field, component, &format_ident!("view"));
        let assign_value = if field.value_holder_wraps_in_option() {
            quote! { view.current_data.#field_name_ident = Some(value); }
        } else {
            quote! { view.current_data.#field_name_ident = value; }
        };

        render_standard_field(
            field,
            component,
            quote! {
                #group_ctor
                    .selected_index(#selected_index)
                    .on_change(cx.listener(|view, ix, _, cx| {
                        if let Some(value) = #field_type_path::iter().nth(*ix) {
                            #assign_value
                            #dependent_resets
                            cx.notify();
                        }
                    }))
                    .children(#field_type_path::iter().enumerate().map(|(ix, option)| {
                        Radio::new(format!("{}-{}", #group_id, ix))
                            .label(<#field_type_path as SelectItem>::title(&option))
                    }))
            },
        )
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
    ) -> Option<GeneratedSubscription> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::RadioCodeGenerator;
    use crate::implementations::FieldCodeGenerator as _;
    use gpui_form_schema::{
        components::{ComponentsBehaviour, RadioBehaviour},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn radio_generator_emits_vertical_group_with_titled_options() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "choice",
            "crate::Choice",
            false,
            ComponentsBehaviour::Radio(RadioBehaviour { horizontal: false }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = RadioCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            rendered.contains("RadioGroup::vertical(\"demo-choice\")")
                || rendered.contains("RadioGroup::vertical(\"choice-radio\")"),
            "radio fields should render a vertical group by default: {rendered}"
        );
        assert!(
            rendered.contains(".selected_index(")
                && rendered.contains("crate::Choice::iter().position("),
            "the selected index should come from Enum::iter().position: {rendered}"
        );
        assert!(
            rendered.contains("crate::Choice::iter().nth(*ix)"),
            "on_change should map the index back through Enum::iter().nth: {rendered}"
        );
        assert!(
            rendered.contains("<crate::ChoiceasSelectItem>::title(&option)"),
            "option labels should come from SelectItem::title: {rendered}"
        );
        assert!(
            generator.generate_cx_new_call(&field, &SHAPE).is_none(),
            "radio is value-only: no entity creation"
        );
        assert!(
            generator.generate_subscription(&field, &SHAPE).is_none(),
            "radio is value-only: no subscription"
        );
    }

    #[test]
    fn radio_generator_emits_horizontal_group_and_optional_assignment() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "choice",
            "crate::Choice",
            true,
            ComponentsBehaviour::Radio(RadioBehaviour { horizontal: true }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = RadioCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            rendered.contains("RadioGroup::horizontal("),
            "horizontal behaviour should render a horizontal group: {rendered}"
        );
        assert!(
            rendered.contains("view.current_data.choice=Some(value);"),
            "optional radio fields should assign Some(value): {rendered}"
        );
        assert!(
            rendered.contains("as_ref().and_then("),
            "optional radio fields should derive the index from the Option value: {rendered}"
        );
    }
}
