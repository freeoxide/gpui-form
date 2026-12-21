---
title: Prototyping
lede: "Generate GPUI form files from the GpuiFormShape metadata that #[derive(GpuiForm)] registers, instead of wiring each form by hand."
group: "Tooling"
order: 19
---

Prototyping reads the form metadata that `#[derive(GpuiForm)]` registers and writes GPUI form files from it. Use it to scaffold each form. Application code still starts from the `gpui_form` facade.

## Setup

Enable the `inventory` feature on `freeoxide-gpui-form` and add the prototyping crate:

```toml
[dependencies]
freeoxide-gpui-form = { version = "0.11", features = ["inventory"] }
freeoxide-gpui-form-prototyping-core = "0.11"
```

Shapes register through `inventory`. A crate that is not linked into the generator binary registers no shapes. The example links its input crate with `extern crate some_lib;`.

## Quick example

```rust
use gpui_form::schema::registry::{GpuiFormShape, inventory};
use gpui_form_prototyping_core::FormShapeAdapter;

for shape in inventory::iter::<GpuiFormShape>() {
    let parts = FormShapeAdapter::new(shape)
        .parts()
        .expect("shape metadata should be valid");

    let _imports = parts.imports;
}
```

## Main API

| Item                                                 | Purpose                                                                                                       |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `FormShapeAdapter::new(shape)`                       | Wraps one `GpuiFormShape`.                                                                                    |
| `FormShapeAdapter::parts()`                          | Returns `PrototypingResult<FormParts>` with validated identifiers, imports, and form fragments for one shape. |
| `FormShapeAdapter::generate_file(&layout)`           | Returns `PrototypingResult<syn::File>` built by your `FormLayout`.                                            |
| `FormLayout`                                         | Trait that defines the file structure. Its `generate_file` method receives the `FormParts`.                   |
| `schema_markdown(&FormSchema)`                       | Renders a schema export as a Markdown reference table. See [Schema export](/docs/schema-export/).             |
| `implementations::collect_i18n_keys(&GpuiFormShape)` | Lists every i18n key one shape needs.                                                                         |
| `PrototypingError`                                   | Reports malformed metadata as an error instead of panicking.                                                  |

## Run the example

The `examples/prototyping` crate is a generator that walks the inventory and writes files to `examples/prototyping/output`.

```bash
cargo run -p prototyping
```

Each run does three things:

1. Creates the output directory if it does not exist.
2. Removes every `.rs` file in it except `mod.rs`.
3. Writes one file per shape, named after the struct in snake case, and a `mod.rs` that declares them.

Each generated form is a plain GPUI component. It has a `pub struct`, a `pub fn new(window, cx)` constructor, and a `Render` implementation. The form title goes through your i18n helper, for example `localize(cx, "user_label")`.

