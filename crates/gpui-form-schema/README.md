# gpui-form-schema

Shared schema and inventory metadata for the `gpui-form` ecosystem.

Most applications should use [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) instead.
Use this crate directly when you are building tooling, runtime integrations, or
prototyping flows around generated form metadata.

## What It Provides

- `components::ComponentKind` (incl. `Textarea`, `Radio`, `Slider`)
- `components::ComponentsBehaviour` (incl. `Textarea(TextareaBehaviour)`,
  `Radio(RadioBehaviour)`, `Slider(SliderBehaviour)`,
  `DatePicker(DatePickerBehaviour)`, `Custom(CustomComponentBehaviour)`,
  `PhoneInput(PhoneInputBehaviour { country_field, region })`)
- `components::SelectBehaviour`
- `components::InfiniteSelectBehaviour`
- `components::NumberInputBehaviour`
- `components::TextareaBehaviour` (`min_rows`/`max_rows`),
  `components::RadioBehaviour` (`horizontal`),
  `components::SliderBehaviour` (`min`/`max`/`step` canonical strings plus
  `min_f32()`/`max_f32()`/`step_f32()` helpers),
  `components::DatePickerBehaviour` (`min`/`max`),
  `components::CustomComponentBehaviour` (`display_name`, `clearable`,
  `suggested_imports`, `render_hint`, `wrapper`) with
  `components::CustomRenderHint` (`Default`/`ComponentNew`/`Placeholder`/`Wrapper`)
- `layout::FieldLayout`
- `layout::LayoutWidth`
- `registry::GpuiFormShape`
- `registry::FieldVariant`
- `registry::inventory`
- `registry::FormSchema` (+ `FormSchemaField`, `FormSchemaComponent`,
  `FormSchemaLayout`): the owned, serializable schema-export document
  `<Name>FormSchema::schema()` returns

`FieldVariant` records both source-model and form-side value types, generated
value-holder wrapping, conversion expressions, custom component shape paths,
opt-in custom value-binding metadata, and a `FieldLayout` carrying non-rendering
layout hints (`section`, `label`, `description`, `placeholder`, `width`,
`step`, `disabled`, `collapsible`, `columns`) for generators. `FieldLayout`
is metadata-first: it describes intent and leaves rendering to the consumer.
All string hints are `&'static str` and both `FieldLayout` and `LayoutWidth`
are `const`-constructible so the derive can build them inside
`inventory::submit!` blocks (const builders include `with_step` /
`with_disabled` / `with_collapsible` / `with_columns`). Wizard grouping is a
projection, never a reorder: `GpuiFormShape::step_names()` /
`fields_for_step(step)` on the inventory shape and `FormSchema::steps()` /
`fields_for_step(step)` on the export both return first-appearance step names
with fields in declaration order.

The schema-export view types are a read-only projection of that model into
owned data: `FormSchema::from(&shape)` converts an inventory shape into a
document that derives `Serialize`/`Deserialize` unconditionally (this crate
depends on `serde` directly — exporting is not gated behind the facade's
`serde` feature, which is about holder persistence). The export mirrors the
new payloads as `FormSchemaComponent::{Textarea, Radio, Slider}`,
`DatePicker { min, max }`, `PhoneInput { country_field, region }`, and a
struct-variant `Custom { display_name, clearable, suggested_imports,
render_hint, wrapper }` (all fields defaulted/skipped when absent, so legacy
`{"component":"date_picker"}` / `{"component":"custom"}` documents still
deserialize cleanly). `FormSchemaLayout` likewise mirrors
`step`/`disabled`/`collapsible`/`columns`.

## Example

```rs
use gpui_form_schema::registry::{GpuiFormShape, inventory};

for shape in inventory::iter::<GpuiFormShape>() {
    println!("form: {}", shape.struct_name);

    for field in shape.components {
        println!("  {} -> {}", field.field_name, field.behaviour.component_name());

        // Layout hints are metadata-only; consumers decide how to render them.
        if !field.layout.is_empty() {
            println!("    section: {:?}", field.layout.section);
            println!("    label:   {:?}", field.layout.label);
            println!("    width:   {}", field.layout.width);
        }
    }
}
```

## When To Use This Crate Directly

- You are writing a generator that consumes `GpuiFormShape`
- You need runtime metadata about supported component behavior
- You want inventory access without depending on the facade crate

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for normal application development
- [`gpui-form-prototyping-core`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-prototyping-core/README.md) for
  scaffold generation over this metadata
