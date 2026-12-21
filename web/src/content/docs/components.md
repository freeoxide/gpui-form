---
title: "Component reference"
lede: "Look up each component(...) form, the field type it expects, and its options, plus the helpers any field can use."
group: "Fields"
order: 4
---

Each field takes one `#[gpui_form(component(...))]` attribute, unless it is marked `skip`.

## Component attributes

> [!NOTE] On master, not in 0.11
> `textarea`, `radio`, `slider`, the `date_picker` `min` and `max` options, `phone_input(region = ...)`, the `custom` introspection options, and the `list` items `nested`, `custom`, `textarea`, `radio`, and `slider` ship in the next release. Track master to use them today.

| Attribute            | Field type                            | Options                                                                                                                                                                                                                                                                                                                                                              |
| -------------------- | ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `input`              | `String`                              | None. For a form-side type that differs from the field type, use `type`, `from`, and `into`.                                                                                                                                                                                                                                                                         |
| `number_input`       | Numeric type                          | `as = <numeric type>` sets the numeric family the field records and validates against. See the notes below.                                                                                                                                                                                                                                                          |
| `phone_input`        | `String` or `Option<String>`          | Needs the `phone` feature. `country = <field>` binds to a sibling country field. `region = "US"` sets a fixed ISO 3166-1 alpha-2 region. See [Phone input](/docs/phone-input/).                                                                                                                                                                                      |
| `checkbox`           | `bool` or `Option<bool>`              | None.                                                                                                                                                                                                                                                                                                                                                                |
| `switch`             | `bool`                                | None.                                                                                                                                                                                                                                                                                                                                                                |
| `select`             | Enum or `Option<enum>`                | Needs `EnumIter`, `PartialEq`, and `SelectItem`. `searchable` lets the user filter the options. `partial` skips the generated base constructor, so you write it yourself.                                                                                                                                                                                            |
| `select(searchable)` | Enum or `Option<enum>`                | Same as `select`, with the filter on.                                                                                                                                                                                                                                                                                                                                |
| `select(partial)`    | Enum or `Option<enum>`                | Same as `select`, with the generated base constructor skipped.                                                                                                                                                                                                                                                                                                       |
| `infinite_select`    | Type that implements `InfiniteSelect` | `searchable` and `max_depth = N`. See [Infinite select](/docs/infinite-select/).                                                                                                                                                                                                                                                                                     |
| `date_picker`        | Date value type                       | `min = "YYYY-MM-DD"` or `min = <expr>`, and the same for `max`. A string bound is checked at derive time. See [Dates and files](/docs/dates-and-files/).                                                                                                                                                                                                             |
| `file_picker`        | File value type                       | None. See [Dates and files](/docs/dates-and-files/).                                                                                                                                                                                                                                                                                                                 |
| `textarea`           | `String`                              | `min_rows = N` and `max_rows = N`. Both are integers of at least 1, and `min_rows` cannot exceed `max_rows`.                                                                                                                                                                                                                                                         |
| `radio`              | Enum                                  | `horizontal`. See the notes below.                                                                                                                                                                                                                                                                                                                                   |
| `slider`             | Primitive numeric type                | `min = <number>`, `max = <number>`, and `step = <number>`. See the notes below.                                                                                                                                                                                                                                                                                      |
| `custom`             | Your state or value type              | `shape = <path>` or `state = <path>` is required. Also `component = <path>`, `wraps_in_option = <bool>`, and `value_binding`. Introspection options: `display_name = "..."`, `clearable`, `import = "..."`, `render_hint` set to `default`, `component_new`, `placeholder`, or `wrapper`, and `wrapper = <path>`. See [Custom components](/docs/custom-components/). |
| `nested`             | `#[derive(GpuiForm)]` struct          | None. See [Nested forms and lists](/docs/nested-and-lists/).                                                                                                                                                                                                                                                                                                         |
| `list(item = ...)`   | `Vec<T>` or `Option<Vec<T>>`          | `item` is a scalar kind (`input`, `number_input`, `select`, `checkbox`, `switch`, `phone_input`, `infinite_select`, `date_picker`, `file_picker`, `textarea`, `radio`, or `slider`), `nested`, or `custom(shape = <path>)`. `add_label = "..."` sets the add control label.                                                                                          |

## Common field-level helpers

> [!NOTE] On master, not in 0.11
> `step`, `disabled`, `collapsible`, `columns`, and `serde(...)` ship in the next release. Track master to use them today.

These attributes work on most fields.

- `default = <expr>` seeds the generated value holder and the initial choices of select-like components.
- `skip` leaves the field out of the generated widgets. The field is still prefilled from the original model.
- `type = <form_type>`, `from = <expr>`, and `into = <expr>` let the form edit a type that differs from the field type. In prototyping output, `component(input)` parses non-`String` form types with `FromStr`, so value objects work while the model keeps its storage type.
- Field-level `#[koruma(...)]` attributes are copied onto the generated value holder. This includes fields that use `type`, `from`, and `into`. See [Validation](/docs/validation/).
- `section = "..."`, `label = "..."`, `description = "..."`, `placeholder = "..."`, and `width = full`, `half`, or `third` are layout hints. `step = "..."`, `disabled`, `collapsible`, and `columns = N` are wizard and grid hints. See [Layout hints](/docs/layout-hints/).
- `serde(...)` passes whitelisted serde attributes to the generated value holder. It needs the `serde` feature. See [Save and restore](/docs/persistence/).
- `depends_on = <field>` records a sibling dependency as metadata.
- `required_if = <field>` makes the field conditionally required. See [Field dependencies](/docs/dependencies/).

Struct-level helpers go on the struct, not on a field:

- `#[gpui_form(empty)]` marks a form with no fields on purpose.
- `#[gpui_form(koruma)]` enables Koruma-backed validation.
- `#[gpui_form(koruma(fluent))]` enables Koruma validation and renders the errors through `rust-i18n`. See [Localization](/docs/localization/).

## Notes on radio, slider, and number_input

> [!NOTE] On master, not in 0.11
> `radio` and `slider` ship in the next release. Track master to use them today.

### radio

- The field type must be an enum. It needs `EnumIter`, `PartialEq`, and `SelectItem`. `SelectItem` also needs `Display`, unless the enum has `#[select_item(fluent)]`.
- The generated prototyping code calls `<T>::iter()`, so the crate that uses the form needs a direct `strum` dependency.
- A `String` field does not work.

### slider

- The field type must be a primitive numeric type, such as `i32`, `u32`, `f32`, or `f64`.
- The generated code casts the `f32` slider value with `as <field type>`. Newtype and decimal field types are not supported.
- `min`, `max`, and `step` take numeric literals. `min` must be less than or equal to `max`, and `step` must be greater than 0.

### number_input

- `as` takes a bare numeric identifier, such as `as = f64`.
- Quoted values (`"f64"`), numeric literals, and paths (`crate::Foo`) are rejected at derive time.
