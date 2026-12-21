# Remaining work plan — decisions needed before implementation

Status: **decision log, not a roadmap commitment.** Everything in
`docs/feature-backlog.md` marked "shipped" is done; this file collects
*only* the items that genuinely require a breaking-API change or human
design sign-off first. Each item states the options, trade-offs, affected
crates, and a recommended default so a maintainer can sign off (or pick a
different option) without re-doing the recon.

Priority order below is a suggestion, not a promise. Items 2–4 and 6 share
the same facade-shaped decision points (sync/headless posture, merge
semantics) and are best settled together.

---

## 1. Async/select provider contracts (backlog #5)

**Question.** Typed provider abstraction for choices not known at compile
time: `component(async_select(provider = UserSearchProvider))`.

**Options.**

- **A. Sync provider trait, async owned by the app** — provider returns
  `Vec<Item>` / pages synchronously; app debounces and re-seeds. Cheapest,
  keeps generated code sync, mirrors `AsyncFieldValidation`'s
  executor-free posture.
- **B. Async provider trait, derive spawns** — provider
  `async fn search(query) -> Result<Vec<Item>>`; generated subscription
  spawns via the host app's executor. Needs `Send` bounds, cancellation and
  loading/error state in generated code (couples to §2).
- **C. Controlled (request/response events)** — widget emits search
  requests, app owns fetching and calls `set_options(...)`. Most flexible,
  weakest "batteries included" story; closest to the upstream
  controlled-editor prior art noted in §7.

**Open sub-decisions (all four backlog questions):** sync vs async provider;
search ownership (trait vs component options); restore-selected-value-equals-ID
vs full item; loading/error exposure (typed event vs provider callback).

**Trade-offs.** New `ComponentKind` + behaviour payload is a 0.x-minor
exhaustive-match break wherever it lands; B additionally inherits §2's
`Send`/cancellation decisions.

**Affected crates:** `gpui-form-schema` (kind/behaviour), `gpui-form-codegen`
(parse/layout), `gpui-form-derive` (holder wiring), `gpui-form-component`
(runtime state if any), `gpui-form-prototyping-core` (generator).

**Recommended default:** A or C first (no executor in generated code);
decide restore semantics (persist the item key, reconstruct the item from
the provider by ID) before freezing the trait.

## 2. Async validation execution and GPUI driver

**Question.** `#[gpui_form(validate(async_fn = ...))]` currently parses and
records `FieldVariant::async_validator` metadata only; `AsyncFieldValidation<H>`
is an executor-free contract. What executes it, merges its results, and
cancels stale runs?

**Open questions (parity plan OQ3/OQ5/OQ10).**

- **OQ3 `Send` bounds:** required for `cx.spawn` futures? GPUI futures are
  typically non-`Send`; requiring `Send` would exclude common app validators.
- **OQ5 merge semantics:** how do async outcomes merge into
  `<Name>FormFieldErrors` / `is_valid()`? (Replace sync verdict per field?
  Overlay only while pending? Never block `is_valid()`?)
- **OQ10 cooperative cancellation + epoch guards:** drop-cancellation is
  real in current gpui (dropping a task cancels it), but in-flight
  completions must still epoch-guard (the `SubmitTracker` precedent) so a
  stale result cannot overwrite a fresher one.

**Options.**

- **A. Core tracker only** — an additive `AsyncValidationTracker` in
  `gpui-form-core` (generation guard + pending set), still executor-free;
  driving stays app/glue code. Useful but incomplete without merge rules.
- **B. GPUI driver in `gpui-form-component`** — generated/prototyping glue
  spawns per-edit validation with debounce + latest-wins. Needs OQ3/OQ5
  settled first; pulls GPUI types into a currently headless contract.

**Affected crates:** `gpui-form-core` (tracker/merge types),
`gpui-form-derive` (facade surface), `gpui-form-component` (driver),
`gpui-form-prototyping-core` (subscription emits).

**Recommended default:** A now, B only after OQ5 merge semantics are
signed off; epoch guards modelled on `SubmitTracker` either way.

## 3. Validation trigger modes and `delayError`

**Question.** `onChange` / `onBlur` / `onSubmit` / `onTouched`,
`reValidateMode`, and debounced/delayed error display (parity R18).

**Why it needs sign-off.** Nothing today stores a mode or auto-validates:
the facade is manual `validate()` / `is_valid()` / `error_for(&mut)` over a
snapshot cache, and `touch()` is caller-driven. Defaults decide
error-visibility for untouched fields, post-submit revalidation, and how
intermediate values (`"-"`, `"0."`) are treated — product semantics, not
mechanism. The mechanism (core mode enum + facade helpers + prototyping
subscription emits) is additive once defaults are frozen. `delayError`
additionally needs a timer/debounce primitive, which core deliberately
does not own (see §2).

