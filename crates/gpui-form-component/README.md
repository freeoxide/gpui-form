# gpui-form-component

GPUI-facing runtime helpers for the `gpui-form` ecosystem.

Most applications should use [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md), which
re-exports this crate as `gpui_form::runtime`. Depend on this crate directly
when you want the runtime implementation layer without the facade.

## What It Provides

- `infinite_select`: runtime traits and helpers for cascading enum selects
- `date_picker`: localized runtime state and element wrapper for calendar date input
- `file_picker`: native GPUI path selection rendered with `gpui-kit` controls
- `custom`: the runtime contract for user-defined component state
- `i18n`: re-exports of the [`gpui-form-i18n`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-i18n/README.md)
  bridge (`init`, `change_locale`, `localize_message`, ...) that the facade
  exposes as `gpui_form::i18n`

## Infinite Select

Most applications derive `gpui_form::InfiniteSelect` through the facade and use
the runtime types from `gpui_form::runtime` or
`gpui_form::infinite_select`. This crate owns the runtime trait and state
helpers those derives target.

If you want the derive without the full facade, either enable this crate's
`derive` feature or pair it with
[`gpui-form-component-derive`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component-derive/README.md). The
proc macro resolves either `gpui-form` or `gpui-form-component`
automatically, so direct users do not need a dependency rename.

```rs
use gpui_form_component::InfiniteSelect;
use gpui_form_component::infinite_select::{InfiniteSelectPath, build_from_path};

#[derive(Clone, Debug, Default, InfiniteSelect, PartialEq)]
pub enum Country {
    #[default]
    USA(USAState),
    Canada(CanadaProvince),
    UK,
}
```

Useful runtime types:

- `InfiniteSelect`
- `InfiniteSelectItem<T>`
- `InfiniteSelectPath`
- `InfiniteSelectKeyPath`
- `InfiniteSelectKeyPathParseError`
- `InfiniteSelectPathError`
- `InfiniteSelectState<T>`
- `SearchableInfiniteSelectState<T>`
- `InfiniteSelectEvent<T>`
- `InfiniteSelectLevel<D>`
- `InfiniteSelectStateOptions`
- `to_select_items::<T>()`
- `path_from_value(&value)`
- `key_path_from_value(&value)`
- `build_from_path`
- `build_from_key_path`

Manual forms can subscribe to one runtime entity instead of rebuilding nested
child selects themselves:

```rs
use gpui_form::infinite_select::{InfiniteSelectEvent, InfiniteSelectState};

let location = cx.new(|cx| {
    InfiniteSelectState::new(Country::default(), window, cx)
});

cx.subscribe_in(
    &location,
    window,
    |_, _, event: &InfiniteSelectEvent<Country>, _, _| {
        let _value = event.value();
        let _path = event.path();
        let _key_path = event.key_path();
        let _previous_key_path = event.previous_key_path();
        let _changed_depth = event.changed_depth();
    },
);
```

Rendering code can iterate render-ready form fields directly:

```rs
for field in location.read(cx).form_fields() {
    let _ = field;
}
```

Derived `InfiniteSelect` enums expose:

- `PartialEq` compatibility with the backing `gpui-kit` select value
  comparison
- `variant_label()` for user-facing option titles
- `variant_key()` plus `selection_key_path()` for order-independent paths
- `#[tuple_enum(key = "...")]` when persisted keys should not mirror variant names
- `set_child_by_key(...)` / `set_child_by_key_path(...)` for programmatic updates
- `InfiniteSelectKeyPath` implements `Display`, `FromStr`, and serde string serialization
- `set_selected_index_at_depth(...)` / `set_selected_key_at_depth(...)` for incremental updates
- `build_from_path(...)`, `build_from_key_path(...)`, `set_path(...)`, and
  `set_key_path(...)` return `InfiniteSelectPathError` instead of failing
  silently

## Date Picker

This crate provides the localized runtime date-picker used by generated
`component(date_picker)` fields.
Its built-in empty placeholder and selected-date label resolve through
`rust-i18n` — locales ship for `en`, `fr-FR`, and `zh-CN` and follow the shared
locale managed through `gpui_form::i18n`; pass `DatePicker::placeholder(...)`
for custom copy.

```rs
use gpui_form::runtime::date_picker::{
    DateDisplayStyle,
    DatePicker,
    DatePickerEvent,
    DatePickerState,
    DateRangePicker,
    DateRangePickerEvent,
    DateRangePickerState,
};
```

Generated forms store `Entity<DatePickerState>`, render `DatePicker`, and
convert emitted `DatePickerEvent::Change` values with `parse_form_date`.

