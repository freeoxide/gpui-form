---
name: use-gpui-form
description: "Use when Codex needs to build user-facing application forms with gpui-form, including adding #[derive(GpuiForm)] to app structs, choosing gpui_form component attributes, using generated form fields/components/value holders, wiring SelectItem or InfiniteSelect enums, and adding custom components."
---

# Use GPUI Form

## Scope Boundary

Treat this skill as a hosted public-usage guide for `gpui-form` consumers. Use
it only for user-facing application workflows: deriving forms on app models,
choosing component attributes, using generated form state, wiring select and
infinite-select enums, and adding app-owned custom components.

Do not use this skill as a contributor guide for `gpui-form` repository
internals. For build, test, format, lint, maintenance, release, or architecture
work, read the repository source, `AGENTS.md`, and the relevant crate
documentation directly.

## Documentation Sources

The docs pages are the canonical user documentation. Read them at
`https://gpui-form.freeoxide.com/docs/<page>/`, or in a checkout of the
repository under `web/src/content/docs/<page>.md`. They carry the install
snippets, component syntax and every feature, and they mark what is on
`master` only. Link to a page instead of transcribing it.

Pages: `introduction`, `installation`, `quick-start`, `components`,
`layout-hints`, `phone-input`, `infinite-select`, `dates-and-files`,
`custom-components`, `nested-and-lists`, `validation`, `form-state`,
`field-paths`, `submit`, `persistence`, `dependencies`, `localization`,
`schema-export`, `prototyping`, `examples`, `crates`.

- `references/api-map.md`: facade import map, component/attribute inventory,
  generated names, and pattern skeletons.
- `examples/README.md`: canonical index of runnable workspace examples.

## Core Workflow

1. Identify the application struct or enum that should drive the form.
2. Check the app's existing `Cargo.toml` and form code for local patterns.
3. Depend on the facade crate and import `gpui_form::{GpuiForm, SelectItem}`.
4. Add `GpuiForm` to a normal Rust struct and annotate each visible field with
   a component.
5. Use generated types named from the source struct: `<Name>FormFields`,
   `<Name>FormComponents`, `<Name>FormValueHolder`, and `<Name>FormPath`.
6. Use `#[gpui_form(default = ...)]` for initial values, `#[gpui_form(skip)]`
   for model fields that should not render, and
   `#[gpui_form(type = ..., from = ..., into = ..., component(...))]` when the
   UI edits a form-side type differing from the model field. Text input
   prototyping parses non-`String` form-side types with `FromStr`.
7. Use paths such as `gpui_form::date_picker`, `gpui_form::file_picker`, and
   `gpui_form::infinite_select` for helper state and compatibility modules.

## Component Selection

- `input` for text-like fields; `number_input` for numeric fields
  (`number_input(as = f64)` for a different numeric representation).
- `checkbox` or `switch` for `bool` fields.
- `select` for a single enum-like choice (plain, `searchable`, or `partial`);
  derive `SelectItem`, plus `EnumIter` when choices come from iteration.
- `infinite_select` for cascading/nested enum trees; derive `InfiniteSelect`
  and `PartialEq` on the enum tree.
- `phone_input` for phone fields (`phone` feature); bare form validates any
  globally valid number, `phone_input(country = <field>)` binds a sibling field
  (type must implement `PhoneCountry`; `country::Id` does), and
  `phone_input(region = "US")` uses a static ISO region. Entity layer: every
  form gates keystrokes through the prefix-safe draft filter
  (`gpui_form::phone::is_valid_phone_input_draft` — typing/backspace work,
  letters rejected), never full parsing. With koruma enabled all three forms
  enforce at the value layer (`validation.phone_number`), and a required
  `phone: String` also rejects blank present values.
- `date_picker` for single dates, optionally bounded:
  `date_picker(min = "2026-01-01", max = <expr>)` (ISO literals or expressions);
  `file_picker` for native path selection on `PathBuf` fields.
