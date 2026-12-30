# AGENTS.md

This is the working guide for contributors and coding agents in the
`gpui-form` workspace.

Use it to decide:

1. where documentation belongs,
2. whether a crate or surface is user-facing, public integration, or internal,
3. which related docs, examples, and skills must change together,
4. which validation command should run before handoff.

For most application code, start with `crates/gpui-form`.

Reach for `crates/gpui-form-prototyping-core` when you want to generate GPUI
scaffolding from `GpuiFormShape` inventory data instead of wiring forms by hand.

## Project Summary

`gpui-form` is a Rust form-generation ecosystem built on top of `gpui` and
`gpui-kit`, centered on `#[derive(GpuiForm)]`.

Its priorities are:

1. **Type safety**: generate strongly typed form state, metadata, and helper APIs at compile time.
2. **Ergonomics**: keep `#[derive(GpuiForm)]` and related attributes concise enough for normal application structs.
3. **Developer experience**: support inventory-driven prototyping, custom components, and layered crates that can be used directly when needed.

## Repository Lineage

This workspace follows a totally different path from the original
`gpui-form` project. The remotes are not interchangeable:

- `origin` — `freeoxide/gpui-form`. Canonical remote. The default branch
  is `master` (there is no `main`). Base all work, PRs, and merged checks
  on `origin/master`.
- `fork` — `hmziqagent/gpui-form`. Personal fork used to open PRs into
  `origin`.
- `upstream` — `stayhydated/gpui-form`, the original project. The two
  histories diverged in August 2026 (common ancestor `30a6995`) and have
  been developed independently since; `upstream/master` is neither a base
  nor a target, and syncing from it is not possible.

Never take actions against the `upstream` path: do not merge, rebase, or
cherry-pick `upstream` into this workspace, do not push to `upstream`, and
do not open PRs targeting `upstream`. Fetching `upstream` for read-only
comparison is fine; integrating it is not. When checking whether a branch
is merged, check against `origin/master` — never against `upstream/master`
or a nonexistent `main`.

## Quick Decision Flow

Before editing, classify the change:

1. **Find the surface in the workspace map.** Use its audience label to decide
   how much public explanation the change needs.
2. **Place documentation by content, not by crate audience.** User
   documentation belongs in `web/src/content/docs`. Internal design belongs in
   the matching `docs/ARCHITECTURE.md`.
3. **Sync public workflow changes.** If derive attributes, supported component
   behavior, Koruma validation wiring, runtime re-exports, custom components,
   prototyping output, or recommended usage changes, update the relevant docs
   page, example, architecture note, and `.agents/skills/*` guidance in the
   same change when applicable.
4. **Validate narrowly.** Run the smallest command that proves the edited
   behavior or documentation surface is still sound.

## Audience Labels

These labels describe the crate or surface itself, not the documentation file
being edited:

- **User-facing**: normal entry points for application developers.
- **Public integration**: public crates meant for extensions, lower-level runtime access, tooling, or deeper customization. These are usually not the default starting point.
- **Internal**: workspace plumbing, parse-time and token-generation internals, examples, and maintenance surfaces.

## Documentation Placement

### User-Facing Documentation

The docs pages in `web/src/content/docs` are the canonical user
documentation, published at `https://gpui-form.freeoxide.com/docs/<page>/`.
Every user-facing fact, option, caveat and example belongs there. Mark anything
under `[Unreleased]` in `CHANGELOG.md` as master only, the way the pages do.

The other user-facing surfaces stay short and point at those pages:

- The root `README.md` is the entry point: quick start, compatibility, feature
  flags, and links. Do not add feature reference to it.
- Crate `README.md` files under `crates/` say who the crate is for, what it
  does, and what most users should use instead. They are shown on crates.io, so
  their links must be absolute URLs.
- `crates/gpui-form/README.md` is a stub: crate identity, compatibility table,
  feature list, install snippet, and links.
- `examples/README.md` lists the example crates and how to run them. What each
  one covers belongs in the `examples` docs page.