Selectable bounds are available three ways on both `DatePickerState` and
`DateRangePickerState` (0.11.0 builder names kept): consuming builders
`.min_date(date)` / `.max_date(date)`, getters `min_date_bound()` /
`max_date_bound()`, and runtime setters `set_min_date(date, cx)` /
`set_max_date(date, cx)` that store the bound, `cx.notify()`, and sync it
into the underlying `CalendarState` (`sync_bounds`): bound years expand the
calendar year range so they stay reachable in the year picker, `year_page`
is updated to the page containing the selected year, and a pending range
start that falls outside the newly tightened bounds is invalidated
(committed ranges are left unchanged).
Generated `component(date_picker(min = ..., max = ...))` fields chain the
builders automatically — ISO literals via the const helper
`civil_date(year, month, day) -> jiff::civil::Date`
(`gpui_form::runtime::date_picker::civil_date`), other expressions passed
through. Days outside the bounds render disabled and reject clicks; the
selected value is unconstrained.
The selected-date label and embedded calendar popover share the same display
locale: ICU4X formats month names, weekday headers, day/year labels, and the
locale-specific first day of the week.
Manual forms can use `DateRangePickerState`, `DateRangePicker`, and
`DateRangePickerEvent` when they need range selection over the same localized
calendar popover. Generated `component(date_picker)` fields remain single-date
fields.
Most application code should still go through
[`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) instead of depending on this crate
directly.

## File Picker

This crate provides a native path picker backed by the pinned GPUI API,
not a separate dialog crate.
Generated forms can use the same runtime with
`#[gpui_form(component(file_picker))]`.
The built-in placeholders, native-dialog prompts, browse label, dropped-dialog
error, and selected-count text resolve through `rust-i18n` — this crate ships
`locales/{en,fr-FR,zh-CN}.yml` and follows the shared locale managed through
`gpui_form::i18n`. Explicit builder values such as `placeholder(...)`,
`prompt(...)`, and `browse_label(...)` remain caller-provided text.

```rs
use gpui_form::runtime::file_picker::{
    FilePicker,
    FilePickerEvent,
    FilePickerState,
};

let picker = cx.new(|cx| FilePickerState::new(window, cx));

cx.subscribe_in(&picker, window, |_, _, event: &FilePickerEvent, _, _| {
    if let FilePickerEvent::Change(paths) = event {
        let _paths = paths;
    }
});

FilePicker::new(&picker)
    .placeholder("Choose a file")
    .prompt("Choose a file")
    .cleanable(true);
```

Use `FilePicker::directories()` or `FilePicker::files_or_directories()` when
the dialog should select directories instead of files. Multiple selection is
available through `FilePicker::multiple(true)`.

## Custom Components

`custom::CustomComponentShape` is the contract used by
`component(custom(...))`.

You can declare a reusable shape with the helper macro:

```rs
gpui_form::custom_component_shape!(
    pub EmailInputShape,
    state = gpui_kit::component::input::InputState,
    new = gpui_kit::component::input::InputState::new,
    component = gpui_kit::component::input::Input,
);
```

Or, through the facade derive, implement the same contract directly on a state
type:

```rs
#[derive(gpui_form::CustomComponentState)]
#[gpui_form_custom(
    new = crate::state::build,
    component = crate::ui::TagsInput
)]
pub struct TagsState;
```

For custom components that should participate in generated prototyping
subscriptions, implement `custom::CustomComponentValueAdapter<T>` for the same
shape and add `value_binding` to the `component(custom(...))` options. The
adapter seeds state from the current form value and maps component events to
`CustomComponentValueChange<T>`.

`CustomComponentShape` also carries two optional, defaulted introspection
consts — `const DISPLAY_NAME: Option<&'static str> = None` and
`const CLEARABLE: bool = false` (next to `COMPONENT_PATH`) — so a shape can
declare its display name / clearability once. Per-field recording for schema
and prototyping still goes through `component(custom(display_name = "...",
clearable, ...))`; see [Custom components](https://gpui-form.freeoxide.com/docs/custom-components/).

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for the public facade
- [`gpui-form-component-derive`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component-derive/README.md) when
  you want only the `InfiniteSelect` derive plus this runtime layer
- [`gpui-kit`](https://github.com/longbridge/gpui-kit) for the
  upstream date-picker widget and other base components
- [`gpui-form-schema`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-schema/README.md) for metadata and inventory
- [`gpui-form-prototyping-core`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-prototyping-core/README.md) for
  scaffold generation
