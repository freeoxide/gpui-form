---
title: Form state
lede: Track dirty, changed, and touched fields with the generated FormState facade, build typed patches, and pick a reset behavior.
group: "State and validation"
order: 12
---

Every `#[derive(GpuiForm)]` form generates a `<Name>FormState` facade. The facade wraps the core `FormState` for baseline and current values, and `TouchedFields` for touched tracking. The holder stays plain data, and all state lives on the facade.

## Basic usage

```rust title="Track one edit"
use gpui_form::GpuiForm;

#[derive(GpuiForm)]
pub struct Settings {
    #[gpui_form(component(input))]
    pub username: String,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,
}

let mut state = SettingsFormState::new(SettingsFormValueHolder::default());
assert!(!state.is_dirty());

state.current_mut().username = Some("ada".into());
state.touch(&SettingsFormPath::username());

assert!(state.is_field_dirty(&SettingsFormPath::username()));
assert_eq!(state.changed_fields(), vec![SettingsFormPath::username()]);

assert!(state.is_touched(&SettingsFormPath::username()));
assert_eq!(state.touched_fields(), vec![SettingsFormPath::username()]);

let patch = state.patch();
assert_eq!(patch.username, Some(Some("ada".to_string())));
assert!(patch.age.is_none());
patch.apply_to(&mut SettingsFormValueHolder::default());

state.reset_to_baseline();
assert!(!state.is_dirty() && !state.is_any_touched());
```

- `current_mut()` and `replace_current()` edit the current holder.
- `is_dirty()` is true when the current value differs from the baseline.
- `is_field_dirty()` and `changed_fields()` report value changes per field. `changed_fields()` lists fields in declaration order.
- `state_mut()` gives direct access to the core `FormState`. Edits made through it skip the touched set and the validation cache.

## Patches

`<Name>FormPatch` has one `Option<T>` slot per non-skipped field, where `T` is the holder's field type. The slots use a tri-state rule:

| Slot value          | Meaning                                                     |
| ------------------- | ----------------------------------------------------------- |
| `None`              | Unchanged. Leave the field out of the payload.              |
| `Some(None)`        | Cleared. Only option-backed fields can be cleared this way. |
| `Some(Some(value))` | Set to `value`.                                             |

`apply_to` replays a patch onto another holder, as in the sample above. `<Name>FormPatch::between(&from, &to)` builds a patch from two holders, and `is_empty()` and `changed_fields()` report what a patch holds.

With the `serde` feature on, the patch derives `Serialize` and `Deserialize`. Each field uses `skip_serializing_if = "Option::is_none"`. On the wire, an absent key means unchanged, `null` means cleared, and a value means set. The tri-state survives a JSON round trip.

To send only the fields the user touched and changed, filter the patch by the touched set. No extra generated type is needed. The example covers one field, so repeat the check for each one.

```rust title="Send touched changes only"
let touched: std::collections::HashSet<String> = state
    .touched_fields()
    .iter()
    .map(|path| path.to_string())
    .collect();
let mut patch = state.patch();
if !touched.contains("username") {
    patch.username = None;
}
```

## Touched fields

Touched state tracks whether the user has engaged with a field. It is independent of value changes. It is transient UI state and is never serialized.

Blur and change wiring stays in your app. Call `state.touch(&path)` from your component event handlers. The derive does not attach handlers.

### Without the derive

`TouchedFields` is the headless bitset behind the facade. Use `gpui_form::TouchedFields` for holders that do not derive `GpuiForm`. `new` takes the number of fields, and you pick an index for each one.

```rust title="Touched fields by index"
use gpui_form::TouchedFields;

let mut touched = TouchedFields::new(3);
touched.touch_index(1);
assert!(touched.is_touched_index(1));
assert_eq!(touched.touched_indices().collect::<Vec<_>>(), vec![1]);

touched.touch_index(99);
assert!(!touched.is_touched_index(99));
```

An index out of range does nothing. It also has `clear_index`, `clear_all`, `is_any_touched`, and `touched_count`.

> [!NOTE] On master, not in 0.11
> The path methods below ship in the next release. Track master to use them today.

Nested and list items have no index, so they are tracked by `FieldPath`, such as `contacts.1.email`:

- `touch_path(path)`, `is_touched_path(&path)`, `clear_path(&path)`, and `touched_paths()`, which iterates in sorted order.
- `clear_paths_with_prefix(field)` drops every path under one field.
- `on_list_insert(field, index)`, `on_list_remove(field, index)`, `on_list_move(field, from, to)`, and `on_list_swap(field, a, b)` move the item indices after you change a list yourself.

`is_any_touched()` and `clear_all()` cover both indices and paths.

## Reset behavior

The reset methods differ in which parts of the state they clear.

- `reset_to_baseline()` reverts the current value to the baseline and clears the touched set. Use it for a fresh form.
- `reset_to_baseline_keeping_touched()` reverts the current value and keeps the touched set. Use it for an undo-style revert.
- `sync_baseline()` makes the current value the new baseline and keeps the touched set. Call it after a successful save.

`replace_current()` also keeps the touched set.

## Per-field helpers

> [!NOTE] On master, not in 0.11
> `reset_field()` and `validate_field()` ship in the next release. Track master to use them today.

Two helpers round out the facade:

```rust title="Reset one field"
state.reset_field(&SettingsFormPath::username());
```

- `reset_field()` resets the whole root field named by the path's first segment to its baseline value, not to a declared `default = ...` expression. It also clears that field's touched state, including nested and item paths under it. Unknown paths do nothing.
- `validate_field(&path)` exists only on Koruma facades, so the `Settings` form above does not have it. Koruma validates the whole form, so this runs the full check, caches the result as `validate()` does, and returns the error for the one field.

On a Koruma form, such as `Signup` in [Validation](/docs/validation/), call it on the facade:

```rust title="Validate one field"
let err = state.validate_field(&SignupFormPath::username());
```

For validation, see [Validation](/docs/validation/). For saving and restoring state, see [Save and restore](/docs/persistence/).
