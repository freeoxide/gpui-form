# gpui-form-component Architecture

`gpui-form-component` is the GPUI runtime layer for the workspace.

It owns the runtime contracts and helper types that generated forms reference
once macro expansion is complete.

## Purpose

This crate exists for behavior that cannot live purely in proc-macro output or
schema metadata:

- localized date-picker runtime state
- native file-picker runtime state over GPUI path prompts
- cascading select runtime helpers for nested enums
- the runtime contract for custom component state

## Modules

- `src/lib.rs`: public module surface
- `src/custom.rs`: `CustomComponentShape` (incl. defaulted `DISPLAY_NAME` /
  `CLEARABLE` consts), `CustomComponentValueAdapter`, and
  `custom_component_shape!`
- `src/infinite_select.rs`: `InfiniteSelect`, `InfiniteSelectItem`,
  `InfiniteSelectPath`, `InfiniteSelectState`, and path reconstruction helpers
- `src/date_picker.rs`: runtime state and element wrapper for localized date
  editing
- `src/calendar.rs`: private calendar popover used by `date_picker`, with
  ICU4X-driven labels and locale-specific week layout
- `src/date_format.rs`: private ICU4X formatter cache keyed by
  `(fieldset kind, locale)`; the picker labels and the calendar grid share it
  so formatters rebuild only on a key miss instead of every render
- `src/file_picker.rs`: runtime state and element wrapper for native path
  selection with `gpui::PathPromptOptions`
- `src/i18n.rs`: crate-local `DatePickerText`/`FilePickerText` message enums
  plus re-exports of the `gpui-form-i18n` bridge; text resolves through
  `rust_i18n::t!` against this crate's `locales/{en,fr-FR,zh-CN}.yml`

## Subsystem Boundaries

### `custom`

`CustomComponentShape` is the contract targeted by
`component(custom(shape = ...))` and `component(custom(state = ...))`.

Responsibilities:

- define the state type that generated forms store in `FormFields`
- define how that state type is constructed
- optionally carry a UI component path for prototyping output
- optionally publish introspection defaults on the trait itself:
  `const DISPLAY_NAME: Option<&'static str> = None` and
  `const CLEARABLE: bool = false` (additive because defaulted; per-field
  `component(custom(display_name = ..., clearable, ...))` attrs are what the
  schema/codegen record into `CustomComponentBehaviour`)
- optionally implement `CustomComponentValueAdapter<T>` so generated
  prototyping code can seed state and map component events back into form values

### `infinite_select`

This subsystem provides the runtime half of `gpui_form::InfiniteSelect`.

Responsibilities:

- represent nested enum variant choices as selectable runtime items
- require `PartialEq` on `InfiniteSelect` values so the backing
  `gpui-kit` select can compare current and candidate selections
- track confirmed selection indices with `InfiniteSelectPath`
- track stable persisted selections with `InfiniteSelectKeyPath`
- serialize stable key paths to and from strings for persistence
- report invalid stored paths with `InfiniteSelectPathError`
- own the cascading root/child `SelectState`s through `InfiniteSelectState`
- reuse child `SelectState` entities at depths above the changed selection and
  rebuild only the changed level and the levels below it
- expose render-ready `InfiniteSelectLevel` views and
  `form_fields()` helpers for form code
- reconstruct nested enum values from stored paths
- emit `InfiniteSelectEvent<T>` with previous/current value state, both path
  forms, and the changed depth
- expose type/child labels for generated and prototyped UI

### `date_picker`

This subsystem wraps calendar behavior in a form-oriented API and owns a
private calendar popover so the date picker can use one ICU4X locale for both
the selected-date label and the calendar chrome.

Responsibilities:

- hold selected date state in `DatePickerState`
- hold selected manual date-range state in `DateRangePickerState`
- emit `DatePickerEvent::Change(Option<jiff::civil::Date>)`
- emit `DateRangePickerEvent::Change(Option<jiff::civil::Date>, Option<jiff::civil::Date>)`
- format display text with locale-aware ICU4X/Jiff formatting
- format calendar month names, weekday headers, day/year labels, and week-start
  layout with ICU4X locale data
- enforce optional selectable bounds: `DatePickerState`/`DateRangePickerState`
  `min_date`/`max_date` options flow into the calendar grid each render, where
  out-of-bounds days reuse the existing disabled machinery (muted paint, no
  click handler), so clicks outside the bounds cannot select. The 0.11.0
  consuming builders keep their names (`min_date(..)`/`max_date(..)`); the
  getters are `min_date_bound()`/`max_date_bound()` (the plain names clashed
  with the builders) and `set_min_date(date, cx)`/`set_max_date(date, cx)`
  update the stored bound + `cx.notify()`. Bounds *are* synced into
  `CalendarState` (`sync_bounds` stores `min_date`/`max_date` there):
  bound years expand the calendar year range so they are reachable in the
  year picker (`ensure_year_in_range` / `year_page_for` keep `year_page` on
  the page containing the selected year, including after `set_date`), and a
  pending range start (`Date::Range(Some(_), None)`) that falls outside
  newly-tightened bounds is invalidated there — `cx.notify()` alone would
  not retract it. A committed picker range is left unchanged
- expose `pub const fn civil_date(year: i16, month: i8, day: i8) -> JiffDate`
  (`jiff::civil::date` is const in jiff 1.x) so codegen can emit ISO date
  bounds as `::gpui_form::runtime::date_picker::civil_date(y, m, d)` without
  user crates depending on `jiff` directly
