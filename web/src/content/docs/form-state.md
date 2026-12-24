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
state.touch(&SettingsFormPath::username());          // from a blur/change handler

// Per-field dirty + changed fields, in declaration order.
assert!(state.is_field_dirty(&SettingsFormPath::username()));
assert_eq!(state.changed_fields(), vec![SettingsFormPath::username()]);

// Touched tracking is independent of value deltas.
assert!(state.is_touched(&SettingsFormPath::username()));
assert_eq!(state.touched_fields(), vec![SettingsFormPath::username()]);

// Typed patch: one Option<holder-field-type> slot per non-skipped field
// (Some(None) = "changed to cleared" for option-backed fields).
let patch = state.patch();
assert_eq!(patch.username, Some(Some("ada".to_string())));
assert!(patch.age.is_none());
patch.apply_to(&mut SettingsFormValueHolder::default()); // replay the diff

// Reset semantics: default reset is a fresh canvas (values + touched clear);
// the keeping-touched variant is an undo-style revert; a save via
// sync_baseline() never un-visits fields.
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

With the `serde` feature on, the patch derives `Serialize` and `Deserialize`. Each field uses `skip_serializing_if = "Option::is_none"`. On the wire, an absent key means unchanged, `null` means cleared, and a value means set. The tri-state survives a JSON round trip.

To send only the fields the user touched and changed, filter the patch by the touched set. No extra generated type is needed. The example covers one field, so repeat the check for each one.

```rust title="Send touched changes only"
// Only send what the user actually touched AND changed.
let touched: std::collections::HashSet<String> = state
    .touched_fields()
    .iter()
    .map(|path| path.to_string())
    .collect();
let mut patch = state.patch();
if !touched.contains("username") {
    patch.username = None; // unchanged: leave the slot out of the payload
}
```

## Touched fields

Touched state tracks whether the user has engaged with a field. It is independent of value changes. It is transient UI state and is never serialized.

Blur and change wiring stays in your app. Call `state.touch(&path)` from your component event handlers. The derive does not attach handlers.

`TouchedFields` is the headless bitset behind the facade. Use `gpui_form::TouchedFields` for holders that do not derive `GpuiForm`.

## Reset behavior

The reset methods differ in which parts of the state they clear.

| Method                                | Current value            | Touched set |
| ------------------------------------- | ------------------------ | ----------- |
| `reset_to_baseline()`                 | Reverted to the baseline | Cleared     |
| `reset_to_baseline_keeping_touched()` | Reverted to the baseline | Kept        |
| `sync_baseline()`                     | Becomes the new baseline | Kept        |

Use `reset_to_baseline()` for a fresh form. Use `reset_to_baseline_keeping_touched()` for an undo-style revert. Call `sync_baseline()` after a successful save. `replace_current()` also keeps the touched set.

## Per-field helpers

> [!NOTE] On master, not in 0.11
> `reset_field()` and `validate_field()` ship in the next release. Track master to use them today.

Two helpers round out the facade:

```rust title="Reset one field"
// Reset ONE field to its baseline value and clear its touched state
// (root index plus any nested/item paths under it). Unknown paths are a no-op.
// reset_field(&path) resets the entire root field named by the path's first segment.
// It resets to the baseline. It does not reset to a declared default = ... expression.
state.reset_field(&SettingsFormPath::username());
```

- `reset_field()` resets the root field named by the path's first segment. Unknown paths do nothing.
- `validate_field(&path)` exists only on Koruma facades, so the `Settings` form above does not have it. Koruma validates the whole form, so this runs the full check, caches the result as `validate()` does, and returns the error for the one field.

For validation, see [Validation](/docs/validation/). For saving and restoring state, see [Save and restore](/docs/persistence/).
