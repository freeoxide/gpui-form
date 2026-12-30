---
title: Typed field paths
lede: Use the generated FormPath type to name fields in validation, dirty tracking, and schema export without raw strings.
group: State and validation
order: 13
---

Every `#[derive(GpuiForm)]` form also emits a `<Name>FormPath` type. It wraps the shared `gpui_form::FieldPath` in a typed newtype. Validation, dirty tracking, and schema export can then refer to fields through one typed value.

```rust title="A form and its paths"
use gpui_form::{FieldPath, GpuiForm};

#[derive(GpuiForm)]
pub struct Settings {
    #[gpui_form(component(input))]
    pub username: String,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,

    #[gpui_form(skip)]
    pub internal_id: u32,
}

let username = SettingsFormPath::username();
let age = SettingsFormPath::age();
assert_eq!(username.to_string(), "username");
assert_ne!(username, age);

fn records(path: &FieldPath) -> &[gpui_form::PathSegment] {
    path.segments()
}
assert_eq!(
    records(username.as_ref()),
    &[gpui_form::PathSegment::Name("username")]
);

assert_eq!(SettingsFormPath::FIELD_NAMES, &["username", "age"]);
assert_eq!(SettingsFormPath::FIELD_COUNT, 2);
assert_eq!(SettingsFormPath::all_paths().count(), 2);
assert_eq!(username.field_index(), Some(0));
assert_eq!(SettingsFormPath::path_for_index(0).as_ref(), Some(&username));
```

`Deref`, `AsRef`, and `into_path()` all reach the shared `FieldPath`, so any code that takes a `&FieldPath` also accepts the typed path, as `records` does here. The last five assertions read the declaration-order table and index lookups.

## Constructors

- Each field that is not skipped has one constructor with the same name as the field. `SettingsFormPath::username()` names the `username` field.
- A nested field gets `<field>_root()`. A consuming method `<field>(self)` appends a child field to that path.
- A list field gets `<field>_root()` and `<field>(index: usize)`. The second one carries a typed index segment.
- Every form has `join`, which composes a path from one form with a path from another. `UserFormPath::address_root().join(&AddressFormPath::city())` names `address.city`.
- `SettingsFormPath::new(&["a", "b"])` builds a names-only path by hand.
- A `#[gpui_form(skip)]` field has no constructor. It is also missing from the holder, `FIELD_NAMES`, `all_paths()`, and `field_index()`.

## Declaration order and index lookups

`FIELD_NAMES` and `FIELD_COUNT` list the non-skipped fields in declaration order. `all_paths()` yields a path for each of them. Field-level state, such as touched flags, dirty flags, and errors, uses the dense index that `field_index()` returns.

`field_index()` maps only single-segment root paths that name a real field. Flat constructors and `_root()` constructors return an index. Hand-built multi-segment paths and list-item paths return `None`, because they have no dense index. The facade records per-item and nested touched paths separately. See [Nested forms and lists](/docs/nested-and-lists/).

> [!NOTE] On master, not in 0.11
> Per-item touched tracking ships in the next release. Track master to use it today.

## Segments

A path is a list of segments. Each segment is a `PathSegment`, which is either `Name(&'static str)` or `Index(usize)`. Indices are stored as numbers, never formatted into a string, so `tags.2` is one `FieldPath` with a `PathSegment::Index(2)` segment.

`FieldPath` and `PathSegment` are available from `gpui_form` (`gpui_form::{FieldPath, PathSegment}`), or from `gpui-form-core` directly.

## Shared with the core crates

- `FieldPath` is a headless type. It has no GPUI dependency, no `serde` dependency, and no feature flag.
- You can use it without a derived form. `FieldPath::new(&["address", "city"])` builds a names-only path, and `from_segments`, `push_name`, `push_index`, and `join` build longer ones.
- `Display` joins segments with `.`. Equality and hashing compare the segments, and paths sort with names before indices.
- Field-level validation, field-level diffs on `<Name>FormState`, and `error_for` all accept it.
