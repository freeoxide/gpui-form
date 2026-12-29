# gpui-form-prototyping-core

Scaffolding utilities built on top of `GpuiFormShape` inventory data.

Use this crate when you want to generate GPUI form code from the metadata
emitted by `#[derive(GpuiForm)]` instead of wiring forms by hand.

Most application code should still start with
[`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md).

## Quick Example

```rs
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

- `FormShapeAdapter::parts()` returns validated identifiers, imports, and form
  fragments for one shape. Milestone M3 (nested forms and repeated fields)
  adds three fragments layouts should splice: `composed_struct_fields` /
  `composed_struct_inits` (nested fields host the nested form's own scaffold
  as an `Entity<<Nested>Form>`) and `composed_impl_members` (list fields get
  a `<field>_list_control` row/add/remove/move helper). Nested/list keys collected
  by `collect_i18n_keys` stay index-free: `{form}.{field}_label` for a nested
  group; `{form}.{field}_label`, `{form}.{field}_item_label`,
  `{form}.{field}_add`, `{form}.{field}_remove`, `{form}.{field}_move_up`, and
  `{form}.{field}_move_down` for a list (move fallbacks: "Move Up"/"Move Down").
- `FormShapeAdapter::generate_file(&impl FormLayout)` renders a full file with
  your chosen layout
- `FormLayout` lets callers define the overall file structure
- `schema_markdown(&gpui_form::FormSchema)` renders the M5 schema-export
  document (what `<Name>FormSchema::schema()` returns) as a Markdown
  reference table — docs/fixture generation over the same metadata the
  scaffolds consume. Field notes surface `step` / `disabled` / `collapsible` /
  `columns`; component labels surface DatePicker `min`/`max`, PhoneInput
  `country_field`/`region`, Textarea `min_rows`/`max_rows`, Radio
  `horizontal`/`vertical`, Slider `min`/`max`/`step`, Custom
  `display_name`/`clearable`/`render_hint` (when non-default)/`wrapper`/
  suggested imports, and List `item_struct`
- `PrototypingError` reports malformed metadata without panicking

## Example Workflow

The workspace example in [`examples/prototyping`](https://github.com/freeoxide/gpui-form/tree/master/examples/prototyping)
shows the normal flow:

1. enable `gpui-form`'s `inventory` feature
1. iterate `inventory::iter::<GpuiFormShape>()`
1. adapt each shape with `FormShapeAdapter`
1. render a file through a custom `FormLayout`
1. clear stale generated modules and write the generated form files

The example's layout emits each form as a plain GPUI component: a `pub struct`
with a `pub fn new(window, cx)` constructor and a `Render` implementation, with
no story-app or `Story` trait glue. Route the form title through the consuming
crate's i18n helper (for example `localize(cx, "<form>_label")`) so generated
titles follow the active locale.

Generated infinite-select and file-picker fields use the same runtime helpers
that hand-written forms use. Generated text inputs use the form-side
`FieldVariant::value_type` and parse non-`String` values with `FromStr` instead
of assuming every text field stores `String`.

The adapter also consumes non-rendering layout hints from
`FieldVariant::layout` (metadata-first, feature #4, plus `step` / `disabled` /
`collapsible` / `columns`). It groups consecutive fields by `section`
(emitting a section heading via the `field()` builder when the section
changes, order-preserving), emits `layout.label` / `layout.description`
verbatim when present and otherwise `rust_i18n::t!` lookups of
`<form>.<field>_label` / `<form>.<field>_description` keys that fall back to
the title-cased field name on a miss, and surfaces `description` where it
already emits help text. `ResolvedField::step()` exposes the wizard step;
steps never reorder the scaffold. Nested groups additionally honour
`description` (kit `Field::description`), `disabled` (dimmed container), and
`collapsible` (a `Collapsible` wrapper, imported only when used).
`placeholder` is reachable through `ResolvedField::layout().placeholder` for
consumers that own a richer input builder; the v1 generator does not render it
itself. Layout hints on skipped fields are ignored (no `FieldVariant` is
emitted for them).

Newer generators (gpui-kit 1.0):

- `textarea`: entity + `InputEvent::Change` handling mirroring `input`,
  rendering `Textarea::new(&self.fields.<field>_textarea)`; row bounds live in
  the codegen constructor (`auto_grow`).
- `radio`: value-only — `RadioGroup::vertical`/`horizontal` by
  `RadioBehaviour::horizontal`, options via `<FieldType as SelectItem>::title(&option)`
  over `EnumIter`, `on_change` writes the holder value. No entity/subscription.
- `slider`: entity via codegen's `{field}_slider` constructor, `SliderEvent::Change`
  assigns `value.end() as <FieldType>`, prefilled from the holder; not
  `Focusable` in gpui-kit 1.0, so no focus wiring.
- `date_picker` bounds and `phone_input` region/country need no extra
  prototyping tokens — they live in the codegen constructors.

Custom fields consume `CustomComponentBehaviour` introspection: imports include
the component path (when it contains `::`), every `suggested_imports` entry,
and the `wrapper` path when present. Rendering honours `render_hint` —
`placeholder` always emits the placeholder div (mentioning `display_name` and,
when set, clearability), `wrapper` emits `#wrapper::new(#component::new(&entity))`
(falling back sensibly when no component path is known), and
`component_new`/`default` emit `#component::new(&entity)` when known, else the
placeholder. `clearable` with `value_binding` keeps the generated `Clear` arm;
without value binding it is noted in placeholder text only.

List scaffolds now cover the follow-ups: nested items
(`ListBehaviour.item = Nested` with `item_struct`) add
`<ItemFormValueHolder as Default>::default()`; custom items render a
`format!("Custom item ...")` Debug row (component -> shape -> item_struct ->
field name); every row carries Add/Remove **Move Up / Move Down** buttons
calling the holder's `move_<field>(index, index -/+ 1)` (guarded, then
`cx.notify()`). Scalar `textarea`/`radio`/`slider` items reuse the same row
controls.

## Localization

Generated labels, descriptions, and form titles resolve through `rust-i18n`.
Generated files call `rust_i18n::t!(...)`, so the consuming crate must depend
on `rust-i18n`, call `rust_i18n::i18n!("locales", fallback = "en")` at its
crate root, and own the `<form>.<field>_label` / `_description` keys —
`layout.label` / `layout.description` overrides replace the lookup with a
verbatim literal. `FormParts` carries `i18n_key_items` (emitted as a
doc-commented `<FORM>_I18N_KEYS` const) and `collect_i18n_keys(&GpuiFormShape)`
lists every key a shape needs, so generators can scaffold the locale files.
This crate's own `locales/{en,fr-FR,zh-CN}.yml` double as the reference
template.

## Field Dependencies (milestone M4)

When a `FieldVariant` records `depends_on = <field>` (from
`#[gpui_form(depends_on = ...)]`), the scaffold wires
reset-on-parent-change placeholders: the parent component's generated change
handling resets every dependent field's holder value (`None` for
Option-wrapped holders, `Default` otherwise). Re-syncing the dependent's
widget stays app-authored — clear it from the parent's change handler in the
generated (or hand-written) consumer.

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for hand-written forms plus derives
- [`gpui-form-schema`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-schema/README.md) if you only need the
  metadata layer
