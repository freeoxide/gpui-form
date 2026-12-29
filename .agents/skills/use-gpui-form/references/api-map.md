# gpui-form User API Map

Use this reference for application code that consumes `gpui-form`. It maps the
public API surface: facade imports, component/attribute inventory, generated
names, and pattern skeletons. Install snippets and full worked examples live in
the docs pages at `https://gpui-form.freeoxide.com/docs/<page>/` (source:
`web/src/content/docs/<page>.md`). Do not transcribe them here.

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui` |
| :------------------- | :--------- | :-------------------- |
| `0.11` (crates.io)   | `0.8.1`    | `0.3.9` (`gpui-pre`)  |
| `master` (git)       | `1.0.0`    | `0.3.0`             |

`master` additionally tracks workspace `jiff` 1.0 and MSRV Rust 1.95.

Install from crates.io: `freeoxide-gpui-form = "0.11"` (the package publishes under the `freeoxide-` names; the lib stays `gpui_form`, so imports are `use gpui_form::...`).
The crates.io `gpui-form` package belongs to the original `stayhydated/gpui-form`
project, not this one. Optional additive features: `inventory`, `serde`,
`phone`, and `koruma` (`master` only; enables
`gpui_form::text::{SlugValidation, UuidValidation}`). See
<https://gpui-form.freeoxide.com/docs/installation/>, which also covers the yanked
`koruma-derive-core` 0.9.0 that stops new lockfiles from resolving.

## Facade Imports

Prefer imports from `gpui_form`:

```rust
use gpui_form::{CustomComponentState, GpuiForm, InfiniteSelect, SelectItem};
```

Useful facade paths:

- `gpui_form::custom`
- `gpui_form::date_picker`
- `gpui_form::file_picker`
- `gpui_form::infinite_select`
- `gpui_form::numeric`
- `gpui_form::path` (pure field-path module from `gpui-form-core`)
- `gpui_form::phone` (parser-backed phone validation helpers; `phone` feature)
- `gpui_form::text` (pure slug/UUID helpers; `SlugValidation`/`UuidValidation`
  koruma validators behind the `koruma` feature)
- `gpui_form::state` (pure form-state module from `gpui-form-core`)
- `gpui_form::i18n` (rust-i18n locale bridge: `init`, `change_locale`,
  `localize_message`; built-in runtime copy ships en/fr-FR/zh-CN)
- `gpui_form::FieldPath` (typed field-path primitive; no feature flag)
- `gpui_form::FormFieldErrors` (generic per-form error-map contract; koruma forms)
- `gpui_form::FormState` (dirty tracking / reset / diff helper)
- `gpui_form::TouchedFields` (touched-field bitset composed by the generated
  `<Name>FormState` facade)
- `gpui_form::ValidationCache` (snapshot-compare validation-outcome cache
  composed by koruma-gated facades)
- `gpui_form::SubmitTracker`, `gpui_form::SubmitAction`,
  `gpui_form::submit` (headless submit lifecycle; `BoxError` default error)
- `gpui_form::AsyncFieldValidation` (executor-free async per-field
  validation contract; no `Send` bound)
- `gpui_form::custom_component_shape!`

## Supported Component Syntax

Components (`component(...)`):

- `input`
- `number_input`, `number_input(as = f64)`
- `phone_input`, `phone_input(country = <field>)`, `phone_input(region = "US")` — `phone` feature
- `checkbox`, `switch`
- `select`, `select(searchable)`, `select(partial)`
- `infinite_select`, `infinite_select(searchable, max_depth = 3)`
- `date_picker`, `date_picker(min = "2026-01-01", max = "2026-12-31")`,
  `date_picker(min = <expr>, max = <expr>)` (ISO literals or expressions)
- `file_picker`
- `textarea`, `textarea(min_rows = 2, max_rows = 6)`
- `radio`, `radio(horizontal)` (value-only; enum must derive `EnumIter` + `PartialEq` + `SelectItem` (and `Display`); consumer needs a direct `strum` dep)
- `slider`, `slider(min = 0, max = 100, step = 5)` (primitive numeric field types only; newtype/decimal unsupported)
- `custom(shape = my::Shape)`
- `custom(state = my::State)`
- `custom(shape = my::Shape, component = my::ui::Widget)`
- `custom(shape = my::Shape, wraps_in_option = false)`
- `custom(shape = my::Shape, value_binding)`
- custom introspection: `display_name = "..."`, `clearable`,
  `import = "..."` (repeatable), `render_hint = default | component_new |
  placeholder | wrapper`, `wrapper = <path>` (implies the `wrapper` hint
  when unset) — recorded as `CustomComponentBehaviour`
- `nested` — compose another `#[derive(GpuiForm)]` struct (milestone M3)
- `list(item = input)`, `list(item = <scalar kind>, add_label = "Add")` —
  editable `Vec<T>` (scalar kinds: `input`, `number_input`, `phone_input`,
  `checkbox`, `switch`, `select`, `infinite_select`, `date_picker`,
  `file_picker`, `textarea`, `radio`, `slider`)
