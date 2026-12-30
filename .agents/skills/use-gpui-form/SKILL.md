---
name: use-gpui-form
description: "Use when Codex needs to build user-facing application forms with gpui-form, including adding #[derive(GpuiForm)] to app structs, choosing gpui_form component attributes, using generated form fields/components/value holders, wiring SelectItem or InfiniteSelect enums, and adding custom components."
---

# Use GPUI Form

## Scope Boundary

Treat this skill as a hosted public-usage guide for `gpui-form` consumers. Use
it only for user-facing application workflows: deriving forms on app models,
choosing component attributes, using generated form state, wiring select and
infinite-select enums, and adding app-owned custom components.

Do not use this skill as a contributor guide for `gpui-form` repository
internals. For build, test, format, lint, maintenance, release, or architecture
work, read the repository source, `AGENTS.md`, and the relevant crate
documentation directly.

## Documentation Sources

This skill describes `master`, and the docs pages mark what 0.11 does not have.

The docs pages are the canonical user documentation. Read them at
`https://gpui-form.freeoxide.com/docs/<page>/`, or in a checkout of the
repository under `web/src/content/docs/<page>.md`. They carry the install
snippets, component syntax and every feature. Link to a page instead of
transcribing it.

Pages: `introduction`, `installation`, `quick-start`, `components`,
`layout-hints`, `phone-input`, `infinite-select`, `dates-and-files`,
`custom-components`, `nested-and-lists`, `validation`, `form-state`,
`field-paths`, `submit`, `persistence`, `dependencies`, `localization`,
`schema-export`, `prototyping`, `examples`, `crates`.

- `references/api-map.md`: facade import map, component/attribute inventory,
  generated names, and the page for each pattern.
- `examples/README.md`: canonical index of runnable workspace examples.

## Core Workflow

1. Pick the app struct or enum that drives the form.
2. Check the app's `Cargo.toml` and form code for its `gpui-form` version and local patterns.
3. Depend on the facade crate (`installation`) and import from `gpui_form`.
4. Derive `GpuiForm` and give each field a `component(...)`, or mark it `skip`.
5. Build the view from the generated `<Name>FormFields`, `<Name>FormComponents`, `<Name>FormState`, and `<Name>FormPath` (`quick-start`).
6. Write the change handlers and rendering in the app.

## Component Selection

Options and type requirements are in `components`.

- Text: `input`, or `textarea` for several lines.
- Numbers: `number_input`, or `slider` for a range on a primitive numeric type.
- `bool`: `checkbox` or `switch`.
- One enum value: `select`, or `radio` for a visible group.
- Nested enum tree: `infinite_select` (`infinite-select`).
- Phone number: `phone_input` (`phone-input`).
- Date: `date_picker`. Path on disk: `file_picker` (`dates-and-files`).
- Your own widget and state: `custom` (`custom-components`).
- Another form struct: `nested`. A `Vec`: `list` (`nested-and-lists`).

## Features

- Conversion: use `type`, `from`, and `into` when the form edits a different type from the model. See `components`.
- Phone: enable `phone`, and implement `PhoneCountry` on your country enum when a field depends on it. See `phone-input`.
- Validation: add `#[koruma(...)]` rules for typed errors per field, including slug and UUID checks. See `validation`.
- Form state: use `<Name>FormState` for dirty and touched tracking, patches, and resets. See `form-state`.
- Typed paths: name fields with `<Name>FormPath` in place of strings. See `field-paths`.
- Submit: add `#[gpui_form(submit)]` for in-flight, attempt, and error tracking, and async field checks. See `submit`.
- Save and restore: enable `serde` to persist the value holder, with `serde(...)` to control its keys. See `persistence`.
- Field dependencies: `required_if` makes a field conditionally required, and `depends_on` records what to reset. See `dependencies`.
- Nested and lists: compose forms or edit repeated values, then route errors by path. See `nested-and-lists`.
- Localization: share one `rust-i18n` locale between your text and built-in widgets. See `localization`.
- Layout hints: record sections, labels, widths, and wizard steps for your renderer. See `layout-hints`.
- Schema export: call `<Name>FormSchema::schema()` for docs, fixtures, or tooling. See `schema-export`.
- Prototyping: enable `inventory` to scaffold form files. See `prototyping`.

## Pitfalls

- The derive wires no blur or change events, so the app writes values into the holder and calls `touch`.
- `checkbox`, `switch`, `radio`, `nested`, and `list` get no generated widget.
- Direct holder mutation, such as `current_mut().remove_tags(..)`, does not remap touched paths. Use the facade list methods.
- `validate(async_fn = ...)` is recorded as metadata and never run.
- `depends_on` resets nothing. Clear both the holder value and the widget in the parent's change handler.
- Layout hints change nothing in the generated form code.
- Without Koruma there is no value check on a `phone_input`, only the typing filter.
- Call `submission.begin()` before the validity check, or invalid attempts are not counted.
- Every enum in an `infinite_select` tree needs `Clone`, `Default`, and `PartialEq`, and `#[default]` fits unit variants only.
- `t!` is crate-local, so each crate that localizes needs its own `i18n!` call and locale files.
- A new project cannot resolve the koruma 0.9 crates that `gpui-form` depends on. Follow the warning in `installation` before debugging anything else.
- Koruma forms need `koruma` as a direct dependency.
