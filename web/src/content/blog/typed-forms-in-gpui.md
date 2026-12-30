---
title: "Typed forms for GPUI from ordinary Rust structs"
description: "How deriving GpuiForm generates form fields, state tracking, diff patches, and typed field paths without taking over your view."
date: "2026-12-21"
category: Architecture
tags: ["Rust", "GPUI", "Forms", "Macros"]
draft: false
---

Building a multi-field form in GPUI usually means writing the same plumbing for every screen: entity handles for each input, a mirror struct for dirty tracking, string keys for errors, and manual diffing before calling an API.

`gpui-form` moves that boilerplate into a derive macro while keeping rendering, layout, and save handlers in your own code.

## Start from a struct

Annotate each field with the GPUI component it maps to:

```rust title="The form struct"
#[derive(Clone, Debug, Default, GpuiForm)]
pub struct UserProfile {
    #[gpui_form(component(input))]
    pub username: Option<String>,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,

    #[gpui_form(component(select), default = Country::France)]
    pub country: Country,

    #[gpui_form(component(checkbox))]
    pub subscribe: bool,
}
```

The macro inspects the field types and attributes at compile time and generates companion types for state, field entities, patches, and typed paths.

## What the derive generates

For `UserProfile`, the derive emits:

- `UserProfileFormFields`: holds the live GPUI entities created for each input.
- `UserProfileFormState`: tracks the baseline snapshot, dirty status, and touched fields. It tracks validation errors only on forms that enable Koruma.
- `UserProfileFormPatch`: an optional-field diff struct containing only values changed since the last baseline sync.
- `UserProfileFormPath`: typed field paths, so touched tracking, reset, and error lookup never rely on raw strings.

Because state stays separate from rendering, you can test form transitions, baseline resets, and patch generation without spinning up a window.

## Save only what changed

When the user submits a form, ask the state for the changed fields instead of serializing the entire struct blindly:

```rust title="Save the patch"
if state.is_dirty() {
    let patch = state.patch();
    save_profile(patch);
    state.sync_baseline();
}
```

`state.changed_fields()` tells you which fields differ from the baseline, and `state.reset_to_baseline()` reverts edits in one call.

## You keep the view

`gpui-form` does not lock you into a rigid layout DSL. You decide where each field renders, which buttons appear in the footer, and how errors are displayed, while the derive handles entity wiring and state invariants underneath.

## Compatibility note

Until the next release, add `freeoxide-gpui-form` to a new workspace from the `master` branch on git, with `gpui-kit 1.0.0` and `gpui 0.3.0`. The 0.11.0 release does not resolve in a new project. The [Installation](/docs/installation/#tracking-master) page has the setup.
