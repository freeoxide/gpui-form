//! Documentation generation over the schema export: [`schema_markdown`]
//! renders the [`FormSchema`] document `<Name>FormSchema::schema()` returns
//! into a Markdown reference table.

use gpui_form_schema::components::CustomRenderHint;
use gpui_form_schema::registry::{FormSchema, FormSchemaComponent};

/// Render an exported form schema as a Markdown reference document:
/// deterministic — field rows follow declaration order, absent hints are
/// omitted rather than rendered as empty placeholders.
pub fn schema_markdown(schema: &FormSchema) -> String {
    let mut out = String::new();

    out.push_str(&format!("# `{}` form\n\n", schema.form));

    out.push_str(&format!(
        "- Source: `{}`\n",
        if schema.source_path.is_empty() {
            "-"
        } else {
            &schema.source_path
        }
    ));
    out.push_str(&format!(
        "- Koruma validation: {}\n",
        if schema.koruma_enabled {
            "enabled"
        } else {
            "disabled"
        }
    ));
    out.push_str(&format!(
        "- Skipped fields: {}\n",
        if schema.has_skipped_fields {
            "yes"
        } else {
            "no"
        }
    ));
    out.push('\n');

    if schema.fields.is_empty() {
        out.push_str("This form has no fields.\n");
        return out;
    }

    out.push_str(
        "| Field | Component | Type | Optional | Validations | Depends on | Required if |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|\n");
    for field in &schema.fields {
        out.push_str(&format!(
            "| `{}` | {} | `{}` | {} | {} | {} | {} |\n",
            field.name,
            component_label(&field.component),
            field.value_type,
            yes_no(field.optional),
            if field.validations.is_empty() {
                "-".to_string()
            } else {
                field.validations.join(", ")
            },
            field.depends_on.as_deref().unwrap_or("-"),
            field.required_if.as_deref().unwrap_or("-"),
        ));
    }
    out.push('\n');

    for field in &schema.fields {
        let mut notes: Vec<String> = Vec::new();
        if let Some(section) = field.layout.section.as_deref() {
            notes.push(format!("section: `{section}`"));
        }
        if let Some(label) = field.layout.label.as_deref() {
            notes.push(format!("label: `{label}`"));
        }
        if let Some(description) = field.layout.description.as_deref() {
            notes.push(format!("description: `{description}`"));
        }
        if let Some(placeholder) = field.layout.placeholder.as_deref() {
            notes.push(format!("placeholder: `{placeholder}`"));
        }
        if field.layout.width != gpui_form_schema::layout::LayoutWidth::Full {
            notes.push(format!("width: `{}`", field.layout.width));
        }
        if let Some(step) = field.layout.step.as_deref() {
            notes.push(format!("step: `{step}`"));
        }
        if field.layout.disabled {
            notes.push("disabled".to_string());
        }
        if field.layout.collapsible {
            notes.push("collapsible".to_string());
        }
        if let Some(columns) = field.layout.columns {
            notes.push(format!("columns: {columns}"));
        }
        if let Some(validator) = field.async_validator.as_deref() {
            notes.push(format!("async validator: `{validator}`"));
        }
        if let Some(default) = field.default_expr.as_deref() {
            notes.push(format!("default: `{default}`"));
        }
        if let Some(custom) = field.custom_component.as_deref() {
            notes.push(format!("custom component: `{custom}`"));
        }
        if !notes.is_empty() {
            out.push_str(&format!("- `{}` — {}\n", field.name, notes.join("; ")));
        }
    }

    out
}

fn labelled(name: &str, parts: &[String]) -> String {
    if parts.is_empty() {
        name.to_string()
    } else {
        format!("{name} ({})", parts.join(", "))
    }
}

fn render_hint_name(hint: &CustomRenderHint) -> &'static str {
    match hint {
        CustomRenderHint::Default => "default",
        CustomRenderHint::ComponentNew => "component_new",
        CustomRenderHint::Placeholder => "placeholder",
        CustomRenderHint::Wrapper => "wrapper",
    }
}

