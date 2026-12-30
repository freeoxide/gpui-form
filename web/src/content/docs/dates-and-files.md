---
title: Dates and files
lede: "Use file and date picker fields, set date bounds, and convert between a form type and a model type."
group: Fields
order: 8
---

Derived forms use attributes for the `file_picker` and `date_picker` fields. Manual code uses the `gpui_form::file_picker` and `gpui_form::date_picker` modules, also reachable as `gpui_form::runtime::file_picker` and `gpui_form::runtime::date_picker`.

## Field attributes

- `#[gpui_form(component(file_picker))]` renders a native path picker on a `PathBuf` field. Combine it with `type`, `from`, and `into` when the model stores a value derived from a path.
- `#[gpui_form(component(date_picker))]` renders a single-date picker.
- `#[gpui_form(component(date_picker(min = "2026-01-01", max = "2026-12-31")))]` sets fixed bounds. See Selectable bounds below.
- `#[gpui_form(component(date_picker(min = <expr>, max = <expr>)))]` sets bounds from an expression.

> [!NOTE] On master, not in 0.11
> The `min` and `max` date bounds ship in the next release. Track master to use them today.

Generated `date_picker` fields are single-date fields. Manual code can use `DateRangePicker` for ranges.

## File picker

### Manual picker

`FilePickerState` holds the selected paths and `FilePicker` renders them. The state emits `FilePickerEvent::Change` with the selected `Vec<PathBuf>`. It also emits `FilePickerEvent::Cancel` and `FilePickerEvent::Error`.

```rust title="Listen to the picker"
use gpui_form::file_picker::{FilePicker, FilePickerEvent, FilePickerState};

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

The picker uses GPUI's `PathPromptOptions` and renders with `gpui-kit` buttons, icons, sizing, and theme tokens. These builder methods set visible text and the clear action:

- `placeholder(...)` sets the empty-state text.
- `prompt(...)` sets the prompt text.
- `browse_label(...)` sets the browse button label.
- `cleanable(true)` shows a clear action when paths are selected.

The dialog selects one file by default. `directories()` selects directories, `files_or_directories()` selects either where the platform supports it, and `multiple(true)` allows several paths.

### Localization

The placeholder, prompt, browse label, dropped-dialog error, and selected-count text resolve through `rust-i18n`. The built-in text ships for `en`, `fr-FR`, and `zh-CN` and follows the locale managed through `gpui_form::i18n`. Text passed to the builder methods is used as given. See [Localization](/docs/localization/).

## Date picker

### Manual picker

`DatePickerState` holds one date and `DatePicker` renders it. It emits `DatePickerEvent::Change` with an `Option<jiff::civil::Date>`. For ranges, `DateRangePickerState` and `DateRangePicker` work the same way, and `DateRangePickerEvent::Change` carries the start and the end.

`gpui_form::date_picker::parse_form_date` converts a picked date into any type that implements `FromStr`. Both states take `display_style(DateDisplayStyle::Long)` to choose `Short`, `Medium` (the default), or `Long` labels.

### Converting types

Use `type`, `from`, and `into` when the model stores a different type from the date the form edits, such as a timestamp in the model and a calendar date in the form.

```rust title="The form struct"
#[derive(Clone, Debug, gpui_form::GpuiForm)]
pub struct User {
    #[gpui_form(
        type = chrono::NaiveDate,
        from = to_form_datetime,
        into = to_model_timestamp,
        component(date_picker)
    )]
    pub birth_date: Option<Timestamp>,
}
```

### Labels and locale

The empty placeholder and the selected-date label resolve through `rust-i18n` and follow the locale managed through `gpui_form::i18n`. Pass `DatePicker::placeholder(...)` for custom text.

The selected-date label and the calendar popover use ICU4X for localized month names, weekday headers, day and year labels, and week start days.

### Selectable bounds

> [!NOTE] On master, not in 0.11
> The `min` and `max` options on `component(date_picker(...))`, and the `set_min_date`, `set_max_date`, `min_date_bound`, and `max_date_bound` methods, ship in the next release. Track master to use them today.

Both picker states accept optional bounds. Days outside the bounds render disabled and reject clicks. The selected value is not checked against the bounds.

```rust title="On the field"
#[gpui_form(component(date_picker(min = "2026-01-01", max = "2026-12-31")))]
pub start: Option<chrono::NaiveDate>,

#[gpui_form(component(date_picker(min = earliest_allowed(), max = jiff::civil::date(2026, 12, 31))))]
pub end: Option<chrono::NaiveDate>,
```

The literal and expression forms follow these rules:

- ISO literals use the form `"YYYY-MM-DD"`. The derive validates them strictly, including leap years. It passes them to `.min_date(...)` and `.max_date(...)` through `gpui_form::runtime::date_picker::civil_date(y, m, d)`.
- When both bounds are literals, a `min` later than `max` is a compile error.
- Any other expression is passed through unchanged. It must evaluate to a `jiff::civil::Date`, and the builders also accept `Option<Date>`. An expression such as `jiff::civil::date(2026, 12, 31)` needs `jiff` as a direct dependency of your crate.

The bounds are recorded in the schema as `DatePickerBehaviour { min, max }`, using canonical strings.

At runtime, both states keep the `min_date` and `max_date` builder names from 0.11.0. They also have `min_date_bound()` and `max_date_bound()` getters and `set_min_date(date, cx)` and `set_max_date(date, cx)` setters. A setter updates the calendar popover, expands the year range so bound years can be reached, and invalidates a pending range start outside the new bounds. A range that is already complete stays as it is.

```rust title="Bounds at runtime"
use gpui_form::date_picker::{DatePickerState, DateRangePickerState};

let picker = cx.new(|cx| {
    DatePickerState::new(window, cx)
        .min_date(jiff::civil::date(2026, 1, 1))
        .max_date(jiff::civil::date(2026, 12, 31))
});

let range = cx.new(|cx| {
    DateRangePickerState::new(window, cx).max_date(jiff::civil::date(2026, 12, 31))
});
```