**Affected crates:** `gpui-form-core` (mode type if any), `gpui-form-derive`
(attribute/constructor surface), `gpui-form-prototyping-core` (emits).

**Recommended default:** freeze defaults first (suggested: `onSubmit`
validation with `onChange` *re*validation after first submit, errors
visible only for touched-or-submitted fields); implement `delayError` only
as part of §2's driver, never as a core timer.

## 4. Focus management

**Question.** Generated `set_focus(path)` / `focus_first_errored` helpers.

**Constraints.** No generated focus API exists; `ComponentKind::focusable()`
flags exist, but entities live on `<Name>FormFields`, not on the headless
`<Name>FormState` facade — putting `Window`-taking methods on the facade
would break its GPUI-free posture (parity D1/D2). Per-kind `Focusable`
parity is verified against gpui-kit 1.0: `InputState`, `TextareaState`
(`InputBaseState<TextareaMode>`), `SelectState`, `InfiniteSelectState`, and
`FilePickerState` implement `Focusable`; `SliderState` does not;
`Checkbox`/`Switch`/`Radio` are value-only; `DatePickerState` implements
`Focusable` but `DatePicker` is excluded from `focusable()` today. The first
errored field may be a list-item or nested-root path with **no entity at all**.

**Options.**

- **A. Headless helper on `<Name>FormFields`** — e.g.
  `focus_first_errored(&FormFieldErrors, window, cx)` implemented where the
  entities live. Keeps the facade pure; needs a skip/fallback policy for
  entity-less paths (skip? fall back to the root's first entity?).
- **B. Facade methods taking `Window`/`Context`** — rejected by D1/D2
  posture; listed only for completeness.

App-level today works: `entity.update(cx, |s, cx| s.focus(window, cx))`.

**Affected crates:** `gpui-form-codegen` (FormFields impls),
`gpui-form-schema` (`focusable()` correctness), `gpui-form-prototyping-core`
(focus wiring in scaffolds), `gpui-form-component` (picker focus handles).

**Recommended default:** A, with "skip entity-less paths, continue to the
next errored path" as the fallback policy; per-kind `Focusable` impls are
verified against gpui-kit 1.0.

## 5. Per-field reset to the declared `default = ...`

**Question.** `reset_field(path)` ships reset-to-**baseline**. Reset to the
declared default expression is a separate, larger feature.

**Why it needs sign-off.** `default_expr` is parse-time only: it feeds
`generate_default_impl` (and the wrapped-`Option` `None == default`
convention), and the schema retains only its stringified form
(`FieldVariant::default_expr`), not a runnable typed default. Shipping it
means retaining per-field default factories at runtime and settling
`None`-vs-`Some(default)` semantics for option-wrapped fields — a state
model decision, not a bolt-on. (Related trap, already handled in derive
codegen: non-optional `country::Id` phone siblings need an explicit
gpui_form `default = ...` because the `T: Default` where-predicate is
skipped for fields with a default expr.)

**Options.**

- **A. Retain typed default factories on the facade** — generated per-field
  `fn() -> HolderFieldType` slots; `reset_field_to_default(path)`.
- **B. Re-evaluate the stringified expr** — rejected: stringified source is
  not a typed, hygienic value.

**Affected crates:** `gpui-form-derive` (factory retention), possibly
`gpui-form-schema` (if the expr string stops being sufficient metadata).

**Recommended default:** A, only if a real consumer needs
declared-default reset distinct from baseline reset; otherwise baseline
reset (shipped) covers the workflow.

## 6. Field-level server-error injection

**Question.** `set_field_error(path, ...)` / `clear_field_errors()` parity
with react-hook-form's `setError`/`clearErrors`.

**Why it needs sign-off.** There is nowhere to put it today:
`<Name>FormFieldErrors` slots are populated solely from koruma, fields are
private, and enum variants borrow typed koruma structs.
`SubmitTracker::set_error` is whole-submit only. Needs: representation
(new `FormFieldError` variant — exhaustive-match break downstream — or a
parallel server-error store on the facade), lifecycle (cleared on
edit/revalidate/reset?), and interplay with `ValidationCache` freshness and
`is_valid()`.

**Options.**

- **A. Parallel facade store** — server errors live beside the cache,
  merged at read time; `is_valid()` accounts for them explicitly.
- **B. New enum variant** — cleaner typing, breaking change, lifecycle
  still to decide.

**Affected crates:** `gpui-form-derive` (errors/facade emission),
`gpui-form-core` (if the store becomes generic).

**Recommended default:** A; revisit B only in a planned 0.x breaking minor.

## 7. Per-item list entity management

**Question.** Parallel `Vec<Entity<_>>` per list field so list/nested items
get real per-row widgets instead of app-authored rows.

**Why it needs sign-off.** Codegen list/nested layouts are deliberate
no-ops today (holder operations + metadata only). Per-item entities need:
ownership/sync (rebuild on add/remove/move), per-row subscriptions
capturing indices that go stale on reorder (parity D5/R5 re-entrancy),
seeding from the holder, and focus retention. Identity is the core
decision: index-keyed entities (honest for scalar `Vec<String>` items,
rebuild-on-structural-change) vs caller-supplied stable row IDs (upstream
`RowEditor` prior art requires them; scalar items have no ID). The upstream
controlled-editor design (`RowEditorConfig`/`RowEditorEvent`/`set_rows`
acceptance) is prior art for concepts/API shape, not a cherry-pick — its
grammar binds by type path, which this repo's closed `Components` enum
cannot express.

**Affected crates:** `gpui-form-codegen` (list layout),
`gpui-form-component` (any runtime editor helper),
`gpui-form-prototyping-core` (row scaffolds),
`gpui-form-derive` (holder/facade seeding surface).

**Recommended default:** index-keyed entities rebuilt on structural
changes, subscriptions re-created per rebuild (no index-capturing stale
closures); require stable IDs only for a future controlled-editor surface.

## 8. Fallible list element conversion

**Question.** Populate `ConversionError.index` (`Some(i)` exists in the
generated type and its `Display`, but no generated path produces it).

**Why it needs sign-off.** It requires defining a fallible element
conversion contract that does not exist: elementwise `TryFrom` in the
skipped-fields `into_original` path and/or the inherent `try_from`, mapping
the inner error to `ConversionError { field_name, index: Some(i) }`. The
outer type has no `source`/chained-error field (adding one breaks pub-field
struct literals), and the infallible `From` regime cannot participate at
all. The inner-skipped-fields case (per-item skipped args) is currently
impossible and needs its own rule.

**Affected crates:** `gpui-form-derive` (`value_holder.rs` conversions).

**Recommended default:** decide (a) which regime(s) support fallible
element conversion, (b) error chaining vs flattening to
`{field_name, index}`, before wiring the slot. The type/`Display`
infrastructure is ready; nothing else is blocked on it.

## 9. `date_range_picker` derive component

**Question.** Generated form fields are single-date only; manual runtime
code has `DateRangePickerState`. Should the derive gain a range component?

**Options.**

- **A. Holder tuple** — field type stays a model range type via
  `type`/`from`/`into`; holder stores `(Option<Date>, Option<Date>)`-shaped
  value. Minimal new surface.
- **B. Range newtype** — a dedicated holder newtype with its own
  conversions, closer to the runtime's `(start, end)` event.

**Affected crates:** `gpui-form-schema` (new kind/behaviour — 0.x break),
`gpui-form-codegen` (layout), `gpui-form-component` (runtime exists),
`gpui-form-prototyping-core` (generator).

**Recommended default:** A if/when a consumer needs it; B only if tuple
ergonomics prove insufficient.

## 10. Additional cross-field / form-level validation rules

**Question.** More generated cross-field validators beyond `required_if`
and phone-country (e.g. matches/other-password, date-range ordering).

**Fact first (OQ11, verified in koruma 0.9 sources):** koruma has **no**
struct-level validators — the only struct options are `try_new`/`newtype`/
`try_from`, and generated `validate()` is a fixed per-field aggregate. The
only cross-field mechanism is builder-arg capture evaluated inside the
holder's `validate(&self)` (a bare sibling ident becomes `self.<field>`),
which is exactly how `required_if` and phone-country work. A general rule
engine is explicitly rejected by the parity plan; each new rule shape is
one generated validator + attribute grammar + checks + issue-key mapping.

**Affected crates:** `gpui-form-derive` (per-rule desugaring),
`gpui-form-core` (pure predicates), docs (one issue key per shape).

**Recommended default:** add shapes one at a time on demand (precedent:
`required_if`, phone-country); no engine, no expression language.

## 11. Devtools / debug panel beyond the schema toggle

**Question.** A devtools/debug surface over live form state.

**Why last.** Untracked in the backlog and product-shaped (a new GPUI
surface, not metadata). It is only cheap *after* §2/§3 settle what pending/
mode state exists to display; until then the schema export
(`<Name>FormSchema::schema()`) plus `validate_fields()`/`error_for` dumps
cover the debugging need headlessly.

**Affected crates:** `gpui-form-component` (any panel runtime),
`gpui-form-prototyping-core` (scaffold toggle), examples.

**Recommended default:** defer; revisit after §2–§4 land.