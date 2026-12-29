---
title: "Infinite select"
lede: "Build a select whose options depend on the option picked above it, then read the typed change events, key paths, and labels from the runtime state."
group: "Fields"
order: 7
---

Use `component(infinite_select)` for a value that is picked one level at a time, such as a country and then a region. The runtime state owns a select for the root level and one for each child level.

## Declare the field

The field type implements `gpui_form::InfiniteSelect`, usually through a derive on the enum tree. The tree must also implement `PartialEq`, because the `gpui-kit` select compares selected values.

```rust title="On the field"
#[gpui_form(component(infinite_select(searchable, max_depth = 3)))]
```

Lower-level users can derive the same runtime contract from `gpui-form-component` or `gpui-form-component-derive`. The macro resolves whichever runtime crate your project depends on, including a renamed dependency.

- `searchable` lets the user filter the options at each level.
- `max_depth = N` sets the maximum depth of the tree.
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
- Generated labels fall back to variant names. Localize labels through your `rust-i18n` locales. See [Localization](/docs/localization/).
- `#[tuple_enum(key = "...")]` overrides the persisted key. Enum names can change without changing stored values.
- `selection_key_path()` and `build_from_key_path(...)` round-trip nested values without depending on enum order.
- `InfiniteSelectKeyPath` implements `Display`, `FromStr`, and serde string round trips. Use it for URLs and persisted config.
- `build_from_path(...)`, `build_from_key_path(...)`, `set_path(...)`, and `set_key_path(...)` return `InfiniteSelectPathError`. The error gives the failing depth and the invalid key or index segment.
- `set_selected_index_at_depth(...)` and `set_selected_key_at_depth(...)` update one level at a time. Use them for programmatic changes.