Prefer Rust snippets over prose when showing behavior.

### Internal Documentation

Use the relevant `docs/ARCHITECTURE.md` file for internal documentation, such
as the crate-level paths listed in the workspace map.

Keep these topics there, not in docs pages or READMEs:

- implementation details,
- macro expansion and parse-time behavior,
- subsystem boundaries,
- data flow between facade, derive, runtime, schema, and prototyping layers,
- design rationale,
- internal relationships.

### Skill Guidance

`.agents/skills/use-gpui-form` is public usage guidance for application
developers, not contributor, architecture, CI, or release documentation. It
points at the docs pages for install snippets, component syntax, and feature
details instead of transcribing them.

## Synchronization Rules

When a change alters a public derive attribute, the supported component set,
Koruma validation wiring, a runtime re-export, the custom component contract,
the prototyping workflow, generated output, or other user-visible API, update
these in the same change unless there is a documented reason not to:

1. The matching page in `web/src/content/docs`.
2. The affected crate `README.md` files, for crate-specific scope.
3. The example crates and the `examples` docs page, when showcased behavior
   changes.
4. `.agents/skills/use-gpui-form`.
5. The matching crate `docs/ARCHITECTURE.md`, when boundaries or behavior change.
6. The root `README.md` or the facade stub, only when the quick start,
   compatibility table, feature list, or list of docs pages is stale.

`components.md` lists the full component syntax. A topic page may show the forms
it explains; keep the two aligned.

## Workspace Map

### Main User-Facing Entry Points

- `crates/gpui-form`
  Audience: **User-facing**
  Docs: [Architecture](crates/gpui-form/docs/ARCHITECTURE.md)
  Role: workspace facade, default entry point, and home of the public feature flags. Re-exports derive macros plus `core`, `runtime`, and `schema`, and keeps compatibility re-exports such as `custom`, `date_picker`, `infinite_select`, and `numeric`.

### Public Integration Crates

- `crates/gpui-form-core`
  Audience: **Public integration**
  Docs: [Architecture](crates/gpui-form-core/docs/ARCHITECTURE.md)
  Role: pure, non-GPUI helper logic such as numeric validation. Most application users should start with `gpui-form`.

- `crates/gpui-form-component`
  Audience: **Public integration**
  Docs: [Architecture](crates/gpui-form-component/docs/ARCHITECTURE.md)
  Role: GPUI-facing runtime implementations for infinite select, date picker, and custom component helpers. Most users should go through `gpui_form::runtime` via the facade.

- `crates/gpui-form-component-derive`
  Audience: **Public integration**
  Docs: [README](crates/gpui-form-component-derive/README.md)
  Role: proc macros for the `InfiniteSelect` runtime surface. Most users should access this through `gpui-form` or `gpui-form-component`.

- `crates/gpui-form-schema`
  Audience: **Public integration**
  Docs: [Architecture](crates/gpui-form-schema/docs/ARCHITECTURE.md)
  Role: schema metadata, component behavior metadata, and inventory registry types used by derives and prototyping. Most application users should not need it directly unless they are extending metadata or tooling.

- `crates/gpui-form-derive`
  Audience: **Public integration**
  Docs: [Architecture](crates/gpui-form-derive/docs/ARCHITECTURE.md)
  Role: proc macros for `#[derive(GpuiForm)]`, `SelectItem`, and `CustomComponentState`. Most users should depend on `gpui-form` rather than this crate directly.

- `crates/gpui-form-prototyping-core`
  Audience: **Public integration**
  Docs: [Architecture](crates/gpui-form-prototyping-core/docs/ARCHITECTURE.md)
  Role: prototyping and code-generation helpers that consume `GpuiFormShape` inventory data and generate scaffolded form code.

- `crates/gpui-form-i18n`
  Audience: **Public integration**
  Docs: [README](crates/gpui-form-i18n/README.md)
  Role: rust-i18n-backed locale bridge (gpui `I18n` global, `init`, `change_locale`, `localize_message`) shared by the facade and story/example apps. Most users should consume it through `gpui_form::i18n`.