- `list(item = nested)` — `Vec<ItemFormValueHolder>` with elementwise
  conversions; under `#[koruma(nested)]`, per-item errors via
  `<field>_item_errors(index)` / `<field>_failing_items()` (iterator of
  `(usize, &<Item>FormFieldErrors)` pairs) / typed-index `error_for`
- `list(item = custom(shape = my::Shape, component = my::Widget))` — custom items

Field attributes: `default = <expr>`, `skip`, `type = <form_type>`,
`from = <expr>`, `into = <expr>`, the layout/wizard hints
`section = "<str>"`, `label = "<str>"`, `description = "<str>"`,
`placeholder = "<str>"`, `width = full | half | third`, `step = "<str>"`,
`disabled`, `collapsible`, `columns = N` (`N >= 1`), `validate(async_fn = <path>)`,
`serde(...)` (whitelisted holder passthrough; `serde` feature required —
field: rename/split-rename/repeatable alias/default/skip*/skip_serializing_if/
with/*_with/bound (`getter` rejected); rejected: `flatten`/`transparent`/`crate`,
on `skip` fields, and without `component(...)`; patch mirrors wire keys
`rename`/`alias`, `skip*`, and field `bound`, and adapts `with`/`*_with`,
preserving `Some(None)` through JSON round-trips)
(metadata-only today: the path is recorded on `FieldVariant`, nothing
executes it yet — async wiring is a future phase),
`depends_on = <field>` (sibling dependency metadata, milestone M4), and
`required_if = <field>` (conditional requiredness, milestone M4 — desugars
to a generated koruma validator, so violations surface through
`error_for`/`issue_keys` with the shared `validation.required` key). Both
dependency attributes name a sibling field of the same struct
(existence-checked at derive time) and require a `component(...)` on the same
field.

Struct attributes: `empty`, `koruma`, `koruma(fluent)`, `submit` (bare
word; emits the `<Name>FormSubmission` tracker alias), and struct-level
`serde(rename_all = "...", deny_unknown_fields, bound = "...")` (lands on
the holder; patch mirrors `rename_all`/`deny_unknown_fields`/`bound`).

Layout hints are metadata-only: they attach a `gpui_form::schema::FieldLayout`
to each field for generators/prototyping to consume and do not change
generated form rendering. `label` defaults to the field name at consumption
time; `width` is a hint, not a layout engine (enum re-exported as
`gpui_form::LayoutWidth`). Wizard steps project without reordering via
`FormSchema::steps()` / `fields_for_step(step)` (and
`GpuiFormShape::step_names()` / `fields_for_step(step)`). Details:
<https://gpui-form.freeoxide.com/docs/components/> and
<https://gpui-form.freeoxide.com/docs/layout-hints/>.

## Component Selection

- Use `input` for text-like fields.
- Use `number_input` for numeric fields; `number_input(as = f64)` when the
  field editor should parse through a different numeric representation (`as`
  takes a bare numeric ident only — quoted/path forms are rejected).
- Use `checkbox` or `switch` for `bool` fields.
- Use `select` for a single enum-like choice; derive `SelectItem`.
  `select(searchable)` for searchable option sets, `select(partial)` for
  partial-selection semantics.
- Use `infinite_select` for nested/cascading enum trees; derive
  `InfiniteSelect`.
- Use `date_picker` for single-date editing, `file_picker` for native path
  selection.
- Use `custom(...)` when the app owns the state/widget contract.

For country-aware phone inputs, enable the `phone` feature and use the shared
helpers in `gpui_form::phone` instead of duplicating parser and
selected-country checks in every UI: `validate_phone_number`,
`validate_phone_number_for_country_label`,
`validate_optional_phone_number` / `validate_required_phone_number` (plus
`_for_country_label` variants), `validate_phone_number_for`,
`validate_phone_number_for_optional_country`, `parse_phone_country_code`,
`is_valid_phone_input_draft` (prefix-safe per-keystroke gate), and
the `PhoneCountry` trait (`country::Id` implements it directly; custom enums
implement `phone_country_id()` / `phone_country_label()` once — the generated
validators delegate through it). Entity layer: every `phone_input` form gates
typing/backspace through the draft filter. With koruma enabled on the struct,
all three forms (bare / `country = <field>` / `region = "US"`) enforce at the
value layer too (`validation.phone_number`; bare = global; required `String`
fields reject blank present values); without koruma there is no value-layer
phone validator. A flat `#[koruma(nested)]` cannot share a field with
`phone_input` or `required_if`. Details:
<https://gpui-form.freeoxide.com/docs/phone-input/>.

Text domains: pure slug/UUID helpers at `gpui_form::text`
(`is_valid_slug`, `validate_optional_slug`, `validate_required_slug`,
`is_valid_uuid`, `validate_optional_uuid`, `validate_required_uuid`) plus
`SlugValidation`/`UuidValidation` koruma validators behind the `koruma`
feature. Email/URL stay canonical koruma-collection attrs
(`EmailValidation`/`UrlValidation`, consumer features `email`/`url`).
These are on `master` only. Details:
<https://gpui-form.freeoxide.com/docs/validation/>.

## Generated Names

For a source struct named `UserProfile`, expect generated types named:

```rust
UserProfileFormFields
UserProfileFormComponents
UserProfileFormValueHolder
UserProfileFormPath
UserProfileFormState
UserProfileFormPatch
UserProfileFormFieldErrors   // koruma forms only
UserProfileFormSubmission    // #[gpui_form(submit)] only
UserProfileFormSchema        // milestone M5: schema export
```

Use the generated value holder for editable form data, defaults, and conversion
back into the original model. Use `UserProfileFormPath` (one same-named
constructor per non-skipped flat field, `<field>_root()` + `fn <field>(self)`
appenders for nested fields, `<field>_root()` + `fn <field>(index: usize)`
for list fields, plus `join` for cross-form composition,
`FIELD_NAMES`/`FIELD_COUNT`/`all_paths()`/`field_index()`/`path_for_index()`)
for typed field naming across validation, dirty tracking, focus, analytics,
and schema export. Segments are the typed `gpui_form::PathSegment` enum
(`Name(&'static str)` / `Index(usize)`) since milestone M3 — list-item
indices are stored typed, never formatted into strings. Use
`UserProfileFormState` for field-level state (touched tracking incl.
per-item/nested paths, per-field dirty, `patch()`, `reset_field(&path)`);
it composes `gpui_form::FormState` + `gpui_form::TouchedFields`
and leaves the holder plain data. Koruma forms also emit
`UserProfileFormFieldErrors` + `validate_fields()`/`error_for(&path)` for
path-keyed typed error access, and their facades gain the cached-validation
methods (`validate`/`validation`/`is_valid`/`invalidate_validation` plus
`validate_field(&path)`). Holder/facade list operations:
`add_<field>` / `remove_<field>` / `insert_<field>` / `move_<field>` /
`swap_<field>` / `<field>_items` (+ holder-only `<field>_items_mut`), with
facade ops remapping per-item touched paths. Milestone M3 adds:
`<field>_errors()` recursion accessors on nested fields
(re-key into the nested form's own error map), `<field>_element_error(index)`
on list fields with `each(...)` validators, `<field>_item_errors(index)` /
`<field>_failing_items()` (iterator of `(index, &item_errors)` pairs) on
`list(item = nested)` fields, and the
additive `index: Option<usize>` slot on `<Name>FormValueHolderConversionError`
(populated by fallible element conversion is still a remaining-work item).
`#[gpui_form(submit)]` adds `UserProfileFormSubmission`, an alias over
`gpui_form::SubmitTracker` keyed on the koruma error type (`BoxError`
without koruma). Milestone M5 adds `UserProfileFormSchema::schema()`, which
returns the owned, serializable `gpui_form::FormSchema` document (component
kinds and payloads, validation rules, layout hints, nested/list composition,
`depends_on`/`required_if` dependencies) — always emitted, no `inventory`
feature needed, and serde round-trips with no flag.

## Select Pattern

```rust
use gpui_form::SelectItem;
use strum::{Display, EnumIter};

#[derive(Clone, Debug, Default, Display, EnumIter, PartialEq, SelectItem)]
pub enum Country {
    #[default]
    UnitedStates,
    France,
}
```

Add `#[select_item(fluent)]` when the enum does not implement `Display`:
`title()` then resolves `<enum_snake>.<variant_snake>` through the app's
`rust-i18n` locales and falls back to the variant name on a miss.

## Infinite Select Pattern

```rust
use gpui_form::{GpuiForm, InfiniteSelect};
use strum::EnumIter;

#[derive(Clone, Debug, Default, EnumIter, InfiniteSelect, PartialEq)]
pub enum City {
    #[default]
    Paris,
    Lyon,
}

#[derive(Clone, Debug, EnumIter, InfiniteSelect, PartialEq)]
pub enum Country {
    France(City),
}

#[derive(Clone, Debug, Default, GpuiForm)]
pub struct LocationForm {
    #[gpui_form(component(infinite_select))]
    pub location: Country,
}
```

The enum tree must implement `PartialEq`. Helper state is available from
`gpui_form::infinite_select`. Runtime details (events, key paths, path
errors): <https://gpui-form.freeoxide.com/docs/infinite-select/>.

## Type Conversion Pattern

Use `type`, `from`, and `into` when the UI edits a different type than the
model stores — dates, paths, numeric newtypes, and other domain-specific
wrappers. Skeleton:

```rust
#[gpui_form(
    type = chrono::NaiveDate,
    from = to_form_date,
    into = to_model_timestamp,
    component(date_picker)
)]
pub birth_date: Option<Timestamp>,
```

Full examples: <https://gpui-form.freeoxide.com/docs/dates-and-files/> and
<https://gpui-form.freeoxide.com/docs/components/>.

## Custom Component Patterns

Two workflows: derive `CustomComponentState` directly on a state type
(`#[gpui_form_custom(new = ..., component = ...)]`, consumed via
`component(custom(state = ..., wraps_in_option = false))`), or declare a
reusable shape and consume it via `component(custom(shape = ...))`:

```rust
gpui_form::custom_component_shape!(
    pub EmailInputShape,
    state = gpui_kit::component::input::InputState,
    new = gpui_kit::component::input::InputState::new,
    component = gpui_kit::component::input::Input,
);
```

Value-bound custom widgets implement
`gpui_form::custom::CustomComponentValueAdapter<T>` on the shape and add
`value_binding`. Tooling introspection goes on the same `custom(...)` call:
`display_name`, `clearable`, repeatable `import = "..."`,
`render_hint = default|component_new|placeholder|wrapper`, `wrapper = <path>`;
shapes may also set the defaulted trait consts
`CustomComponentShape::{DISPLAY_NAME, CLEARABLE}`. Full examples:
<https://gpui-form.freeoxide.com/docs/custom-components/>.

## Form-State Persistence and Dirty Tracking Pattern

Enable the `serde` feature to make generated holders saveable/restorable and
to use `gpui_form::FormState` for dirty tracking. The feature adds
`Serialize` and `Deserialize` to the generated `...FormValueHolder` (and the
PATCH tri-state serde form of `<Name>FormPatch`). The holder always derives
`PartialEq`. `FormState` itself is available unconditionally; only
the holder serde derives need the feature. Scope: holder data only (no
runtime UI state), boolean-level dirty/diff on `FormState` itself, holders
with `#[gpui_form(skip)]` fields round-trip through serde but cannot fully
reconstruct the source struct, and there is no undo/redo. Per-field/struct
passthrough is `#[gpui_form(serde(...))]` (lands on the holder against the
holder field type; patch mirrors wire keys/`skip*`/struct+field `bound`,
adapts `with`/`*_with`, round-trips `Some(None)`, and `getter` is rejected;
`flatten` and serde-on-`skip` are compile errors; the `serde` feature is
required). For
field-level state — touched tracking (incl. per-item paths remapped by facade
list ops), `is_field_dirty(path)`, `changed_fields()`, `reset_field(&path)`,
koruma-facade `validate_field(&path)`, `patch()` — use the generated
`<Name>FormState` facade, which composes `FormState` +
`gpui_form::TouchedFields`; call `touch(&path)` from app-authored blur/change
handlers. Worked examples:
<https://gpui-form.freeoxide.com/docs/persistence/> and
<https://gpui-form.freeoxide.com/docs/form-state/>.

## Typed Field Paths Pattern

Every `#[derive(GpuiForm)]` form emits a `<Name>FormPath` newtype around the
shared headless primitive `gpui_form::FieldPath` (no feature flag, no GPUI, no
serde), so every consumer of a form (validation, dirty tracking, focus,
analytics, schema export) can refer to fields through ONE typed value instead
of ad-hoc strings. One constructor per non-skipped field, named identically to
the field; `#[gpui_form(skip)]` fields have no constructor. `Deref`/`AsRef`/
`into_path` reach the shared primitive, and the same type carries
`FIELD_NAMES`/`FIELD_COUNT`/`all_paths()`/`field_index()`/`path_for_index()`
for declaration-order iteration and dense index mapping. Milestone M3 added
typed composition: nested fields get `<field>_root()` plus a consuming
appender `fn <field>(self)`, list fields get `<field>_root()` plus
`fn <field>(index: usize)` with a typed index segment, and every form gets
`join` for cross-form composition — prefer these over hand-built paths.
`<Name>FormPath::new(&["a", "b"])` still works for names-only paths. Koruma
forms pair the paths with typed error access:
`holder.validate_fields()` → `errors.error_for(&path)` →
`field_error.issue_keys()` (`validation.*` keys; inner newtype/nested
failures report `validation.invalid`). Worked examples:
<https://gpui-form.freeoxide.com/docs/field-paths/> and
<https://gpui-form.freeoxide.com/docs/validation/>.

## Submit Lifecycle and Live Validation Pattern

Opt in per form, drive the futures yourself (the derive emits no
subscriptions), and keep the holder plain data:

```rust
#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(submit)]
pub struct Signup {
    #[gpui_form(component(input))]
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>::builder())]
    pub username: String,
}

// Live validity: refresh the cache from change handlers, read it in render.
let mut state = SignupFormState::new(SignupFormValueHolder::default());
state.validate();
let valid = state.is_valid();

// Submit: begin FIRST (every attempted submit counts), gate, drive,
// finish; success re-syncs the baseline.
let mut submission: SignupFormSubmission = gpui_form::SubmitTracker::new();
if submission.begin() {
    if !state.is_valid() {
        // Failed-validation attempts still count; finish with the typed
        // koruma error so last_error carries the field errors.
        submission.finish(state.current().validate());
    } else {
        let result = save(&state.current()).await;
        submission.finish(result.map(|_: ()| ()));
        if submission.is_submit_successful() {
            state.sync_baseline();
        }
    }
}
```

Behavior notes: `begin()` is the re-entry guard (false while in flight) and
the only thing that counts an attempt — call it before any validity gate,
because like react-hook-form's `submitCount` every attempted submit counts,
success or failure (pre-gating on `is_valid()` freezes the counter on
invalid forms); stale completions (after `reset()`,
or post-`abandon()`) are ignored via the generation guard; `set_error`/
`clear_error` inject server-side errors without rewriting terminal
verdicts. Async checks implement `gpui_form::AsyncFieldValidation<Holder>`
(one impl per form, `Ok(())` for unhandled fields); debounce and
latest-wins cancellation are app-owned. Worked example:
<https://gpui-form.freeoxide.com/docs/submit/>.

## Field Dependencies and Conditional Requiredness Pattern

Milestone M4: name sibling fields (never condition strings), and reset
dependents yourself from the parent's change handler.

```rust
#[derive(GpuiForm)]
pub struct Signup {
    #[gpui_form(component(select(searchable)))]
    pub country: Option<Country>,

    // Metadata: consumers read `depends_on` for reset-on-parent-change.
    #[gpui_form(component(select), depends_on = country)]
    pub state: Option<UsState>,

    #[gpui_form(component(switch))]
    pub subscribe: bool,

    // Enforced: desugars to a koruma validator on the holder field.
    #[gpui_form(component(input), required_if = subscribe)]
    pub email: Option<String>,
}

// Typed, path-addressable conditional failure — no display-only metadata.
let errors = holder.validate_fields();
let error = errors.error_for(&SignupFormPath::email()).unwrap();
assert_eq!(error.issue_keys(), vec!["validation.required"]);

// Reset-on-parent-change is app-authored ([D5]): clear holder AND widget.
// self.form.current_mut().state = None;
// state_select.update(cx, |s, cx| s.set_selected_index(None, window, cx));

// "Save only touched fields": filter the patch by the touched set (the
// patch tri-state already expresses cleared-vs-unchanged — plan decision
// D10; no separate partial-holder type).
let touched: HashSet<String> = state
    .touched_fields()
    .iter()
    .map(|path| path.to_string())
    .collect();
let mut patch = state.patch();
if !touched.contains("state") {
    patch.state = None;
}
```

Constraints: the `required_if` target's holder field stores `Option<T>`;
the controlling sibling holds `bool` (required when `true`), `Option<bool>`
(required when `Some(true)`), or another `Option<T>` (required when set); a
`required_if` field never also gets the synthetic unconditional
`RequiredValidation`. The pure predicate behind the desugaring is
`gpui_form::required_when`. Worked example:
<https://gpui-form.freeoxide.com/docs/dependencies/>.