- `textarea` for multi-line text (optional `min_rows`/`max_rows`);
  `radio` for enum choice groups (optional `horizontal`; value-only, enum
  must derive `EnumIter` + `PartialEq` + `SelectItem` (and `Display`), with a
  direct `strum` dependency in the consumer crate); `slider` for numeric ranges on primitive numeric fields only (optional
  `min`/`max`/`step`).
- `custom(...)` when the app owns the state/widget contract (state derive,
  `custom_component_shape!`, optional `value_binding`).
- `nested` to compose another `#[derive(GpuiForm)]` struct: the holder stores
  the nested form's `<Name>FormValueHolder`; add `#[koruma(nested)]` on the
  source field to run the nested validators through the outer `validate()`.
- `list(item = <scalar kind>)` to edit a `Vec<T>`: the holder gains
  `add_<field>` / `remove_<field>` / `insert_<field>` / `move_<field>` /
  `swap_<field>` / `<field>_items` / `<field>_items_mut`, and `each(...)`
  element validators report failures per item index.
- `list(item = nested)` stores `Vec<ItemFormValueHolder>` (elementwise
  conversions); under `#[koruma(nested)]` use `<field>_item_errors(index)` /
  `<field>_failing_items()` (an iterator of `(usize, &<Item>FormFieldErrors)`
  pairs in item order — collect it if you need a `Vec`) / typed-index `error_for`.
- `list(item = custom(shape = ..., component = ...))` for custom items.

Full syntax inventory: <https://gpui-form.freeoxide.com/docs/components/>, or
`references/api-map.md`.

## Common Patterns

- For selects, derive `SelectItem` on enum-like values and `EnumIter` when the
  app needs iteration-backed choices.
- For cascading or nested selects, derive `InfiniteSelect` and `PartialEq` on
  the enum tree and use `#[gpui_form(component(infinite_select))]`.
- For custom widgets, derive `CustomComponentState` on a state type or declare
  a reusable shape with `gpui_form::custom_component_shape!`.
- For value-bound custom widgets, implement
  `gpui_form::custom::CustomComponentValueAdapter<T>` on the shape and use
  `component(custom(shape = ..., value_binding))`. Both hooks are required:
  `value_change` converts events, and `set_state_value` seeds state from the
  form value (an intentionally inert hook gets an explicit empty body — the
  trait has no silent defaults).
- For typed field naming (validation, dirty tracking, focus, analytics, schema
  export), use the generated `<Name>FormPath` constructors such as
  `UserProfileFormPath::username()`; skipped fields have no constructor.
- For nested forms, name the root with `<field>_root()` and compose deeper
  paths with `join`:
  `UserFormPath::address_root().join(&AddressFormPath::city())` names
  `address.city`. Route nested errors with `error_for` over any
  `<field>...` path, and re-key into the nested form's own map with
  `<field>_errors()` when you need the inner validator kinds.
- For repeated fields, name an item with `<field>(index)` — a typed index
  segment, never a formatted string (`tags.2`). `error_for(&TagsFormPath::tags(2))`
  is `Some` only when item 2 failed; `tags_element_error(2)` exposes the
  element error directly, and nested lists expose
  `<field>_item_errors(index)` / `<field>_failing_items()`. Dirty/patch track
  the whole list through `<field>_root()`; touched tracks per-item paths too,
  remapped automatically by the facade list ops (`insert_*`/`move_*`/`swap_*`/
  `remove_*` — direct holder mutation cannot remap).
- For layout intent, attach non-rendering hints with `section`, `label`,
  `description`, `placeholder`, `width`, plus wizard/group hints `step`,
  `disabled`, `collapsible`, and `columns = N`. Read steps back with
  `FormSchema::steps()` / `fields_for_step(step)`.
