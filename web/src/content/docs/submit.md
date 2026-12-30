---
title: Submit lifecycle
lede: Track submit attempts, in-flight state, and server errors with SubmitTracker, then drive your async save with SubmitAction.
group: "State and validation"
order: 14
---

Add `#[gpui_form(submit)]` to a form to get a headless submit tracker. Koruma forms also cache a validation result for `is_valid()`. Neither needs a Cargo feature or a new dependency, and the holder stays plain data in both cases.

## Live validity

Koruma forms cache the last validation result. `is_valid()` reads the cache during render, so Koruma does not run on every frame.

```rust title="Cached validity"
use gpui_form::GpuiForm;

#[derive(GpuiForm, koruma::Koruma)]
pub struct Signup {
    #[gpui_form(component(input))]
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>)]
    pub username: String,

    #[gpui_form(component(number_input))]
    #[koruma(koruma_collection::numeric::RangeValidation::<_>.min(18).max(120))]
    pub age: Option<u32>,
}

let mut state = SignupFormState::new(SignupFormValueHolder::default());
assert!(!state.is_valid());

state.validate();
assert!(state.validation().is_some());

state.current_mut().age = Some(42);
assert!(state.validation().is_none());
assert!(!state.is_valid());

state.current_mut().username = Some("ada".into());
assert!(state.is_valid());

let field_error = state.error_for(&SignupFormPath::age());
```

- `validate()` runs Koruma and caches the outcome. In the sample, the second `is_valid()` is still `false` because `username` is empty.
- A cached result is fresh only when the current holder equals the snapshot that was validated. Any edit makes the cache stale, including edits made through `state_mut()`.
- `current_mut()`, `replace_current()`, and both reset methods clear the cache up front. `sync_baseline()` does not, because validity depends only on the current value.
- `invalidate_validation()` clears the cache by hand.
- `is_valid()` returns the cached verdict when it is fresh. Otherwise it recomputes without caching, so it is safe to call from render code.
- `error_for()` validates and caches on a cache miss.
- The cache methods exist only on Koruma forms with non-generic structs. The `<Name>FormFieldErrors` map that the cache stores has the same limit.

### Cache without the derive

`ValidationCache<H, O>` is the standalone type behind the cache. Use it for holders that do not derive `GpuiForm`, with any outcome type. `H` must implement `PartialEq`.

```rust title="Cache an outcome"
use gpui_form::ValidationCache;

let mut cache: ValidationCache<String, bool> = ValidationCache::new();
cache.store("ada".to_string(), true);

assert_eq!(cache.get(&"ada".to_string()), Some(&true));
assert_eq!(cache.get(&"grace".to_string()), None);
assert_eq!(cache.stored(), Some(&true));

cache.invalidate();
assert_eq!(cache.stored(), None);
```

`get` returns the outcome only when the value equals the stored snapshot. `stored()` returns the last outcome without comparing, which matters for a holder with a NaN, because it never equals its own clone.

## Submit tracker

Add `#[gpui_form(submit)]` to get a per-form tracker alias, `<Name>FormSubmission`, over `gpui_form::SubmitTracker`.

The sample calls `begin()`, checks validity, runs your save, and calls `finish()`. An attempt that fails validation still counts, and finishing it with the Koruma error puts the field errors in `last_error()`. After a successful save, `sync_baseline()` makes the saved values the new baseline.

```rust title="Track a submit"
#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(submit)]
pub struct Signup {
    #[gpui_form(component(input))]
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>)]
    pub username: String,

    #[gpui_form(component(number_input))]
    #[koruma(koruma_collection::numeric::RangeValidation::<_>.min(18).max(120))]
    pub age: Option<u32>,
}

let mut submission: SignupFormSubmission = gpui_form::SubmitTracker::new();

if submission.begin() {
    if !state.is_valid() {
        submission.finish(state.current().validate());
    } else {
        let result = my_save(&state.current()).await;
        submission.finish(result.map(|_: Saved| ()));
        if submission.is_submit_successful() {
            state.sync_baseline();
        }
    }
}
```