fn component_label(component: &FormSchemaComponent) -> String {
    match component {
        FormSchemaComponent::Nested { form_struct } => format!("nested (`{form_struct}`)"),
        FormSchemaComponent::List {
            item,
            item_struct,
            add_label,
        } => {
            let mut label = format!("list of `{item}`");
            if let Some(item_struct) = item_struct.as_deref() {
                label.push_str(&format!(" (`{item_struct}`)"));
            }
            if let Some(add_label) = add_label.as_deref() {
                label.push_str(&format!(", add label: `{add_label}`"));
            }
            label
        },
        FormSchemaComponent::DatePicker { min, max } => {
            let mut parts = Vec::new();
            if let Some(min) = min.as_deref() {
                parts.push(format!("min: `{min}`"));
            }
            if let Some(max) = max.as_deref() {
                parts.push(format!("max: `{max}`"));
            }
            labelled("date_picker", &parts)
        },
        FormSchemaComponent::PhoneInput {
            country_field,
            region,
        } => {
            let mut parts = Vec::new();
            if let Some(country_field) = country_field.as_deref() {
                parts.push(format!("country_field: `{country_field}`"));
            }
            if let Some(region) = region.as_deref() {
                parts.push(format!("region: `{region}`"));
            }
            labelled("phone_input", &parts)
        },
        FormSchemaComponent::Textarea { min_rows, max_rows } => {
            let mut parts = Vec::new();
            if let Some(min_rows) = min_rows {
                parts.push(format!("min_rows: {min_rows}"));
            }
            if let Some(max_rows) = max_rows {
                parts.push(format!("max_rows: {max_rows}"));
            }
            labelled("textarea", &parts)
        },
        FormSchemaComponent::Radio { horizontal } => {
            format!(
                "radio ({})",
                if *horizontal {
                    "horizontal"
                } else {
                    "vertical"
                }
            )
        },
        FormSchemaComponent::Slider { min, max, step } => {
            let mut parts = Vec::new();
            if let Some(min) = min.as_deref() {
                parts.push(format!("min: `{min}`"));
            }
            if let Some(max) = max.as_deref() {
                parts.push(format!("max: `{max}`"));
            }
            if let Some(step) = step.as_deref() {
                parts.push(format!("step: `{step}`"));
            }
            labelled("slider", &parts)
        },
        FormSchemaComponent::Custom {
            display_name,
            clearable,
            suggested_imports,
            render_hint,
            wrapper,
        } => {
            let mut parts = Vec::new();
            if let Some(display_name) = display_name.as_deref() {
                parts.push(format!("display_name: `{display_name}`"));
            }
            if *clearable {
                parts.push("clearable".to_string());
            }
            if !render_hint.is_default() {
                parts.push(format!("render_hint: `{}`", render_hint_name(render_hint)));
            }
            if let Some(wrapper) = wrapper.as_deref() {
                parts.push(format!("wrapper: `{wrapper}`"));
            }
            if !suggested_imports.is_empty() {
                let imports = suggested_imports
                    .iter()
                    .map(|import| format!("`{import}`"))
                    .collect::<Vec<_>>()
                    .join(", ");
                parts.push(format!("suggested_imports: {imports}"));
            }
            labelled("custom", &parts)
        },
        other => other.kind().component_name().to_string(),
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_form_schema::components::{ComponentKind, CustomRenderHint, NumberInputKind};
    use gpui_form_schema::layout::LayoutWidth;
    use gpui_form_schema::registry::{FormSchemaComponent, FormSchemaField, FormSchemaLayout};

    fn fixture() -> FormSchema {
        FormSchema {
            form: "Profile".to_string(),
            source_path: "src/profile.rs".to_string(),
            koruma_enabled: true,
            has_skipped_fields: false,
            fields: vec![
                FormSchemaField {
                    name: "email".to_string(),
                    component: FormSchemaComponent::Input,
                    value_type: "String".to_string(),
                    source_value_type: "String".to_string(),
                    optional: true,
                    wraps_in_option: true,
                    validations: vec!["NonEmptyValidation".to_string()],
                    default_expr: None,
                    from_expr: None,
                    into_expr: None,
                    custom_shape: None,
                    custom_component: None,
                    custom_value_binding: false,
                    layout: FormSchemaLayout {
                        section: Some("Contact".to_string()),
                        label: Some("Email address".to_string()),
                        description: None,
                        placeholder: Some("you@example.com".to_string()),
                        width: LayoutWidth::Half,
                        step: Some("Contact".to_string()),
                        disabled: true,
                        collapsible: true,
                        columns: Some(2),
                    },
                    async_validator: Some("checks::email_taken".to_string()),
                    depends_on: Some("subscribe".to_string()),
                    required_if: Some("subscribe".to_string()),
                },
                FormSchemaField {
                    name: "tags".to_string(),
                    component: FormSchemaComponent::List {
                        item: ComponentKind::Input,
                        item_struct: None,
                        add_label: Some("Add tag".to_string()),
                    },
                    value_type: "Vec<String>".to_string(),
                    source_value_type: "Vec<String>".to_string(),
                    optional: false,
                    wraps_in_option: false,
                    validations: Vec::new(),
                    default_expr: None,
                    from_expr: None,
                    into_expr: None,
                    custom_shape: None,
                    custom_component: None,
                    custom_value_binding: false,
                    layout: FormSchemaLayout::default(),
                    async_validator: None,
                    depends_on: None,
                    required_if: None,
                },
                FormSchemaField {
                    name: "age".to_string(),
                    component: FormSchemaComponent::NumberInput {
                        validation_type: Some("f64".to_string()),
                        kind: NumberInputKind::Float,
                    },
                    value_type: "u32".to_string(),
                    source_value_type: "u32".to_string(),
                    optional: false,
                    wraps_in_option: true,
                    validations: Vec::new(),
                    default_expr: None,
                    from_expr: None,
                    into_expr: None,
                    custom_shape: None,
                    custom_component: None,
                    custom_value_binding: false,
                    layout: FormSchemaLayout::default(),
                    async_validator: None,
                    depends_on: None,
                    required_if: None,
                },
            ],
        }
    }

    fn field_with_component(name: &str, component: FormSchemaComponent) -> FormSchemaField {
        FormSchemaField {
            name: name.to_string(),
            component,
            value_type: "String".to_string(),
            source_value_type: "String".to_string(),
            optional: false,
            wraps_in_option: false,
            validations: Vec::new(),
            default_expr: None,
            from_expr: None,
            into_expr: None,
            custom_shape: None,
            custom_component: None,
            custom_value_binding: false,
            layout: FormSchemaLayout::default(),
            async_validator: None,
            depends_on: None,
            required_if: None,
        }
    }

    #[test]
    fn markdown_documents_fields_layout_and_dependencies() {
        let markdown = schema_markdown(&fixture());

        assert!(markdown.contains("# `Profile` form"), "{markdown}");
        assert!(
            markdown.contains("- Source: `src/profile.rs`"),
            "{markdown}"
        );
        assert!(
            markdown.contains("- Koruma validation: enabled"),
            "{markdown}"
        );

        assert!(
            markdown.contains(
                "| `email` | input | `String` | yes | NonEmptyValidation | subscribe | subscribe |"
            ),
            "{markdown}"
        );
        assert!(
            markdown.contains("| `tags` | list of `input`, add label: `Add tag` |"),
            "{markdown}"
        );

        assert!(
            markdown.contains(
                "- `email` — section: `Contact`; label: `Email address`; placeholder: `you@example.com`; width: `half`; step: `Contact`; disabled; collapsible; columns: 2; async validator: `checks::email_taken`"
            ),
            "{markdown}"
        );
    }

    #[test]
    fn markdown_surfaces_component_behaviour_details() {
        let schema = FormSchema {
            form: "Details".to_string(),
            source_path: "src/details.rs".to_string(),
            koruma_enabled: false,
            has_skipped_fields: false,
            fields: vec![
                field_with_component(
                    "born",
                    FormSchemaComponent::DatePicker {
                        min: Some("2024-01-01".to_string()),
                        max: Some("2024-12-31".to_string()),
                    },
                ),
                field_with_component(
                    "phone",
                    FormSchemaComponent::PhoneInput {
                        country_field: Some("country".to_string()),
                        region: Some("US".to_string()),
                    },
                ),
                field_with_component(
                    "bio",
                    FormSchemaComponent::Textarea {
                        min_rows: Some(2),
                        max_rows: Some(6),
                    },
                ),
                field_with_component("choice", FormSchemaComponent::Radio { horizontal: true }),
                field_with_component(
                    "volume",
                    FormSchemaComponent::Slider {
                        min: Some("0".to_string()),
                        max: Some("100".to_string()),
                        step: Some("1".to_string()),
                    },
                ),
                field_with_component(
                    "tags",
                    FormSchemaComponent::Custom {
                        display_name: Some("Tags".to_string()),
                        clearable: true,
                        suggested_imports: vec!["crate::TagsInput".to_string()],
                        render_hint: CustomRenderHint::Wrapper,
                        wrapper: Some("crate::TagWrap".to_string()),
                    },
                ),
                field_with_component(
                    "contacts",
                    FormSchemaComponent::List {
                        item: ComponentKind::Nested,
                        item_struct: Some("Contact".to_string()),
                        add_label: None,
                    },
                ),
            ],
        };

        let markdown = schema_markdown(&schema);

        assert!(
            markdown.contains("| `born` | date_picker (min: `2024-01-01`, max: `2024-12-31`) |"),
            "{markdown}"
        );
        assert!(
            markdown.contains("| `phone` | phone_input (country_field: `country`, region: `US`) |"),
            "{markdown}"
        );
        assert!(
            markdown.contains("| `bio` | textarea (min_rows: 2, max_rows: 6) |"),
            "{markdown}"
        );
        assert!(
            markdown.contains("| `choice` | radio (horizontal) |"),
            "{markdown}"
        );
        assert!(
            markdown.contains("| `volume` | slider (min: `0`, max: `100`, step: `1`) |"),
            "{markdown}"
        );
        assert!(
            markdown.contains(
                "custom (display_name: `Tags`, clearable, render_hint: `wrapper`, wrapper: `crate::TagWrap`, suggested_imports: `crate::TagsInput`)"
            ),
            "{markdown}"
        );
        assert!(
            markdown.contains("| `contacts` | list of `nested` (`Contact`) |"),
            "{markdown}"
        );
    }

    #[test]
    fn markdown_for_an_empty_schema_states_it() {
        let empty = FormSchema {
            form: "Blank".to_string(),
            source_path: "src/blank.rs".to_string(),
            koruma_enabled: false,
            has_skipped_fields: false,
            fields: Vec::new(),
        };
        let markdown = schema_markdown(&empty);
        assert!(markdown.contains("This form has no fields."), "{markdown}");
        assert!(
            markdown.contains("- Koruma validation: disabled"),
            "{markdown}"
        );
    }
}