- For per-field reset/validation on the facade, use `reset_field(&path)`
  (baseline value + touched cleared) and, on koruma facades,
  `validate_field(&path)` (re-runs whole-form validation, returns that
  field's error).
- For custom components that need tooling metadata, add introspection to
  `component(custom(...))`: `display_name`, `clearable`, repeatable
  `import = "..."`, `render_hint = default|component_new|placeholder|wrapper`,
  `wrapper = <path>`. Shapes may also set the defaulted trait consts
  `CustomComponentShape::{DISPLAY_NAME, CLEARABLE}`.
- For text domains, use `gpui_form::text` pure slug/UUID helpers and
  (`koruma` feature) `SlugValidation`/`UuidValidation` koruma validators;
  email/URL stay canonical koruma-collection `EmailValidation`/`UrlValidation`.
- For submit flows, add `#[gpui_form(submit)]` and drive the generated
  `<Name>FormSubmission` tracker yourself: `begin()` → your async save →
  `finish(result)`. Gate the button on `can_submit()` plus the facade's
  `is_valid()`; render failures through `last_error()` re-keyed with
  `<Name>FormFieldErrors::from_koruma_errors`.
- For live validity, call `state.validate()` from change handlers and read
  `state.is_valid()` in render (cached verdict when fresh, accurate
  recompute when stale — safe in render paths).
- For async checks ("is this username taken?"), implement
  `gpui_form::AsyncFieldValidation<Holder>` (one impl per form, `Ok(())` for
  unhandled fields) and drive it from your own spawn; own debounce and
  latest-wins cancellation app-side.
- For fields that are required only while a sibling controls them
  (`required_if = subscribe` on `email`), add the attribute next to the
  component; violations flow through the normal typed error surface
  (`error_for(&...FormPath::email())` → `issue_keys()` reports
  `"validation.required"`), so existing locale entries render them.
- For dependent fields (state follows country), add `depends_on = <field>` for
  the metadata, and reset the dependent yourself from the parent's change
  handler (clear the holder slot AND the widget) — the derive emits no event
  wiring; prototyping scaffolds emit a holder-value reset placeholder.
- For "save only touched fields" (PATCH payloads), filter
  `state.patch()` by `state.touched_fields()` — the patch tri-state
  (absent/null/value) already expresses cleared-vs-unchanged, so no separate
  partial-holder type is needed.
- For documentation generation, test fixtures, or inspecting a form's shape
  without the GPUI runtime, call `<Name>FormSchema::schema()`: an owned,
  serializable `gpui_form::FormSchema` covering component kinds and payloads,
  validation rules, layout hints, nested/list composition, and field
  dependencies. It round-trips through serde with no feature flag, and
  `gpui-form-prototyping-core`'s `schema_markdown(&schema)` renders it as a
  Markdown reference table.
- Keep consumer code focused on app models, form state, rendering, and
  app-owned components.

## Feature Gotchas

### Phone (`phone` feature)

Headless validation lives in `gpui_form::phone`:
`validate_phone_number` (any valid global number),
`validate_phone_number_for_country_label` (parsed country must match the
selection), `validate_optional_phone_number` /
`validate_required_phone_number` for explicit empty handling, plus
`_for_country_label` variants, `parse_phone_country_code`, and
`validate_phone_number_for_optional_country`, plus
`is_valid_phone_input_draft` (the prefix-safe per-keystroke gate). `country::Id`
implements `PhoneCountry` directly; implement it on an app country enum once
instead of duplicating parser and country-matching logic per UI. Generated
`phone_input` in all three forms (bare / `country = <field>` / `region = "..."`)
uses the draft gate at the entity layer for typing, and — when koruma is
enabled on the struct (`#[gpui_form(koruma)]` or any field `#[koruma(...)]`) —
delegates through `PhoneCountry::phone_country_id` / `phone_country_label` at
the value layer (`validation.phone_number`; bare form validates globally;
required `String` fields reject blank present values). Without koruma there is
no value-layer phone validator — metadata plus the draft gate only. A flat
`#[koruma(nested)]` cannot share a field with `phone_input` or `required_if`.
Details: <https://gpui-form.freeoxide.com/docs/phone-input/>.

### Text validation (`koruma` feature, `master` only)

`gpui_form::text` pure helpers (`is_valid_slug`, `validate_optional_slug`,
`validate_required_slug`, `is_valid_uuid`, `validate_optional_uuid`,
`validate_required_uuid`) plus `SlugValidation`/`UuidValidation` koruma
validators behind the facade `koruma` feature. Email/URL are canonical
koruma-collection attrs (`EmailValidation`/`UrlValidation`; consumer enables
koruma-collection `email`/`url`). Details:
<https://gpui-form.freeoxide.com/docs/validation/>.

### Serde and dirty tracking (`serde` feature)

Enable the facade `serde` feature and wrap the holder in
`gpui_form::FormState` for save/restore and dirty tracking. `FormState` itself
is re-exported unconditionally; only the holder serde derives need the
feature. Scope: `FormState` stores holder data only (no runtime UI state, no
undo/redo); its own dirty/diff is boolean-level; holders with
`#[gpui_form(skip)]` fields round-trip through serde but cannot fully
reconstruct the source struct. Per-field/struct passthrough is
`#[gpui_form(serde(...))]` (keys land on the holder — evaluated against the
holder field type — and the patch mirrors wire keys/`skip*`/struct+field
`bound`, adapts `with`/`*_with` onto its slots so non-`serde` types keep one
wire format, and round-trips `Some(None)` through JSON; `getter` is rejected;
`flatten`/`transparent`/`crate`, serde-on-`skip`, and serde-without-component
are compile errors;
the `serde` feature is required). For
field-level state, use the generated `<Name>FormState` facade instead: it
composes `FormState` + `gpui_form::TouchedFields` and exposes `touch`,
`is_touched`, `touched_fields`, `is_field_dirty`, `changed_fields`,
`reset_field(&path)`, koruma-facade `validate_field(&path)`, facade list ops
(`insert_*`/`move_*`/`swap_*` with automatic per-item touched remapping), and
`patch()` (a `<Name>FormPatch` with one `Option<holder-field-type>` slot per
non-skipped field; `Some(None)` = changed-to-cleared). Reset semantics:
`reset_to_baseline()` clears touched, `reset_to_baseline_keeping_touched()`
and `sync_baseline()` keep it. Call `touch(&path)` from app-authored blur or
change handlers — the derive does not wire events. Details:
<https://gpui-form.freeoxide.com/docs/persistence/> and
<https://gpui-form.freeoxide.com/docs/form-state/>.

### Nested forms and repeated fields

- The nested form must derive `GpuiForm` itself and resolve by the
  `<Name>FormValueHolder` naming convention — a nested field whose type is
  not a derived form fails at name resolution in YOUR crate (the derive
  cannot check it).
- Nested error recursion (`<field>_errors()`) requires the nested form to be
  a non-generic koruma form; plain `error_for` routing over the nested slot
  works for every nested field. A flat-field `#[koruma(nested)]` cannot be
  combined with `required_if` or `phone_input` on the same field (compile error).
- List boundary: `Vec<T>` only. Reorder (`insert_*`/`move_*`/`swap_*`/
  `<field>_items_mut`) ships on holder and (except `items_mut`) facade.
  Per-item input entities are still app-authored — the derive emits holder
  operations and metadata, not per-item subscriptions (see
  `docs/remaining-work-plan.md` in the repo).
- List-item paths have no dense touched index (`field_index()` stays
  root-only); per-item touched tracking ships on the facade and remaps
  through facade list ops. Direct holder mutation cannot remap it.

### Field dependencies and conditional requiredness

`depends_on = <field>` (metadata-only: consumers read it for conditional
loading and reset-on-parent-change) and `required_if = <field>` (enforced:
desugared to a generated koruma validator) both name a SIBLING field of the
same struct, existence-checked at derive time — bare ident or quoted string,
never a condition expression (no rule DSL). Both need a `component(...)` on
the same field. `required_if` constraints: the target's holder field stores
`Option<T>`, and the controlling sibling holds `bool` (required when `true`),
`Option<bool>` (required when `Some(true)` — an explicit off does not
require), or another `Option<T>` (required when set). A `required_if` field
never also gets the synthetic unconditional required rule, and its failures
reuse the `validation.required` locale key. Details:
<https://gpui-form.freeoxide.com/docs/dependencies/>.

### Typed field paths

Every form emits `<Name>FormPath`, a typed newtype over
`gpui_form::FieldPath` (no feature flag, no GPUI, no serde). One constructor
per non-skipped field; skipped fields have none. Milestone M3 added typed
composition: nested fields get `<field>_root()` plus a consuming appender
`fn <field>(self)`, list fields get `<field>_root()` plus
`fn <field>(index: usize)` with a typed index segment, and every form gets
`join` for cross-form composition — prefer these over hand-built paths.
`<Name>FormPath::new(&["a", "b"])` still works for names-only paths. The
same type carries `FIELD_NAMES`, `FIELD_COUNT`, `all_paths()`,
`field_index()`, and `path_for_index()` for declaration-order iteration and
dense index mapping (single-segment flat paths only; unknown or hand-built
multi-segment paths map to `None` and are inert in field-level state).
Koruma forms also gain path-keyed error access:
`holder.validate_fields()` →
`errors.error_for(&<Name>FormPath::field())` with per-field `issue_keys()`
(`validation.*` keys; inner newtype/nested failures report
`validation.invalid`). Details: <https://gpui-form.freeoxide.com/docs/field-paths/>
and <https://gpui-form.freeoxide.com/docs/validation/>.

### Submit lifecycle and live validation

`#[gpui_form(submit)]` (opt-in, no feature flag) emits a
`<Name>FormSubmission` alias over the headless core `SubmitTracker` —
koruma forms alias over the typed koruma error (`ValidateExt::Error`),
others over `gpui_form::submit::BoxError`. The tracker never runs futures:
wrap `begin()` → your future → `finish(result)` in `cx.spawn` yourself.
`begin()` returns `false` while a submit is in flight (double-click guard),
stale completions (after `reset()`, or with no attempt in flight) are
ignored via the generation guard, and `set_error`/`clear_error` inject
server-side errors. Koruma-gated `<Name>FormState` facades additionally
compose `gpui_form::ValidationCache`: call `state.validate()` when
validation should refresh, read `state.is_valid()` anywhere (never lies),
`state.validation()` for the cached map, `invalidate_validation()` as the
manual escape; resets invalidate, `sync_baseline()` does not. Async
validation is contract-only (`gpui_form::AsyncFieldValidation`) — the
`validate(async_fn = ...)` attribute parses/records metadata but nothing
executes it yet. Details: <https://gpui-form.freeoxide.com/docs/submit/>.

### Localization (rust-i18n 4)

Same backend as `gpui-kit` widgets, so widget and form text share one active
locale. Workflow: each localizing crate owns its `locales/<locale>.yml` files
and calls `rust_i18n::i18n!("locales", fallback = "en")` — `t!` is
crate-local. Switch app-wide locale through `gpui_form::i18n`
(`init(cx)`, `change_locale(cx, ...)`, `localize_message(cx, key)`); built-in
runtime copy ships en/fr-FR/zh-CN. `#[gpui_form(koruma(fluent))]` and
`#[select_item(fluent)]` resolve `<form>.<field>_label`, `validation.<kind>`,
and `<enum>.<variant>` keys through the app's own locales, falling back to
humanized keys or variant names. `t!` returns `Cow<str>` — deref rather than
calling unstable `str` methods. Details:
<https://gpui-form.freeoxide.com/docs/localization/>.

### Layout and section hints

`section`, `label`, `description`, `placeholder`, `width = full | half |
third`, `step`, `disabled`, `collapsible`, `columns = N` are metadata-only:
they describe intent, they do not drive GPUI rendering. Section grouping is
order-preserving; wizard steps project via `FormSchema::steps()` /
`fields_for_step(step)` without reordering. Hints on
`#[gpui_form(skip)]` fields are ignored. Prototyping groups by `section`,
prefers `label`, emits `description` where it already produces help text,
honours nested `disabled`/`collapsible`, and the width enum is re-exported
as `gpui_form::LayoutWidth`. Details:
<https://gpui-form.freeoxide.com/docs/layout-hints/>.