### Attempts and in-flight state

- `begin()` returns `false` while a submit is in flight, which blocks double clicks. A successful `begin()` counts an attempt in `submit_count()`.
- Call `begin()` before any validity check, so every attempt counts. Gating on `is_valid()` first would leave invalid attempts out of the count.
- `is_submitting()` is true while an attempt is in flight. `can_submit()` is true when none is in flight.
- `is_submitted()` is true once an attempt has finished. `is_submit_successful()` reports whether the last finished attempt succeeded.

### Outcomes and errors

- `finish(Err(e))` stores the error in `last_error()`.
- `finish(Ok(()))` clears the error and sets `is_submit_successful()`.
- A `finish` that arrives after `reset()`, or when no attempt is in flight, changes nothing. A slow save cannot write its result into a tracker that has moved on.
- `set_error` and `clear_error` inject a server error by hand, without changing `is_submit_successful()`. `take_last_error()` returns the error once, for one-shot banners.
- `abandon()` ends an in-flight attempt with no outcome. A late `finish` for that attempt is ignored. `reset()` clears all submit state, including the count.

On Koruma forms, the error type is `<<Name>FormValueHolder as koruma::ValidateExt>::Error`. A failed validate-then-submit therefore carries the typed field errors. `take_last_error()` hands the error over, and `<Name>FormFieldErrors::from_koruma_errors(error)` converts it for rendering with the same `validation.*` keys. To keep the converted errors on screen, declare the tracker as `SubmitTracker<<Name>FormFieldErrors>` and convert before `finish()`. Without Koruma, and on generic structs, the error type is `gpui_form::submit::BoxError`.

## Drive the submit

`SubmitTracker::new()` and `SubmitAction<H>` also work with holders that do not derive `GpuiForm`.

The derive emits no subscriptions, so your app starts the save. Wrap `begin()`, your future, and `finish()` in `cx.spawn` or your own runtime.

`SubmitAction<H>` is the trait for that shape. It needs no executor:

```rust title="The submit action"
use gpui_form::SubmitAction;

struct SaveSignup;
impl SubmitAction<SignupFormValueHolder> for SaveSignup {
    type Output = ();
    type Error = <SignupFormValueHolder as koruma::ValidateExt>::Error;

    async fn submit(&mut self, holder: &SignupFormValueHolder)
        -> Result<(), Self::Error>
    {
        match holder.validate() { Ok(()) => save(holder).await, Err(e) => Err(e) }
    }
}
```

## Async field validation

`AsyncFieldValidation<H>` is the trait for checks such as "is this username taken?". It is keyed by `FieldPath`, needs no executor, and has no `Send` bound. Return `Ok(())` for fields you do not handle.

```rust title="The async check"
use gpui_form::{AsyncFieldValidation, FieldPath, PathSegment};

struct UsernameTaken;
impl AsyncFieldValidation<SignupFormValueHolder> for UsernameTaken {
    type Error = &'static str;

    async fn validate_field(&self, holder: &SignupFormValueHolder, field: &FieldPath)
        -> Result<(), Self::Error>
    {
        if field.segments() != [PathSegment::Name("username")] { return Ok(()); }
        match holder.username.as_deref() {
            Some(name) if is_taken(name).await => Err("username taken"),
            _ => Ok(()),
        }
    }
}
```

- Your app handles debouncing, latest-wins cancellation, and merging async results into the sync error map. The trait does not.
- `#[gpui_form(validate(async_fn = my_check), component(input))]` parses and records the validator path as field metadata (`FieldVariant::async_validator`). Nothing runs it yet.
- The [forms-demo](https://github.com/freeoxide/gpui-form/blob/master/examples/forms-demo) example drives the trait by hand, spawning one task per edit and guarding results with a generation counter.

For the save and reset behavior this lifecycle depends on, see [Form state](/docs/form-state/).