The source is in [examples/prototyping](https://github.com/freeoxide/gpui-form/blob/master/examples/prototyping). See also [Examples](/docs/examples/).

## Localization

Generated labels, descriptions, and titles resolve through `rust-i18n`. The crate that compiles the generated files must:

- depend on `rust-i18n`,
- call `rust_i18n::i18n!("locales", fallback = "en");` at its crate root,
- define a `<form>.<field>_label` and `<form>.<field>_description` key for each field.

```rust
rust_i18n::i18n!("locales", fallback = "en");
```

When a label key is missing, the generated label falls back to the title-cased field name. Each generated form also has a `<FORM>_I18N_KEYS` const that lists its keys. `collect_i18n_keys` returns the same list in code, so a generator can write locale files. The example ships `locales/en.yml`, `locales/fr-FR.yml`, and `locales/zh-CN.yml`. Its tests check that every generated key resolves in all three locales. Run them with `cargo test -p prototyping`.

See [Localization](/docs/localization/) for the runtime side.

## Layout hints

The adapter reads the `section`, `label`, and `description` hints from `FieldLayout`.

- Consecutive fields with the same `section` are grouped. A section heading is emitted when the section changes. Field order does not change.
- `label` and `description` are emitted verbatim when set. Otherwise the generator uses the `<form>.<field>_label` and `<form>.<field>_description` keys.
- `description` is also used as help text wherever the generator emits help text.
- Hints on skipped fields are ignored, because no `FieldVariant` is emitted for them.
- The generator does not render `placeholder`. Read it with `ResolvedField::layout().placeholder` if your layout uses its own input builder.

> [!NOTE] On master, not in 0.11
> `step`, `disabled`, `collapsible`, and `columns` ship in the next release. Track master to use them today.

With those hints set:

- `ResolvedField::step()` returns the wizard step. Steps never reorder the scaffold.
- Nested groups honor `disabled` (a dimmed container) and `collapsible` (a `Collapsible` wrapper, imported only when used).

## Field types

- Text inputs use `FieldVariant::value_type`. Values that are not `String` are parsed with `FromStr`.
- Infinite-select and file-picker fields use the same runtime helpers as hand-written forms. See [Dates and files](/docs/dates-and-files/) and [Infinite select](/docs/infinite-select/).
- A field with `depends_on` gets a reset in its parent's change handler. Each dependent holder value is set to `None` when it is an `Option`, and to `Default` otherwise. The generated code does not update the dependent widget, so clear it yourself in the parent's change handler. See [Field dependencies](/docs/dependencies/).

> [!NOTE] On master, not in 0.11
> `textarea`, `radio`, `slider`, the `date_picker` min and max bounds, and the `phone_input` region ship in the next release. Track master to use them today.

- `textarea` builds an entity and handles `InputEvent::Change`, the same way `input` does. Row bounds come from the generated constructor.
- `radio` holds only a value. It uses `RadioGroup::horizontal` when the `horizontal` setting is on, and `RadioGroup::vertical` otherwise. Options come from `SelectItem` over `EnumIter`. It has no entity or subscription.
- `slider` builds an entity from the field's `{field}_slider` constructor and handles `SliderEvent::Change`. In gpui-kit 1.0 the slider is not `Focusable`, so the generated code has no focus wiring.
- `date_picker` bounds and `phone_input` regions are set in the codegen constructors, so the scaffold needs no extra code.

The `textarea`, `radio`, and `slider` generators target gpui-kit 1.0 (master). The 0.11 release pairs with gpui-kit 0.8.1.

## Custom fields

> [!NOTE] On master, not in 0.11
> `display_name`, `clearable`, `import`, `render_hint`, and `wrapper` ship in the next release. Track master to use them today.

Custom fields read the `CustomComponentBehaviour` metadata set by `component(custom(...))`.

- Imports include the component path when it contains `::`, every `suggested_imports` entry, and the `wrapper` path when one is set.
- `render_hint = placeholder` always emits a placeholder `div`. The placeholder text includes `display_name`, and says so when the field is clearable.
- `render_hint = wrapper` emits `#wrapper::new(#component::new(&entity))`.
- `render_hint = component_new` and `render_hint = default` emit `#component::new(&entity)` when the component path is known. Otherwise they emit the placeholder.
- `clearable` keeps the generated `Clear` arm when the field has a value binding. Without a value binding, it appears only in the placeholder text.

## Lists

A list field gets a row for each item, with Add and Remove buttons. Scalar lists, such as `component(list(item = input))`, are covered.

> [!NOTE] On master, not in 0.11
> `list(item = nested)`, `list(item = custom(...))`, and the Move Up and Move Down controls ship in the next release. Track master to use them today.

The generated list helper is named `<field>_list_control`. These keys do not include the index:

- `{form}.{field}_label` for the list.
- `{form}.{field}_item_label` for each item.
- `{form}.{field}_add`, `{form}.{field}_remove`, `{form}.{field}_move_up`, and `{form}.{field}_move_down` for the buttons. The fallback texts are "Move Up" and "Move Down".

- Adding a row appends `Default::default()`. The item type is inferred, so no import is needed.
- A custom item renders a `format!("Custom item ...")` row using its Debug output.
- Every row has Move Up and Move Down buttons. They call the holder's `move_<field>(index, index -/+ 1)` method, which is guarded, then call `cx.notify()`.
- A nested form (`component(nested)`) becomes an `Entity<<Nested>Form>` field inside its parent. The adapter returns `composed_struct_fields`, `composed_struct_inits`, and `composed_impl_members` in `FormParts`. A custom layout must splice these into its output.

## Related

- [Examples](/docs/examples/)
- [Localization](/docs/localization/)
- [Schema export](/docs/schema-export/)
- [Crate map](/docs/crates/)
