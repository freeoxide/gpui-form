---
title: "Infinite select"
lede: "Build a select whose options depend on the option picked above it, then read the typed change events, key paths, and labels from the runtime state."
group: "Fields"
order: 7
---

Use `component(infinite_select)` for a value that is picked one level at a time, such as a country and then a region. The runtime state owns a select for the root level and one for each child level.

## Declare the field

The field type implements `gpui_form::InfiniteSelect`, usually through a derive on the enum tree. A derived variant is a unit variant or holds one value, in a tuple or a named field.

Every enum in the tree implements `Clone`, `Default`, and `PartialEq`. The derive builds a variant's inner value with `Default::default()`, and the `gpui-kit` select compares selected values. `#[default]` works on unit variants only, so write `impl Default` when the default variant holds a value.

```rust title="The enum tree"
use gpui_form::InfiniteSelect;

#[derive(Clone, Debug, Default, InfiniteSelect, PartialEq)]
pub enum City {
    #[default]
    Paris,
    Lyon,
}

#[derive(Clone, Debug, InfiniteSelect, PartialEq)]
pub enum Country {
    France(City),
    #[tuple_enum(key = "uk")]
    UnitedKingdom,
}

impl Default for Country {
    fn default() -> Self {
        Self::France(City::default())
    }
}
```

```rust title="On the field"
#[gpui_form(component(infinite_select(searchable, max_depth = 3)))]
```

Without the facade, derive the same contract from `gpui-form-component` with its `derive` feature, or from `gpui-form-component-derive`. The macro uses `gpui_form` when your project depends on it, and the component crate otherwise, including a renamed dependency.

- `searchable` lets the user filter the options at each level.
- `max_depth = N` limits how many levels render. The value keeps the deeper default selections.
- `default = <expr>` seeds the initial value and the initial choices.

## Create the runtime state

Fields declared with `component(infinite_select)` are backed by `gpui_form::infinite_select::InfiniteSelectState`. It owns the root and child `SelectState`s, exposes level snapshots for rendering, and emits one typed change event.

```rust title="Create it and listen"
use gpui_form::infinite_select::{InfiniteSelectEvent, InfiniteSelectState};

let location = cx.new(|cx| {
    InfiniteSelectState::<Country>::new(Country::default(), window, cx)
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

## Read the change event

Each change emits `InfiniteSelectEvent<T>`. The event carries:

- `value()`, the rebuilt nested value.
- `path()`, the selected path as indices.
- `key_path()`, the selected path as stable keys.
- `previous_key_path()`, the key path before the change.
- `changed_depth()`, the level that changed.

## Render the levels

`form_fields()` returns the fields for every level. Use it instead of joining select handles with separate label lookups.

```rust title="Draw each level"
for field in location.read(cx).form_fields() {
    let _ = field;
}
```

## Labels, keys, and path errors

- Root option titles come from `variant_label()`, not the raw `variant_name()`.
- The derive uses the variant name as each option label and the enum name as each level label. It does no locale lookup.
- `variant_key()` is the variant name unless `#[tuple_enum(key = "...")]` overrides it, so a variant can be renamed without changing stored values. Keys must be unique within one enum.
- `selection_key_path()` and `build_from_key_path(...)` round-trip nested values without depending on enum order.
- `InfiniteSelectKeyPath` implements `Display`, `FromStr`, and serde string round trips. Use it for URLs and persisted config.
- `build_from_path(...)`, `build_from_key_path(...)`, `set_path(...)`, and `set_key_path(...)` return `InfiniteSelectPathError`. The error gives the failing depth and the invalid key or index segment.
- `set_selected_index_at_depth(...)` and `set_selected_key_at_depth(...)` update one level at a time. Use them for programmatic changes.

## Runtime helpers

These are in `gpui_form::infinite_select`, for forms you write by hand.

- `InfiniteSelectState::new(value, window, cx)`, or `new_with_options` with `InfiniteSelectStateOptions::default().searchable(true).max_depth(2)`. `SearchableInfiniteSelectState<T>` is the state type for a searchable tree.
- `value()`, `path()`, `key_path()`, and `set_value(...)` read and replace the selection.
- `levels()` returns one `InfiniteSelectLevel` per rendered level, with its depth, label, select entity, and selected index and key.
- `InfiniteSelectItem<T>` is the select item. `to_select_items::<T>()` builds the root items.
- `path_from_value(&value)` and `key_path_from_value(&value)` turn a value into paths, and the `build_from_*` functions turn them back.
- Parsing a key path from text fails with `InfiniteSelectKeyPathParseError`.
- The event also has `previous_value()`, `previous_path()`, and `into_value()`.
