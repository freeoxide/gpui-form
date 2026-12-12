# Feature backlog

Status: **living** — candidate and shipped features for `gpui-form` work. Shipped items are marked inline. The state/validation/submission subset has an executable delivery plan in [`form-feature-parity-plan.md`](form-feature-parity-plan.md). Everything that still needs a breaking-API decision or human design sign-off is collected in [`remaining-work-plan.md`](remaining-work-plan.md) — items below marked "shipped" link there for their remainders.

## Scope boundary

`gpui-form` should stay centered on derive-driven, type-safe form generation.
It is not a general GPUI widget library.

The workspace currently has three related layers:

1. **Headless form metadata and generated value state** in the derive, schema,
   codegen, and core crates.
2. **GPUI integration glue** that maps generated form fields onto
   `gpui-kit` controls.
3. **Small form-specific runtime helpers** in `gpui-form-component`, such as
   date picker, file picker, infinite select state, and custom component
   contracts.

Prefer features that improve generated state, metadata, validation, conversion,
and prototyping. Add new rendered controls only when they are form-specific
runtime primitives or thin mappings to existing `gpui-kit` widgets.

## Highest-value candidates

### 1. Form-state persistence and dirty tracking

> **Status: shipped (feature #1).** Opt-in `serde` (de)serialization of the generated holder plus
> the pure, GPUI-free `gpui_form::core::FormState<H>` wrapper (is_dirty / reset_to_baseline /
> diff_against) are live. See `form-state-persistence.md`.

See [`form-state-persistence.md`](form-state-persistence.md).

Generated forms should support save/restore workflows and know whether the user
changed the holder from its initial value. This is the most immediately useful
headless feature because it benefits settings panes, editors, wizards, and
long-lived form sessions without expanding the widget surface.

Candidate API shape:

```rs
let state = gpui_form::core::FormState::new(initial_holder);

state.is_dirty();
state.reset_to_baseline();
state.diff_against(&initial_holder);
```

### 2. Nested forms

> **Status: shipped (M3 v1).** `#[gpui_form(component(nested))]` composes
> another `#[derive(GpuiForm)]` struct: the holder stores the nested form's
> `<Name>FormValueHolder`, conversions compose through its `From` impls, and
> `#[koruma(nested)]` on the source field runs the nested validators through
> the outer `validate()`. Typed paths compose (`address_root()` +
> `join(&AddressFormPath::city())` -> `address.city`), `error_for` routes
> any `address...` path to the nested slot, and `<field>_errors()` re-keys
> into the nested form's own error map for the inner validator kinds.
> Value-only: the group renders no leaf control; rendering is app- or
> prototyping-authored. Worked example: root `README.md` §Nested Forms and
> Repeated Fields.

Support composing generated forms from other generated forms.

```rs
#[derive(gpui_form::GpuiForm)]
pub struct User {
    #[gpui_form(component(input))]
    pub name: String,

    #[gpui_form(component(nested))]
    pub address: Address,
}
```

This belongs primarily in the derive, schema, codegen, and prototyping layers.
The runtime should only need enough metadata for generated render code to place
the nested fields.

Key design questions:

- Should nested forms flatten field names or preserve a nested path?
- How should validation errors expose nested paths?
- Should nested field groups have optional labels, sections, or collapsible
  rendering metadata?

### 3. Repeated fields

> **Status: shipped (M3 v1 + follow-ups).** `#[gpui_form(component(list(item = <scalar kind>)))]`
> edits a `Vec<T>`: the holder stores the plain item Vec and gains
> `add_<field>` / `remove_<field>` / `insert_<field>` / `move_<field>` /
> `swap_<field>` / `<field>_items` / `<field>_items_mut` (facade mirrors all
> but `items_mut`); `each(...)` element validators stay element-scoped so
> koruma reports failures per item index, surfaced through
> `error_for(&Path::tags(2))` (typed-index routing) and
> `tags_element_error(2)`. Follow-ups shipped: `list(item = nested)` stores
> `Vec<ItemFormValueHolder>` with elementwise conversions and, under
> `#[koruma(nested)]`, per-item errors via `<field>_item_errors(index)` /
> `<field>_failing_items()` / typed-index `error_for` (synthesised
> `<Name>FormNestedListValidation`); `list(item = custom(shape = ...))`
> records custom metadata on the list variant; per-item touched tracking on
> `<Name>FormState` remaps automatically through facade list ops. List-item
> paths carry a typed `PathSegment::Index` — never a formatted string.
> Remaining (per-item `Entity` management and fallible element conversion /
> `ConversionError.index` population) lives in
> [`remaining-work-plan.md`](remaining-work-plan.md) §7–8. Worked example:
> root `README.md` §Nested Forms and Repeated Fields.

Support editable collections such as `Vec<T>`.

```rs
#[derive(gpui_form::GpuiForm)]
pub struct PostEditor {
    #[gpui_form(component(list(item = input)))]
    pub tags: Vec<String>,

    #[gpui_form(component(list(item = nested)))]
    pub contacts: Vec<Contact>,
}
```

This is a form-generation feature more than a widget feature. The generated
holder needs typed add/remove/reorder behavior, and prototyping needs to emit
repeatable row scaffolding.

Shipped scope (this item's follow-ups are done — see the status block above):

- `Vec<T>` only.
- Add/remove plus reorder (move/swap) and nested/custom item forms have shipped.

### 4. Layout and section metadata

> **Status: shipped (METADATA-FIRST v1).** The `section`, `label`,
> `description`, `placeholder`, and `width` hints are live. They attach a
> `gpui_form::schema::FieldLayout` to each `FieldVariant` for generators and
> prototyping to consume (the prototyping generator groups by `section`,
> prefers `label`, and emits `description` where it already produces help text).
> The generated form code itself is unchanged; `width` is a hint, not a layout
> engine. `columns` / `disabled` / `collapsible` hints have since shipped
> (see the layout hints in the schema/prototyping surface).

Add non-rendering hints that generated/prototyped forms can consume.

```rs
#[derive(gpui_form::GpuiForm)]
pub struct AccountSettings {
    #[gpui_form(section = "Account", component(input))]
    pub username: String,

    #[gpui_form(section = "Advanced", component(switch))]
    pub enable_experimental: bool,
}
```

This should stay metadata-first. Application code and prototyping generators can
choose how to render sections, columns, help text, and field grouping.

Useful first attributes:

- `section = "..."`
- `label = "..."`
- `description = "..."`
- `placeholder = "..."`
- `width = full | half | third`

### 5. Async/select provider contracts

> **Status: open — design sign-off required.** See
> [`remaining-work-plan.md`](remaining-work-plan.md) §1 (sync vs async
> provider, search ownership, restore-from-ID, loading/error states).

Add a typed provider abstraction for choices that are not known at compile time.

```rs
#[gpui_form(component(async_select(provider = UserSearchProvider)))]
pub assignee: Option<UserId>,
```

This should be designed as a provider contract plus generated state wiring, not
as a new standalone select widget. The rendered control can still be backed by
`gpui-kit` where possible.

Key design questions:

- Is the provider sync, async, or both?
- Does search live in the provider trait or the component options?
- How are selected values restored when only an ID is persisted?
- How are loading and error states exposed to generated render code?

### 6. Validation and error metadata improvements

> **Status: shipped (M1 typed error access, M3 paths).** Koruma-gated holders gain
> `validate_fields()`, the `<Name>FormFieldErrors` map, and the
> `<Name>FormFieldError` borrowing enum, keyed by `<Name>FormPath`:
> `error_for(&UserProfileFormPath::username())`, per-field `issue_keys()`
> (`validation.*` keys), typed accessors, and the
> `gpui_form::core::FormFieldErrors` trait (`is_empty`/`failing_paths`) for
> generic code. Inner newtype/nested validator kinds report the generic
> `validation.invalid` key and stay reachable through the typed accessors.
> Per-item element paths shipped with #3: typed-index
> `error_for(&Path::tags(2))` / `tags_element_error(2)`, plus nested-list
> `<field>_item_errors(index)` / `<field>_failing_items()`. The facade adds
> `validate_field(&path)` (whole-form run, per-field result). Precise inner
> issue-key granularity for nested/newtype slots remains a minor item in
> [`remaining-work-plan.md`](remaining-work-plan.md). Worked example: root
> `README.md` §Validation With Koruma.

Koruma integration already mirrors validator attributes onto generated value
holders. The next step is better generated error access for UI code.

Candidate APIs:

```rs
holder.validate_fields();
holder.field_errors();
holder.error_for(&UserProfileFormPath::username());
```

The main value is stable typed field paths, including future nested/list paths,
so callers do not have to match validation output with ad hoc strings.

### 7. Submit lifecycle helpers

> **Status: shipped (M2 validation + submit lifecycle).** The headless
> `gpui_form::core::submit::SubmitTracker<E>` owns the full lifecycle —
> `begin()` re-entry guard, `submit_count()`, `is_submitting()` /
> `is_submitted()` / `is_submit_successful()` / `can_submit()`, `last_error()`
> / `take_last_error()`, `abandon()`, `set_error` / `clear_error` for
> server-side injection, and `reset()` — with a generation/epoch guard that
> ignores stale async completions. `SubmitAction<H>` is the executor-free
> submit hook contract. The opt-in `#[gpui_form(submit)]` attribute emits a
> `<Name>FormSubmission` alias per form (koruma error type as the failure
> type; `submit::BoxError` otherwise). Koruma-gated `<Name>FormState`
> facades also compose a snapshot-compare validation cache for a live
> `is_valid` (see the M1 field-level state notes), and
> `AsyncFieldValidation<H>` is the executor-free async per-field validation
> contract (`validate(async_fn = ...)` parses and records metadata only in
> this milestone). Worked example: root `README.md` §Submit Lifecycle and
> Live Validation.

Add optional headless workflow state for common submit flows.

```rs
form_submission.is_submitting();
form_submission.last_error();
form_submission.submit(|value| async move { save(value).await });
```

This should be optional runtime glue, not required generated state. The holder
should remain plain data.

### 8. Typed field paths and field IDs

> **Status: shipped (FLAT v1 + M3 composition).** The shared primitive
> `gpui_form_core::FieldPath` (re-exported as `gpui_form::FieldPath`) and the
> generated `<Name>FormPath` newtype per form are live, including the M3
> typed composition from #2/#3: `<field>_root()` + consuming appenders and
> typed-index `<field>(index)` constructors, plus cross-form `join`.
> `field_index()` remains root-only (dense); per-item/nested touched paths
> are recorded separately by the facade.

Expose stable generated identifiers for every field.

```rs
UserProfileFormPath::username();
UserProfileFormPath::new(&["address", "city"]);
```

The generated `<Name>FormPath` is a newtype over the headless, GPUI-free,
serde-free `FieldPath`, giving validation, dirty tracking, focus management,
analytics, and schema export one shared way to name fields without ad hoc
strings. It ships with one same-named constructor per non-skipped field (no
generics, even on generic source structs) and is the naming foundation for the
upcoming field-level validation (#6), field-level diff (#9), schema export
(#14), and nested/list paths (#2/#3).

Single-field constructors cover flat fields; typed nested/list composition
(`<field>_root()`, `<field>(index)`, `join`) shipped with #2/#3, and
hand-built multi-segment paths via `<Name>FormPath::new(&["a", "b"])` still work.

### 9. Patch and delta generation

> **Status: shipped (M1 field-level state).** Every form emits a
> `<Name>FormPatch` (one `Option<holder-field-type>` slot per non-skipped
> field; `Some(None)` = changed-to-cleared) plus the `<Name>FormState`
> facade accessors `patch()` / `changed_fields()` / `is_field_dirty(path)`.
> Under the derive crate's `serde` feature the patch serializes as the PATCH
> tri-state (absent = unchanged, `null` = cleared, value = set). Worked
> example: root `README.md` §Saving, Restoring, and Dirty Tracking.

Generate changed-field output from a holder and a baseline.

```rs
let patch = form_state.patch();
let changed_fields = form_state.changed_fields();
```

This should build on the same baseline model as dirty tracking. It is useful for
PATCH APIs, settings writes, audit logs, and "save only what changed" workflows.

Keep this headless: the output should be typed data or typed field paths, not UI
events.

### 10. Partial form holders

> **Status: closed by #9 (D10).** The milestone-4 gate evaluated the M1
> `<Name>FormPatch` against this item's workflows and found it sufficient:
> one `Option<holder-field-type>` slot per field already expresses the
> tri-state ("unchanged / clear / set" — `None` / `Some(None)` /
> `Some(value)`, serialized as absent / `null` / value), and filtering the
> patch by `touched_fields()` covers "edit screens that only send touched
> fields". A separate `#[gpui_form(partial_holder)]` type is therefore NOT
> generated (feature-parity plan decision D10 and rejection 10); the
> `t!`-friendly worked example lives in the root `README.md` §Saving,
> Restoring, and Dirty Tracking.

Generate an optional-field holder for partial updates.

```rs
#[derive(gpui_form::GpuiForm)]
#[gpui_form(partial_holder)]
pub struct UserUpdate {
    #[gpui_form(component(input))]
    pub display_name: String,
}
```

This is distinct from the normal value holder. The normal holder represents the
editable form state; the partial holder represents a sparse update payload.

Useful workflows:

- PATCH endpoints.
- Progressive forms.
- Edit screens that only send touched fields.
- Admin tools that need tri-state "unchanged / clear / set" behavior.

### 11. Wizard and step metadata

> **Status: shipped (metadata).** `#[gpui_form(step = "...")]` records
> `FieldLayout.step` (const builder `with_step`), mirrored into
> `FormSchemaLayout.step`. Steps are a pure projection in declaration order:
> `FormSchema::steps()` / `fields_for_step(step)` on the export and
> `GpuiFormShape::step_names()` / `fields_for_step(step)` on the inventory
> shape. Sibling layout hints shipped alongside: `disabled`, `collapsible`,
> `columns = N` (`N >= 1`). Wizard navigation/rendering stays app-owned.
> Worked example: root `README.md` §Layout and Section Hints.

Add headless grouping for multi-step forms.

```rs
#[derive(gpui_form::GpuiForm)]
pub struct Signup {
    #[gpui_form(step = "Account", component(input))]
    pub email: String,

    #[gpui_form(step = "Profile", component(input))]
    pub display_name: String,
}
```

The derive should expose metadata for steps and field ordering. Applications and
prototyping generators can decide how to render progress indicators, navigation,
and per-step validation.

### 12. Field dependency metadata

> **Status: shipped (M4 field dependencies).** `#[gpui_form(depends_on =
> <field>)]` records the sibling relationship on the schema `FieldVariant`
> (the sibling's field name — the `FieldPath` name-segment representation —
> through const builders), existence-checked at derive time. Prototyping
> scaffolds consume it for reset-on-parent-change placeholders (holder-value
> resets wired into the parent's generated change handling); widget re-sync
> and conditional loading stay app-authored. Worked example: root
> `README.md` §Field Dependencies and Conditional Requiredness.

Represent relationships between fields without owning the UI behavior.

```rs
#[gpui_form(component(select))]
pub country: Country,

#[gpui_form(component(select), depends_on = country)]
pub state: Option<State>,
```

This should produce metadata that generated or application code can consume for
conditional loading, dependent validation, and reset-on-parent-change behavior.

### 13. Conditional requiredness

> **Status: shipped (M4 field dependencies).** `#[gpui_form(required_if =
> <field>)]` desugars at derive time to a generated koruma validator
> (`<Name>FormRequiredIfValidation`) whose `Validate` impl delegates to the
> pure `gpui_form::required_when` — no expression language (the plan's R19).
> The sibling reference is existence-checked and typed (bare ident or quoted
> ident naming a sibling field; `bool` / `Option<bool>` / `Option<T>`
> controlling shapes), violations surface through `validate_fields()` /
> `error_for` / `issue_keys()` with the shared `validation.required` key, and
> the relationship is recorded as `FieldVariant::required_if` metadata.

Expose validation metadata for fields that are required only when another field
has a particular state.

```rs
#[gpui_form(component(input), required_if = "subscribe")]
pub email: Option<String>,
```

This should integrate with the validation layer rather than live as display-only
metadata. The design should avoid stringly typed expressions long term; typed
field paths are the likely foundation.

### 14. Schema export

> **Status: shipped (M5).** Every `#[derive(GpuiForm)]` form emits
> `<Name>FormSchema::schema()`, returning the owned, serializable
> `gpui_form::FormSchema` document — component kinds and behaviour payloads,
> value and conversion types, validation rules, layout hints, nested/list
> composition (M3), and field dependencies (M4). It is a read-only projection
> of the same `FieldVariant`/`FieldLayout` chain the inventory feature
> registers (single metadata source; no `inventory` feature needed for the
> export), round-trips through serde with no feature flag, and
> `gpui-form-prototyping-core`'s `schema_markdown` renders it for docs.
> Worked example: root `README.md` §Schema Export.

Export a structured description of a form's fields, component kinds, defaults,
validation metadata, sections, steps, and custom component hints.

```rs
let schema = UserProfileFormSchema::schema();
```

This would help documentation generation, test fixtures, prototyping tools, and
non-GPUI consumers that want to inspect form shape without running the GPUI
runtime.

### 15. Serde attribute passthrough

> **Status: shipped (holder-only passthrough).** `#[gpui_form(serde(...))]`
> on fields (rename, split rename, repeatable alias, default, skip*,
> skip_serializing_if, with/*_with/getter/bound) and on the struct
> (rename_all, deny_unknown_fields, bound). Requires the `serde` feature
> (writing it without one is a compile error). Scope is the generated value
> holder only; `<Name>FormPatch` mirrors wire keys only
> (`rename`/`alias`/`rename_all`/`deny_unknown_fields`). `flatten`,
> `transparent`, `crate`, serde-on-`skip`, and serde-without-`component(...)`
> are compile errors. Worked example: root `README.md` §Serde passthrough.

If holder persistence is added, allow generated holder fields to preserve
serialization customizations.

```rs
#[gpui_form(component(input), serde(rename = "displayName"))]
pub display_name: String,
```

This should be scoped to generated holder serialization, not source struct
serialization. The derive should make that boundary explicit in docs and error
messages.

### 16. Custom component introspection

> **Status: shipped.** `component(custom(...))` records
> `CustomComponentBehaviour` (`display_name`, `clearable`, repeatable
> `import = "..."` as `suggested_imports`, `render_hint =
> default|component_new|placeholder|wrapper`, `wrapper = <path>`), exported
> on the schema and consumed by prototyping placeholders/imports/wrapping.
> `ComponentsBehaviour::Custom(CustomComponentBehaviour)` replaced the old
> unit variant (0.x minor). Shapes may also set the defaulted trait consts
> `CustomComponentShape::{DISPLAY_NAME, CLEARABLE}`. Worked example: root
> `README.md` §Custom component introspection.

Expose richer metadata for `component(custom(...))` so prototyping can emit
better placeholders.

Candidate metadata:

- component display name
- expected value binding
- whether the component is clearable
- suggested imports
- app-owned render wrapper hints

This should not require custom components to adopt a heavyweight trait unless
the extra metadata is needed.

### 17. Numeric validation coverage

> **Status: shipped/hardened in 0.11.0.** The recorded
> `NumberInputBehaviour.kind` and the emitted input validator now share one
> parse-time classification (`number_input_kind` in `gpui-form-codegen`,
> pinned by test), so `number_input(as = ...)` cannot record one numeric
> family and validate as another. Runtime character checks plus `FromStr`
> parsing against the validation type reject overflow/malformed values
> (e.g. `u8` `"256"`, signed `"00"`) while allowing intermediate input
> (`""`, `"-"`, `"0."`). No residual work tracked here; see
> `CHANGELOG.md` [0.11.0].

Numeric input validation is currently structured around explicit character
checks plus `FromStr` parsing for normal numeric fields. That is the right
direction: it is not regex-driven and should stay type-backed.

The important invariant is that `number_input(as = ...)` parses against the
validation type. That option is meant to let custom numeric types use a standard
numeric family for input semantics without falling back to shape-only checks.

Target behavior:

```rs
#[gpui_form(component(number_input(as = f64)))]
pub price: rust_decimal::Decimal,
```

- Character-level checks still allow useful intermediate input such as `""`,
  `"-"`, and `"0."`.
- Completed values parse against the validation type, such as `f64`.
- Conversion into the field type remains owned by the generated value-holder
  conversion path.
- Repeated decimal points, misplaced signs, overflow for integer validation
  types, and other malformed values are rejected by parsing, not by a growing
  pile of special cases.

### 18. Phone, email, URL, and typed text validation

> **Status: shipped (phone value-layer + text validators).** Phone numbers
> are a first-class component: `component(phone_input)` accepts any globally
> valid number, `component(phone_input(country = <field>))` binds a
> `PhoneCountry` sibling (delegating through `phone_country_id()` /
> `phone_country_label()`; `country::Id` implements the trait), and
> `component(phone_input(region = "US"))` sets a static ISO region
> (`PhoneInputBehaviour::{country_field, region}`). With koruma enabled,
> both enforce at the value layer via generated
> `<Name>FormPhoneCountryValidation` (`validation.phone_number`); the
> headless helpers gained `parse_phone_country_code` and
> `validate_phone_number_for_optional_country`. Text domains shipped:
> `gpui_form::text` pure slug/UUID helpers plus `SlugValidation` /
> `UuidValidation` koruma validators behind the `koruma` feature; email/URL
> are canonical koruma-collection validators (`EmailValidation` /
> `UrlValidation`) with guidance in the root README — no hand-rolled parsers
> in core. Further cross-field rule shapes remain in
> [`remaining-work-plan.md`](remaining-work-plan.md) §10.

Some values look simple but should not use numeric components. Phone numbers are
the clearest example: they can contain `+`, spaces, punctuation, extensions,
country-specific rules, and leading zeros. Treat them as strings or domain value
objects, not integers.

```rs
#[gpui_form(component(input), validate(phone(region = "US")))]
pub phone_number: Option<String>,
```

Dynamic regions should also be supported for forms where country is selected in
another field:

```rs
#[gpui_form(component(select))]
pub country: Country,

#[gpui_form(component(input), validate(phone(region_from = country)))]
pub phone_number: Option<String>,
```

This should be a text-validation feature, not a `number_input` feature.

Recommended direction:

- Keep the rendered control as `component(input)` unless a real phone-specific
  UI wrapper is needed later.
- Add structured validation metadata for common text domains such as phone,
  email, URL, slug, and UUID.
- For phone numbers, prefer a real parser/normalizer such as a libphonenumber
  implementation instead of regex-only validation.
- Support both static phone regions and dynamic regions derived from typed field
  paths, after field-path metadata exists.
- Store normalized output separately from display formatting when possible, for
  example E.164 for phone numbers.
- Keep application-owned domain types supported through `type`, `from`, and
  `into`.

## Component mapping candidates

These are useful only if implemented as mappings to existing controls or small
form-specific runtime wrappers. They should not turn `gpui-form` into a broad
component library.

### Textarea mapping

> **Status: shipped.** `component(textarea)` (optional `min_rows`/`max_rows`)
> maps to gpui-kit 0.13 `Entity<TextareaState>` with `auto_grow` bounds;
> `TextareaBehaviour { min_rows, max_rows }` in schema/prototyping. Note
> `TextareaState` has no `.validate(...)` builder in gpui-kit 0.13, so codegen
> emits no validate chain for textarea.

```rs
#[gpui_form(component(textarea(min_rows = 2, max_rows = 6)))]
pub bio: Option<String>,
```

### Radio group mapping

> **Status: shipped.** `component(radio)` (optional `horizontal`; bare flag
> or `= bool`) is value-only over `SelectItem` enums; `RadioBehaviour {
> horizontal }` in schema/prototyping (`RadioGroup::vertical`/`horizontal`).

```rs
#[gpui_form(component(radio(horizontal)))]
pub visibility: Visibility,
```

This should reuse `SelectItem`-like metadata and target enum choices where a
dropdown is too heavy.

### Slider/range mapping

> **Status: shipped.** `component(slider(min = 0, max = 100, step = 5))`
> maps to gpui-kit `Entity<SliderState>` (`SliderState::new()` chaining
> `.min/.max/.step` + field default); `SliderBehaviour` carries canonical
> bound strings (`min_f32()`/`max_f32()`/`step_f32()` helpers). Not
> `Focusable` in gpui-kit 0.13.

```rs
#[gpui_form(component(slider(min = 0, max = 100, step = 5)))]
pub volume: u8,
```

This should build on numeric metadata and validation boundaries rather than
creating a parallel validation system.

## Suggested order

This list is a priority order, not backlog numbering (its "15. Phone…" is
backlog #18; "16. Thin mappings" is the unnumbered component candidates).

1. Form-state persistence and dirty tracking — **shipped (feature #1)**.
2. Numeric validation hardening — **shipped/hardened in 0.11.0 (#17)**.
3. Typed field paths and field IDs — **shipped (FLAT v1 + M3 composition)**.
4. Layout and section metadata — **shipped (METADATA-FIRST v1 + step/
   disabled/collapsible/columns)**.
5. Validation/error metadata improvements — **shipped (M1 typed error
   access + M3 per-item paths)**.
6. Patch and delta generation — **shipped (M1 field-level state)**.
7. Submit lifecycle helpers — **shipped (M2 validation + submit
   lifecycle)**.
8. Nested forms — **shipped (M3 v1)**.
9. Repeated fields — **shipped (M3 + follow-ups: nested/custom items,
   reorder, per-item touched)**; per-item entities and fallible element
   conversion remain in [`remaining-work-plan.md`](remaining-work-plan.md).
10. Partial form holders — **closed by #9** (D10: the patch tri-state already
    expresses cleared-vs-unchanged; no separate holder type).
11. Wizard and step metadata — **shipped (#11)**.
12. Field dependency metadata and conditional requiredness — **shipped (M4
    field dependencies)**.
13. Schema export — **shipped (M5)**.
14. Async/select provider contracts — **open; see
    [`remaining-work-plan.md`](remaining-work-plan.md) §1**.
15. Phone, email, URL, and typed text validation — **shipped (backlog #18:
    phone country/region value-layer enforcement, slug/UUID pure + koruma
    validators, email/URL koruma guidance)**.
16. Thin component mappings such as textarea, radio, and slider —
    **shipped**.

This order keeps the early work mostly headless and additive, then moves into
larger code-generation features after the metadata and state model are stronger.
What remains is collected, with options and recommended defaults, in
[`remaining-work-plan.md`](remaining-work-plan.md).
