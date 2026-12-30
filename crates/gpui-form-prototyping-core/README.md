# gpui-form-prototyping-core

Generates GPUI form files from the `GpuiFormShape` metadata of `#[derive(GpuiForm)]`.

## What It Provides

- `FormShapeAdapter`, `FormParts`, and `FormLayout` to build a file for each form: [Prototyping](https://gpui-form.freeoxide.com/docs/prototyping/).
- `collect_i18n_keys` to list the locale keys of a form: [Prototyping](https://gpui-form.freeoxide.com/docs/prototyping/).
- `schema_markdown` to render a schema export as a table: [Schema export](https://gpui-form.freeoxide.com/docs/schema-export/).

## Who Should Depend on It

Depend on it in a generator binary that scaffolds forms. Application code does not need it.

## Installation

```toml
[dependencies]
freeoxide-gpui-form = { version = "0.11", features = ["inventory"] }
freeoxide-gpui-form-prototyping-core = "0.11"
```

New projects cannot resolve this without an extra step, because koruma 0.9 is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/).

## Example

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

## Documentation

- [Prototyping](https://gpui-form.freeoxide.com/docs/prototyping/)
- [Runnable generator](https://github.com/freeoxide/gpui-form/blob/master/examples/prototyping)
- [Architecture](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-prototyping-core/docs/ARCHITECTURE.md)

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for hand-written forms with derives
