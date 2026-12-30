# gpui-form-schema

The metadata types that describe a `gpui-form` form.

## What It Provides

- `GpuiFormShape`, `FieldVariant`, and the `inventory` registry: [Prototyping](https://gpui-form.freeoxide.com/docs/prototyping/).
- `FormSchema`, the serializable export of a form: [Schema export](https://gpui-form.freeoxide.com/docs/schema-export/).
- `FieldLayout` and `LayoutWidth`: [Layout hints](https://gpui-form.freeoxide.com/docs/layout-hints/).
- `ComponentKind`, `ComponentsBehaviour`, and the settings of each component: [Component reference](https://gpui-form.freeoxide.com/docs/components/).

## Who Should Depend on It

Depend on it directly in tooling that reads form metadata. The `gpui-form` facade re-exports it as `gpui_form::schema`.

## Installation

Until the next release, depend on `master` from git. The crates.io release, 0.11.0, does not resolve in a new project, because it needs koruma 0.9, which is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/#tracking-master).

```toml
[dependencies]
freeoxide-gpui-form-schema = { git = "https://github.com/freeoxide/gpui-form" }
```

## Example

Forms register themselves when `gpui-form` has the `inventory` feature and their crate is linked in.

```rust
use gpui_form_schema::registry::{GpuiFormShape, inventory};

for shape in inventory::iter::<GpuiFormShape>() {
    println!("form: {}", shape.struct_name);

    for field in shape.components {
        println!("  {} -> {}", field.field_name, field.behaviour.component_name());
    }
}
```

## Documentation

- [Schema export](https://gpui-form.freeoxide.com/docs/schema-export/)
- [Architecture](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-schema/docs/ARCHITECTURE.md)

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for application development
- [`gpui-form-prototyping-core`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-prototyping-core/README.md) for scaffold generation
