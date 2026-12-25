---
title: "Layout hints"
lede: "Attach section, label, width, and wizard step hints to fields, then read them back from the exported schema. The hints do not render anything."
group: "Fields"
order: 5
---

Layout hints describe how a field should be shown. They are metadata only. Your app and the prototyping generator decide whether and how to render each hint.

## Declaring hints

> [!NOTE] On master, not in 0.11
> `step`, `disabled`, `collapsible`, and `columns` ship in the next release. Track master to use them today. `section`, `label`, `description`, `placeholder`, and `width` are in 0.11.

Put hints in the field's `gpui_form` attribute, next to the `component(...)` option.

```rust title="The form struct"
#[derive(gpui_form::GpuiForm)]
pub struct AccountSettings {
    #[gpui_form(section = "Account", label = "Username", component(input))]
    pub username: String,

    #[gpui_form(
        label = "Enable experiments",
        description = "Toggles unreleased features",
        component(switch)
    )]
    pub enable_experimental: bool,

    #[gpui_form(placeholder = "you@example.com", width = half, component(input))]
    pub email: String,

    #[gpui_form(step = "Profile", collapsible, component(input))]
    pub display_name: String,

    #[gpui_form(step = "Profile", disabled, columns = 2, component(switch))]
    pub beta_opt_in: bool,
}
```

## Hint reference

> [!NOTE] On master, not in 0.11
> `step`, `disabled`, `collapsible`, and `columns` ship in the next release. Track master to use them today.

All hints are optional.

- `section = "..."` groups consecutive fields under a named section.
- `label = "..."` sets the human-readable label. Without it, consumers use the field name.
- `description = "..."` sets help text shown next to the field.
- `placeholder = "..."` sets placeholder text for inputs that support one.
- `width = full`, `half`, or `third` sets a relative width. The bare identifier and the quoted form (`width = "half"`) both work. This is a hint, not a layout engine. Consumers can ignore it or map it onto their own grid.
- `step = "..."` names the wizard step for the field. Fields without a step belong to no named step.
- `disabled` marks the field as disabled. Consumers decide what that means.
- `collapsible` allows the section or step group to collapse. Consumers usually read it from the first field in the group.
- `columns = N` is a grid column count hint. `N` must be at least 1. `columns = 0` is a compile error.

Hints do not reorder fields. Section grouping keeps declaration order: consecutive fields with the same `section` form one group, and no field moves across the form.

Fields marked `#[gpui_form(skip)]` emit no form metadata, so their hints never reach the schema. The generated form code does not change when you add hints.

## Reading steps from the schema

> [!NOTE] On master, not in 0.11
> `step`, `disabled`, `collapsible`, `columns`, `steps()`, and `fields_for_step()` ship in the next release. Track master to use them today.

You can query wizard steps on the exported schema. `steps()` returns the unique step names in first-appearance order. `fields_for_step()` returns the fields of one step in declaration order.

```rust title="Read the steps"
let schema = AccountSettingsFormSchema::schema();
assert_eq!(schema.steps(), vec!["Profile"]); // first-appearance order
let profile_fields: Vec<&str> = schema
    .fields_for_step("Profile")
    .iter()
    .map(|f| f.name.as_str())
    .collect();
assert_eq!(profile_fields, vec!["display_name", "beta_opt_in"]);
```

The inventory form exposes the same queries as `GpuiFormShape::step_names()` and `GpuiFormShape::fields_for_step(step)`.

At runtime, `gpui_form::schema::FieldVariant` holds a `gpui_form::schema::FieldLayout`, which has `with_step`, `with_disabled`, `with_collapsible`, and `with_columns` builders. Match on `gpui_form::LayoutWidth` for the width.

`with_columns` takes an `Option<u8>`. `FieldLayout::with_columns(Some(0))` is possible only when you build a schema value by hand, because the derive rejects `columns = 0`.

## How prototyping uses hints

> [!NOTE] On master, not in 0.11
> The `disabled` and `collapsible` handling ships in the next release. Track master to use them today.

The prototyping generator groups fields by `section` and prefers `label` over the field name. It emits `description` where it already produces help text. Its nested-group generator dims fields marked `disabled` and wraps groups marked `collapsible` in a `Collapsible` element. See [Prototyping](/docs/prototyping/).