- serve those ICU4X formatters from the `date_format` cache so repeated
  renders and locale switches reuse built formatters and return identical
  output
- provide plain English fallback placeholder copy and let applications pass
  localized placeholder text explicitly
- keep generated code independent from `chrono` display formatting details

### `file_picker`

This subsystem wraps GPUI's native platform path prompt in a form-oriented API.

Responsibilities:

- hold selected path state in `FilePickerState`
- emit `FilePickerEvent::Change`, `Cancel`, and `Error`
- render the control with `gpui-kit` buttons, icons, theme tokens, and
  sizing helpers
- resolve built-in placeholders, prompts, button labels, selected-count text,
  and dropped-dialog errors through this crate's `rust-i18n` locales
  (`en`, `fr-FR`, `zh-CN`) and the shared locale from `gpui_form::i18n`
- use the workspace-pinned GPUI API instead of adding another native dialog
  dependency

## Data Flow

### Infinite select

1. `gpui-form-component-derive` generates an `InfiniteSelect` impl for a user
   enum, usually re-exported to application code through `gpui-form`.
1. `InfiniteSelectState<T>` constructs the master select, derives child selects,
   keeps both `InfiniteSelectPath` and `InfiniteSelectKeyPath` aligned with the
   current nested value, can snapshot the visible levels for rendering, and can
   emit ready-to-render form fields directly.
1. Generated or prototyped form code subscribes to
   `InfiniteSelectEvent<T>` and uses `form_fields()` / `snapshot()` instead of
   managing child-select rebuilds.
1. `build_from_path`, `build_from_key_path`, `path_from_value`, and
   `key_path_from_value` convert between concrete values and stored paths when
   callers need standalone conversion; invalid persisted paths return
   `InfiniteSelectPathError`, while string persistence can use
   `InfiniteSelectKeyPath`'s `Display` / `FromStr`.

### Custom components

1. Users either declare a shape with `custom_component_shape!` or derive
   `CustomComponentState`.
1. `GpuiForm` uses that shape to emit `FormFields` entity state and
   `FormComponents` constructors.
1. Schema/prototyping metadata can optionally carry a concrete UI component path
   for scaffold generation.
1. When the field opts into `value_binding`, prototyping code calls the
   shape-owned `CustomComponentValueAdapter<T>` hooks instead of inferring any
   domain-specific event semantics. Both hooks are required — a defaulted
   no-op `set_state_value` used to let `value_binding` opt-ins compile while
   silently dropping the form value, so the trait now demands an explicit
   implementation (empty body when a hook is intentionally inert).

### Date picker

1. Generated `component(date_picker)` fields store
   `Entity<DatePickerState>` in `FormFields`; `date_picker(min = ..., max = ...)`
   bounds chain `.min_date(...)`/`.max_date(...)` in the codegen constructor
   (ISO literals via `civil_date`, expressions verbatim).
1. Runtime date selection emits `DatePickerEvent::Change`.
1. Generated handler code converts the `jiff::civil::Date` into the holder field
   type with `parse_form_date` and any `type`/`into` conversion hooks.
1. Manual range-picking UI can store `Entity<DateRangePickerState>`, render
   `DateRangePicker`, and subscribe to `DateRangePickerEvent::Change`.

### File picker

1. Manual or custom form code stores `Entity<FilePickerState>`.
1. `FilePicker` renders a path display, clear action, and browse button.
1. Browse actions call `App::prompt_for_paths(PathPromptOptions)` and update the
   state asynchronously when the platform dialog returns.
1. Subscribers receive changed path lists, cancellation, or platform-dialog
   errors through `FilePickerEvent`.

### Built-in text

1. `src/i18n.rs` defines this crate's `DatePickerText`/`FilePickerText` message
   enums; each variant maps to a namespaced key (`date_picker.select_date`,
   `file_picker.browse`, `file_picker.paths_selected_one`, ...) and resolves it
   through `rust_i18n::t!`.
1. Locale resources live under `locales/{locale}.yml`; add new component text
   to all three locale files (`en`, `fr-FR`, `zh-CN`).
1. `rust_i18n::i18n!("locales", fallback = "en")` at the crate root embeds the
   YAML at compile time; a missed key falls back to a humanized form of the
   key.
1. The active locale is the one shared `rust-i18n` static managed through the
   `gpui-form-i18n` bridge (`init`, `change_locale`, re-exported as
   `gpui_form::i18n`), so these strings follow the same locale as `gpui-kit`
   widgets.
1. Caller-provided labels, prompts, placeholders, and event errors remain
   caller-owned text; story/demo-only text stays out of this runtime crate.

## Dependency Role

This crate should remain focused on runtime GPUI behavior.

It should not own:

- derive-time parsing rules
- inventory registration
- schema metadata definitions

Those belong in `gpui-form-codegen`, `gpui-form-derive`, and
`gpui-form-schema`.

## Coordination Rules

When adding a new component behavior that needs runtime state:

1. add the runtime helper in this crate
1. add parse-time support in `gpui-form-codegen`
1. add metadata in `gpui-form-schema`
1. update `gpui-form-prototyping-core` generator mapping
1. update the facade re-exports in `gpui-form` when the runtime surface should
   be public

## When To Update This Document

Update this file when:

- runtime responsibilities move between modules
- a new runtime helper module is added
- the custom component contract changes
- infinite-select or date-picker event/data flow changes
- story/demo ownership moves back into or out of this runtime crate
