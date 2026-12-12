# gpui-form-codegen Architecture

`gpui-form-codegen` is the parse-time component-model and token-generation layer
used by `gpui-form-derive`.

It sits between raw proc-macro attribute parsing and emitted code, giving the
workspace one place to define how built-in components behave at expansion time.

## Purpose

This crate exists to:

1. parse `component(...)` options into a typed internal model
1. map each built-in component onto generated `FormFields` and
   `FormComponents` tokens
1. emit behavior metadata tokens aligned with `gpui-form-schema`

It should stay proc-macro-adjacent rather than becoming a second proc-macro
crate.

## Modules

- `src/lib.rs`: exports the component model
- `src/components.rs`: parse-time component definitions and behavior-token
  generation
- `src/names.rs`: helper naming utilities for generated identifiers
- `src/implementations/`: per-component `ComponentLayout` implementations

## Parse-Time Component Model

`components.rs` defines the typed options for the supported component families:

- `InputOptions`
- `NumberInputOptions`
- `PhoneInputOptions`
- `CheckboxOptions`
- `SwitchOptions`
- `SelectOptions`
- `InfiniteSelectOptions`
- `CustomOptions` (plus introspection: `display_name`, `clearable`,
  repeatable `import = "..."` / `imports`, `render_hint`, `wrapper`; a
  `wrapper` without an explicit hint implies `Wrapper`, and
  `render_hint = wrapper` without a wrapper — or a wrapper with an
  incompatible explicit hint — is a spanned compile error)
- `NestedOptions` (milestone M3: word-only marker — the field's own type
  names the nested form struct)
- `ListOptions` + `ListItemSpec` (`list(item = <kind>)` with an optional
  `add_label`; kinds now include `textarea`/`radio`/`slider`, `nested`, and
  `custom(...)` carried as a parallel `ListOptions.custom: Option<CustomOptions>`
  so `ListItemSpec` stays `Copy`. Bare `item = custom` is rejected with
  `custom(shape = ...)` guidance; `wraps_in_option` inside a list custom is
  rejected because list storage is the `Vec`. Behaviour emission: nested
  items set `item_struct` from the `Vec` inner type, custom items from the
  shape's last segment, scalars `None`)
- `DatePickerOptions` (`min`/`max` as `DateBound::{Iso, Expr}`; ISO literals
  strictly validated `YYYY-MM-DD` incl. leap years, both-ISO `min > max`
  rejected, unknown keys rejected)
- `TextareaOptions` (`min_rows`/`max_rows`, each >= 1, `min <= max`)
- `RadioOptions` (`horizontal`, bare flag or `= bool`)
- `SliderOptions` (`min`/`max`/`step` numeric literals — int/float/negated/
  parenthesized/quoted-string; finite, `step > 0`, `min <= max`; canonical
  digit strings kept for the schema payload, field `default` threaded in
  like select)
- `FilePickerOptions`

Important parse-time responsibilities:

- `number_input(as = ...)` stores validation-type overrides
- `phone_input(country = ...)` stores the sibling country field as
  `PhoneInputBehaviour::country_field` metadata; `phone_input(region = "XX")`
  (quoted or bare, exactly 2 ASCII alphabetic, normalized uppercase;
  `country`+`region` together and unknown keys are compile errors) stores
  `PhoneInputBehaviour::region`. For all three forms — bare, `region`, and
  `country` — `PhoneInputComponent` always emits the prefix-safe
  `::gpui_form::phone::is_valid_phone_input_draft(value)` keystroke filter
  (generated forms need the facade `phone` feature); `region` and
  `country_field` are recorded in `PhoneInputBehaviour` metadata only, and
  full validation runs at the koruma value layer (the derive's job).
- `date_picker(min = ..., max = ...)` layout emits
  `.min_date(::gpui_form::runtime::date_picker::civil_date(y, m, d))` /
  `.max_date(...)` for ISO literals and `.min_date(<expr>)` verbatim for
  expressions; behaviour tokens emit `DatePickerBehaviour { min, max }` as
  canonical strings
- `textarea(...)` layout emits `Entity<TextareaState>` and chains
  `auto_grow(min, max)` / `(min, min)` / `(1, max)` by which bounds are set.
  gpui-kit 0.13 `TextareaState` has **no** `.validate(...)` builder (that
  lives only on the single-line `InputMode` impl), so no validate chain is
  emitted — unlike `input.rs`
- `radio(...)` layout is a no-op (value-only kind: no entity, no subscription)
- `slider(...)` layout emits `Entity<SliderState>` via `SliderState::new()`
  (no window/cx) chaining `.min/.max/.step` and `.default_value((expr) as f32)`
  when the field declares a default
- `select(...)` and `infinite_select(...)` store behavior options plus field
  defaults
- `custom(...)` validates that exactly one of `shape = ...` or `state = ...` is
  present
- `custom(..., wraps_in_option = false)` overrides the default holder wrapping
  rule
- `file_picker` uses the runtime file-picker state and wraps selected paths in
  `Option<PathBuf>` by default

Scope note (M4): the field-level dependency attributes
`depends_on = <field>` / `required_if = <field>` are parsed in the DERIVE
crate's darling layer (`structs.rs::ComponentField`), not here — this crate's
`Components` enum parses the `component(...)` list only, and those attributes
sit beside it at the field level. Their metadata lands on
`FieldVariant::depends_on`/`required_if` (see `gpui-form-schema`); nothing in
this crate consumes them. The same split now covers the layout/wizard hints
(`step`/`disabled`/`collapsible`/`columns`, also derive-parsed onto
`FieldLayout`) and the `serde(...)` passthrough (derive-parsed, holder-only;
this crate never sees it).

## Component Layout Emission

Each component implementation under `src/implementations/` emits two things:

- field entries for generated `FormFields`
- constructor functions for generated `FormComponents`

For `infinite_select`, that emitted field/runtime wiring is intentionally
coarse-grained: generated code stores one runtime `InfiniteSelectState` entity
per form field rather than separate root/child select entities.

This keeps `GpuiForm` expansion readable: the derive layer handles struct-level
coordination while per-component files own the field/runtime wiring details.

## Metadata Emission

The codegen layer also emits `gpui-form-schema` behavior tokens so that
inventory/prototyping metadata stays aligned with generated runtime behavior.

Static component identity is intentionally sourced from
`gpui_form_schema::components::ComponentKind` rather than a codegen-local enum.

## Dependency Boundaries

This crate should know about:

- proc-macro-facing parse-time types (`syn`, `quote`, `proc_macro2`)
- runtime metadata shape (`gpui-form-schema`)

This crate should not know about:

- inventory submission
- Koruma validator parsing
- user-facing facade re-export policy

Those belong in `gpui-form-derive`, `koruma-derive-core`, and `gpui-form`.

## New Component Checklist

When adding a component:

1. add its option type and parse-time definition in `components.rs`
1. add a `ComponentLayout` implementation under `src/implementations/`
1. emit the matching `ComponentsBehaviour` metadata tokens
1. update `gpui-form-schema` to define the runtime metadata shape
1. update `gpui-form-component` if runtime support is required
1. update `gpui-form-prototyping-core` so the generator understands the new
   behavior

## When To Update This Document

Update this file when:

- the parse-time component model changes
- component layout responsibilities move between modules
- metadata emission rules change