### Internal Crates

- `crates/gpui-form-codegen`
  Audience: **Internal**
  Docs: [Architecture](crates/gpui-form-codegen/docs/ARCHITECTURE.md)
  Role: parse-time component parsing, per-component layout emission, and token generation used by `gpui-form-derive`.

### Examples and Shared Surfaces

- `examples/README.md`
  List of the example crates and how to run them.

- `examples/some-lib`
  Shared example domain types and source structs that derive `GpuiForm`.

- `examples/prototyping`
  Prototype generator that reads `GpuiFormShape` inventory data and emits form scaffolding.

  Run with `cargo run -p prototyping`.

- `examples/forms-demo`
  Standalone GPUI demo app on the current stack: one `#[derive(GpuiForm)]` form covering the edge cases — required and optional validators, searchable/plain selects, checkbox/switch, a `#[koruma(newtype)]` field with localized `Inner` errors, a form-bound date picker, and a `#[gpui_form(skip)]` field — plus standalone date/file-picker runtime components (the file picker exercises pluralized count text), localized `validation.*` error rendering with regression tests, live EN/FR/中文 locale switching through the `gpui-form-i18n` bridge, and field-level state via the generated `SignupFormState` facade (touched tracking, changed-field list, `error_for` per-field errors) with typed field paths. This is the buildable GUI app CI ships as the `forms-demo-macos` artifact.

  Run with `cargo run -p forms-demo`.

### Website

- `web`
  Docs: [Guide](web/AGENTS.md)
  Role: Astro site for `gpui-form.freeoxide.com`, built on the `@hmziqrs/brand-*` packages with Bun and separate from the Cargo workspace. Its docs pages are the canonical user documentation (see Documentation Placement). The changelog page reads the root `CHANGELOG.md`.

## Validation and Editing Rules

### Validation After Changes

- Validation is the default after code or workflow changes.
- Run the narrowest command that proves the edited behavior works for the
  affected crate, docs, example, or generated surface.
- Prefer targeted crate, example, docs, or generator checks before full-workspace validation.
- Use `just check`, `just test`, or a more specific `justfile` recipe when the change spans multiple surfaces.
- If validation cannot be run, state why and what remains unvalidated.
- Do not claim a change works unless it was validated, generated from a source of truth, or the remaining risk is explicitly documented.

### When Editing Docs

- Put user documentation in `web/src/content/docs` and keep READMEs short.
- Move macro expansion details, parser internals, and subsystem design into `docs/ARCHITECTURE.md`.
- Prefer examples over prose-only explanations.
- Follow the Synchronization Rules when the primary workflow changes.

### When Editing Rust Crates

- Use `cargo` for build, test, and run tasks.
- Keep shared package metadata and dependency versions in the workspace root `Cargo.toml`.
- Prefer `workspace = true` for shared dependencies in workspace crates.
- Use local `path` dependencies only where the workspace already relies on them, mainly in the workspace root and example crates.
- Treat `crates/gpui-form` as the public compatibility boundary unless you are intentionally changing lower-level crate APIs too.

### When Editing Components or Generated Form Metadata

- When adding or changing a component, update `gpui-form-codegen` component parsing and layout, `gpui-form-schema` runtime behavior metadata, and `gpui-form-prototyping-core` `FieldCodeGenerator` mapping together.
- Update user-facing docs for supported components and usage syntax in the same change.
- Keep facade re-exports and lower-level runtime and type surfaces aligned when generated code paths change.

### When Editing Prototyping or Generated Outputs

- Prefer changing the source generator or inventory metadata over hand-editing generated output.
- Keep `examples/prototyping` aligned with `gpui-form-prototyping-core` when shape metadata or emitted layout changes.

### When Writing Tests

- Prefer focused crate-level tests near the changed subsystem.
- For macro or token-generation changes, test emitted behavior at the derive and codegen boundary rather than only the lowest-level helper.
