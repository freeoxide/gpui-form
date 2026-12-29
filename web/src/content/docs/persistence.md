---
title: Save and restore
lede: "Save a generated form's data with serde, restore it into a fresh state, and check whether the user has changed it since the last save."
group: State and validation
order: 15
---

Generated forms can save and restore their data, and they can tell whether the user has edited them. Dirty tracking works on default features. Saving and restoring need the `serde` feature.

## Enable serde

Turn on the feature in your `Cargo.toml`:

```toml title="Cargo.toml"
freeoxide-gpui-form = { version = "0.11", features = ["serde"] }
```

With the feature on, `#[derive(GpuiForm)]` adds `Serialize` and `Deserialize` to the generated `<Name>FormValueHolder`. The holder round-trips through any serde format.

The holder always derives `PartialEq` but not `Eq`, because some field types, such as `number_input(as = f64)`, are not `Eq`. That is why dirty tracking works without the feature.

## Save, restore, and check for changes

The example uses `serde_json`, so your crate needs `serde` with the `derive` feature and `serde_json` as dependencies.

```rust title="Save and restore"
use gpui_form::{FormState, GpuiForm};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, GpuiForm, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    #[gpui_form(component(input))]
    pub username: Option<String>,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,
}

// Save: serialize the live holder.
let holder = SettingsFormValueHolder::default();
let json = serde_json::to_string(&holder).expect("serialize");

// Restore: deserialize into a fresh FormState.
let restored: SettingsFormValueHolder =
    serde_json::from_str(&json).expect("deserialize");
let mut state = FormState::new(restored);
assert!(!state.is_dirty());

// Edit, then ask whether the user changed anything.
state.current_mut().username = Some("ada".into());
assert!(state.is_dirty());

// Reset to discard edits, or sync after a save to mark clean.
state.reset_to_baseline();
assert!(!state.is_dirty());
```

## Dirty tracking

`FormState` is available as `gpui_form::FormState`, or from `gpui-form-core` directly, with or without the `serde` feature. It has no GPUI dependency. It keeps a baseline and a current holder. `FormState::new` copies the holder you pass in to both.

- `is_dirty()` is true when the current holder differs from the baseline.
- `reset_to_baseline()` replaces the current holder with a copy of the baseline.
- `sync_baseline()` copies the current holder into the baseline. Call it after a successful save.
- `diff_against(&other)` is true when the current holder differs from `other`.
- `current()`, `current_mut()`, and `baseline()` read or edit the holder.
- `replace_current(holder)` replaces the current holder. `into_current()` takes it out.

## Field-level changes

Every form also generates a `<Name>FormState` type. It wraps the holder state and tracks changes per field. Its methods include:

- `is_field_dirty(&field)` reports whether one field changed. Pass a typed path. See [Typed field paths](/docs/field-paths/).
- `changed_fields()` lists the fields that changed.
- `patch()` returns a `<Name>FormPatch` with the changes.
- `reset_to_baseline()` also clears touched state. `reset_to_baseline_keeping_touched()` keeps it.
- `sync_baseline()` keeps touched state.

`<Name>FormPatch` has one `Option` slot for each field that is not skipped. `None` means the field is unchanged. `Some(None)` means it was cleared. `Some(Some(value))` means it was set. With the `serde` feature the patch serializes the same way, so you can send only the changed fields.

## Limits

- Only the holder's data is saved. Runtime component state such as open menus, scroll positions, and `InfiniteSelectState` snapshots is not saved.
- `is_dirty()` and `diff_against()` tell you whether anything changed. Use `<Name>FormState` to find which fields changed.
- A holder with `#[gpui_form(skip)]` fields round-trips through serde on its own. It cannot rebuild the source struct with `into_original`, because skipped values are not stored on the holder.
- There is no undo or redo.

> [!NOTE] On master, not in 0.11
> The lint allowance on `into_original` ships in the next release. Track master to use it today.

The generated `into_original` takes one argument for each skipped field, and carries an allowance for `clippy::too_many_arguments`. A form with seven or more skipped fields does not warn in your crate.

## Serde attributes

> [!NOTE] On master, not in 0.11
> Serde passthrough ships in the next release. Track master to use it today.

With the `serde` feature on, `#[gpui_form(serde(...))]` passes allowed serde attributes to the generated holder. The source struct keeps its own serde derives unchanged.

`serde(...)` without the `serde` feature is a compile error that names the feature. It is rejected on `#[gpui_form(skip)]` fields and on fields without `component(...)`.

```rust title="The form struct"
use gpui_form::GpuiForm;

#[derive(Clone, Debug, Default, GpuiForm, serde::Serialize, serde::Deserialize)]
#[gpui_form(serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Settings {
    #[gpui_form(component(input), serde(rename = "displayName", alias = "name"))]
    pub display_name: Option<String>,

    #[gpui_form(component(input), serde(rename(serialize = "city", deserialize = "town")))]
    pub city: Option<String>,

    #[gpui_form(component(input), serde(default, skip_serializing_if = "Option::is_none"))]
    pub nickname: Option<String>,
}
```

### Field keys

On a component field, these keys are accepted:

- `rename = "..."`, or split `rename(serialize = "...", deserialize = "...")`
- `alias = "..."`, repeatable
- `default`, or `default = "fn_path"`
- `skip`, `skip_serializing`, `skip_deserializing`
- `skip_serializing_if = "path"`
- `with = "module"`, `serialize_with = "path"`, `deserialize_with = "path"`
- `bound = "..."`, or `bound(...)`

### Struct keys

On the struct, these keys are accepted: `rename_all = "..."`, or split `rename_all(serialize = "...", deserialize = "...")`, `deny_unknown_fields`, and `bound` (`bound = "..."` or `bound(...)`).

### Holder scope

Keys land on the holder field or struct. The paths are checked against the holder field type, which is `Option<T>` when the field is wrapped, not the source type.

- `default = "fn"` must return the holder type.
- `skip_serializing_if = "Option::is_none"` is only correct on a wrapped holder field.
- `getter` is rejected. Serde only allows it with `remote`, which is not supported here.
- `with`, `serialize_with`, and `deserialize_with` take the holder field type. The derive adapts them onto the patch type, so they can name holder types that do not derive serde.

### Patch mirroring

`<Name>FormPatch` mirrors the wire names: field `rename` and `alias`, field `skip`, `skip_serializing`, and `skip_deserializing`, struct `rename_all` (including the split form) and `deny_unknown_fields`, and `bound`. A field `bound` is mirrored when the field uses a custom `with` adapter, or when the bound mentions a generic parameter of the form. The derive also generates the deserialize bound that a generic wrapped field needs.

The patch keeps its own `skip_serializing_if = "Option::is_none"` and `default`, and a generated deserialize helper for the double `Option`. A cleared value (`null`) therefore stays distinct from an absent key after a JSON round-trip.

`default` and your own `skip_serializing_if` apply to the holder only. On the patch they would test the outer `Option` slot, not your value, and the patch's `default` means "absent is unchanged".

Your `with` and `*_with` functions are adapted for the patch. The generated adapters unwrap the outer `Option` before they call your function, and wrap the result on deserialize. The holder and the patch use the same wire format.

### Rejected keys

These keys are compile errors: `flatten`, `transparent`, `crate`, and field-level struct controls such as `rename_all`. Other keys outside the allowed list are rejected too, because they would change the holder shape that the derive owns.
