---
title: Schema export
lede: "Read a generated form's fields, layout hints, and validation rules as a serializable FormSchema value, without running the GPUI runtime."
group: Tooling
order: 18
---

Every `#[derive(GpuiForm)]` form also generates a `<Name>FormSchema` type. Its `schema()` function returns a `FormSchema` value that describes the form: its components and their settings, value types, validation rules, layout hints, nested and list fields, and field dependencies. The export reads the same metadata that the derive uses to build the form.

## Read a schema

```rust title="Read the schema"
use gpui_form::FormSchema;
use gpui_form::GpuiForm;

#[derive(GpuiForm)]
pub struct UserProfile {
    #[gpui_form(component(input), section = "Identity")]
    pub username: String,

    #[gpui_form(component(input), required_if = subscribe)]
    pub email: Option<String>,

    #[gpui_form(component(switch))]
    pub subscribe: bool,

    #[gpui_form(component(nested))]
    pub address: Address,

    #[gpui_form(component(list(item = input)))]
    pub tags: Vec<String>,
}

let schema: FormSchema = UserProfileFormSchema::schema();

assert_eq!(schema.form, "UserProfile");
assert_eq!(
    schema.field_names().collect::<Vec<_>>(),
    vec!["username", "email", "subscribe", "address", "tags"]
);

let email = schema.field("email").unwrap();
assert_eq!(email.required_if.as_deref(), Some("subscribe"));

let address = schema.field("address").unwrap();
assert!(address.is_nested());

let tags = schema.field("tags").unwrap();
assert!(tags.is_list());
```

Here `address` is nested because it composes the `Address` form, and `tags` is a list of `input` items.

`FormSchema` is re-exported from the crate root as `gpui_form::FormSchema`. The field, component, and layout entry types live under `gpui_form::schema::registry`.

To export a form found through the [inventory](/docs/prototyping/), convert its shape with `FormSchema::from(shape)`, where `shape` is a `&GpuiFormShape`.

The top-level document records `form` (the struct name), `source_path` (the file that declares the struct), `koruma_enabled`, and `has_skipped_fields`.

The `inventory` feature is not needed. It only controls the registration that prototyping reads. The export is always generated. A form with no fields needs `#[gpui_form(empty)]`, and its export has an empty field list.

## Serialize it

The document round-trips through serde with no feature flag. That makes it useful for documentation, test fixtures, and tools that inspect a form's shape without running GPUI.

```rust title="To JSON and back"
let json = serde_json::to_string_pretty(&schema).unwrap();
let restored: FormSchema = serde_json::from_str(&json).unwrap();
assert_eq!(restored, schema);
```

The example uses `serde_json`, so add it to the crate that calls it.

## Field entries

Each field entry records:

- Layout hints: `section`, `label`, `description`, `placeholder`, and `width`. See [Layout hints](/docs/layout-hints/).
- The sibling fields in `depends_on` and `required_if`. See [Field dependencies](/docs/dependencies/).
- The koruma rule names for the field. See [Validation](/docs/validation/).
- The `default`, `from`, and `into` expressions.
- Hints for custom components.

> [!NOTE] On master, not in 0.11
> The `step`, `disabled`, `collapsible`, and `columns` layout hints, and the `FormSchema::steps()` and `fields_for_step()` methods, ship in the next release. Track master to use them today.

Wizard steps are read from the `step` hint. `steps()` returns the unique step names in first-appearance order. `fields_for_step(step)` returns the fields in one step, in declaration order.

## Component payloads

Component payloads use the same names as the attribute syntax:

| Component     | Recorded settings                                                        |
| ------------- | ------------------------------------------------------------------------ |
| `select`      | `searchable`, `partial`                                                  |
| `nested`      | The nested form struct                                                   |
| `list`        | The item kind, `item_struct` for nested or custom items, and `add_label` |
| `textarea`    | `min_rows`, `max_rows`                                                   |
| `radio`       | `horizontal`                                                             |
| `slider`      | `min`, `max`, and `step`, as canonical strings                           |
| `date_picker` | `min`, `max`                                                             |
| `phone_input` | `country_field`, `region`                                                |
| `custom`      | Introspection fields, see below                                          |

> [!NOTE] On master, not in 0.11
> The `textarea`, `radio`, and `slider` components, the `min` and `max` bounds on `date_picker`, and the `region` setting on `phone_input` ship in the next release. Track master to use them today.

## Custom components

A `custom` field records the introspection fields set in its `component(custom(...))` attribute. See [Custom components](/docs/custom-components/).

> [!NOTE] On master, not in 0.11
> The custom component introspection fields ship in the next release. Track master to use them today.

## Skipped and empty fields

Fields marked `#[gpui_form(skip)]` are absent from the export. `has_skipped_fields` is set to `true`, so tools can explain why a field is missing.

## Markdown output

`schema_markdown` in `gpui-form-prototyping-core` takes a `&FormSchema` and returns the document as a Markdown reference table. See [Prototyping](/docs/prototyping/).

The source for these types is in [crates/gpui-form-schema/src/registry.rs](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-schema/src/registry.rs).
