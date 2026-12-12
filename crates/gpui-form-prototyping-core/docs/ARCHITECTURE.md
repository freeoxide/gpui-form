# gpui-form-prototyping-core Architecture

`gpui-form-prototyping-core` turns `GpuiFormShape` inventory metadata into
scaffolded GPUI form code.

It is intentionally downstream from the derive system: it consumes the metadata
model produced elsewhere rather than reparsing source structs.

## Purpose

This crate exists to:

1. validate `GpuiFormShape` metadata before generation
1. compute reusable field fragments and imports
1. let callers render complete files through a pluggable layout

## Module Layout

- `src/lib.rs`: public exports
- `src/code_gen.rs`: `FormShapeAdapter`, `FormParts`, and `FormLayout`
- `src/imports.rs`: import tracking and grouped rendering
- `src/error.rs`: structured prototyping errors
- `src/implementations/`: per-component field generators

## Generation Pipeline

1. A caller iterates `inventory::iter::<GpuiFormShape>()`.
1. The caller constructs `FormShapeAdapter::new(shape)`.
1. The adapter validates and resolves the raw shape into typed field analysis.
   Each field is wrapped in a `ResolvedField` that exposes `layout()` reaching
   `FieldVariant::layout` (feature #4 metadata).
1. Component-specific generators produce cached render fragments, event
   handlers, imports, subscriptions, and initialization code.
   Infinite-select fields are generated against one runtime
   `InfiniteSelectState` subscription instead of raw select-tree glue code,
   render through `InfiniteSelectState::form_fields()`, and consume the richer
   `InfiniteSelectEvent<T>` payload directly.
   File-picker fields use one `FilePickerState` entity, render the runtime
   `FilePicker`, and store the first selected path in the form value holder.
   Text input fields parse the form-side value type from `FieldVariant`
   metadata instead of assuming `String`.
   Label/description generation emits `rust_i18n::t!` lookups of
   `<form>.<field>_label` / `<form>.<field>_description` keys unless
   `layout.label` / `layout.description` override them verbatim; a missed key
   falls back to the title-cased field name.
   Milestone M3 adds two composed-field generators: nested fields
   (`implementations/nested.rs`) host the nested form's own scaffold as an
   `Entity<<Nested>Form>` scaffold-level struct field rendered inside a
   bordered group (imported by the `crate::<snake>::<Nested>Form`
   convention), and list fields (`implementations/list.rs`) emit a
   `<field>_list_control` impl member rendering repeatable rows over
   `<field>_items()` with per-row Remove buttons and one Add button appending
   a typed default item — wired to the holder's `add_<field>` /
   `remove_<field>` operations. Both manage no subscriptions of their own
   ([D5]/R17: per-item entity churn stays app-authored), and the shared
   section-heading logic skips them (they carry their own layout). Their
   i18n keys stay index-free (hazard 11): a nested group contributes
   `{form}.{field}_label`; a list contributes `{form}.{field}_label`,
   `{form}.{field}_item_label`, `{form}.{field}_add`, `{form}.{field}_remove`,
   `{form}.{field}_move_up`, and `{form}.{field}_move_down`
   (fallbacks "Move Up"/"Move Down" via the same action-word convention).
   `ResolvedField` also gained `step()`, `list_item_struct()` (validated
   ident) and `custom_wrapper()` (validated path). New leaf generators:
   `textarea.rs` (entity + Change handling + prefill/focus, mirroring
   `input.rs`), `radio.rs` (value-only `RadioGroup` keyed by
   `RadioBehaviour::horizontal`, labels via `<Type as SelectItem>::title`),
   and `slider.rs` (entity, `SliderEvent::Change` assigns `value.end()`,
   holder prefill; not `Focusable` so no focus cycle). Date-picker bounds
   need no prototyping tokens (codegen constructor owns them).
   `FormParts` exposes the composed surface as `composed_struct_fields`,
   `composed_struct_inits`, and `composed_impl_members` for layouts to
   splice.
1. The adapter returns:
   - `FormParts` for caller-controlled assembly, or
   - a complete `syn::File` through `generate_file(&impl FormLayout)`
1. The caller formats and writes the resulting file.

## `FormParts` Role

`FormParts` is the boundary between metadata analysis and layout rendering.

It contains:

- stable identifiers
- deduplicated imports
- component creation tokens
- event/subscription/init tokens
- render fragments
- debug helpers
- `i18n_key_items`: tokens emitting a doc-commented `<FORM>_I18N_KEYS` const
  listing every rust-i18n key the generated file resolves, spliced by layouts
  that scaffold locale files
- flags such as `is_empty`, `has_koruma`, and `has_skipped_fields`

List rows additionally emit **Move Up / Move Down** buttons
(`move_<field>(index, index - 1)` / `+ 1`, bounds-guarded, then `cx.notify()`)
alongside Remove; nested-item lists (`item_struct` set) seed Add with
`<ItemFormValueHolder as Default>::default()`, and custom-item lists render
`format!("Custom item ...", item)` rows (first of component -> shape ->
item_struct -> field name). Scalar textarea/radio/slider items reuse the same
row controls. The nested generator honours `FieldLayout`: `description`
(kit `Field::description`), `disabled` (0.5-opacity container), and
`collapsible` (`Collapsible::new().open(true)` wrapping label + content;
import emitted only then). Default layouts keep the plain bordered group.

The `render_children` fragment is assembled with order-preserving section
grouping: when a field's `layout.section` is `Some` and differs from the
previous field's section, a section heading (`.child(field().label(<heading>))`)
is prepended before that field's render child. Unsectioned fields emit no
heading and reset the tracker. This is the consumption point for the
metadata-first `section` hint (feature #4); `label`/`description` flow through
the existing label/description token generators.

`schema_markdown(&FormSchema)` renders the export document for docs/fixtures:
field notes surface `step`/`disabled`/`collapsible`/`columns`, and component
labels surface the new payloads (DatePicker min/max, PhoneInput
country_field/region, Textarea rows, Radio orientation, Slider bounds,
Custom introspection, List item_struct).

This allows callers to define different layout styles without reimplementing
field analysis.

## Import Strategy

Imports are tracked close to where they are needed:

- fragment-level imports live in the core generation layer
- component-specific imports live in each field generator
- `ImportSet` deduplicates and groups them into compact `use` statements

This avoids layouts having to rediscover which imports the generated fragments
need.

## Field Resolution

The generator parses `FieldVariant::value_type` as a full Rust type, not just a
bare identifier. That is important because inventory metadata may carry:

- crate-qualified enum paths
- nested module paths
- type overrides emitted by the derive layer
- source/form conversion metadata and generated value-holder wrapping policy

Each field is resolved once into a typed internal representation before any
component-specific generation runs.

## Dependent-Field Resets (M4, backlog #12)

`implementations/mod.rs` exposes `dependent_reset_statements(field, shape,
receiver)`: for every field whose `FieldVariant::depends_on` names this field,
it emits a reset of the dependent's HOLDER value (`None` for Option-wrapped
holders, `Default` otherwise). The value-component generators (input,
number_input, phone_input via input, select, infinite_select, date_picker,
file_picker, switch, checkbox) splice these statements into their change
handling, so scaffolds get reset-on-parent-change wiring — [D5]: scaffolds
may wire events; the derive never does. Re-syncing the dependent's WIDGET
stays app-authored; the reset statements are empty for fields without
dependents, so existing shapes emit identical tokens.

## Current Custom Component Behavior

For `ComponentsBehaviour::Custom(CustomComponentBehaviour)`:

- the generator still initializes custom state into generated `FormFields`
- imports include the component path (when it contains `::`), every
  `behaviour.suggested_imports` entry (`ImportItem::path`; malformed entries
  fail fallibly), and `behaviour.wrapper` when it contains `::`
- `render_hint` is honoured: `Placeholder` always emits the placeholder div
  (mentioning `display_name`, the field name, and clearability when set);
  `Wrapper` emits `#wrapper::new(#component::new(&entity))` when a component
  is known, else `#wrapper::new(&entity)` (falling back to
  component-new/placeholder when no wrapper path exists);
  `ComponentNew`/`Default` emit `#component::new(&entity)` when known, else
  the placeholder (with `display_name`)
- `clearable` with value binding keeps the existing `Clear` arm; without
  value binding it appears in placeholder text only — no invented affordance
- custom subscriptions are generated only when `FieldVariant::custom_value_binding`
  is true; the field's shape must provide the generic
  `CustomComponentValueAdapter<T>` hook that maps events to value updates

## Coordination Rules

When adding or changing a component:

1. update the field generator mapping under `src/implementations/`
1. consume any new `ComponentsBehaviour` payloads
1. update imports for newly referenced runtime types
1. verify the example generator under `examples/prototyping`

## When To Update This Document

Update this file when:

- the adapter/layout boundary changes
- `FormParts` fields change meaning
- custom component generation behavior changes
- import handling or field-resolution strategy changes
- section-grouping, label-override, or description-override consumption of
  `FieldVariant::layout` changes
