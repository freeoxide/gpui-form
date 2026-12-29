# gpui-form-core Architecture

`gpui-form-core` hosts helper logic that should stay usable without `gpui` or
`gpui-kit`.

## Purpose

This crate exists so generated form code can share core behavior without
pulling in runtime UI dependencies.

At the moment the crate is intentionally narrow:

- numeric text-entry validation for generated `number_input` fields
- optional phone-number parsing and selected-country validation helpers
- `FormState<H>` for dirty tracking, reset, and diffing of form holder values
- `fields::TouchedFields` for touched-field tracking (field-level state, M1)
- `validation::FormFieldErrors`, the generic contract behind the derive's
  generated per-form error maps (backlog #6, M1)
- `validation::ValidationCache<H, O>`, the snapshot-compare outcome cache
  behind a live `is_valid` (validation-state model, M2)
- `submit::SubmitTracker<E>` + `submit::SubmitAction<H>` for the headless
  submit lifecycle (backlog #7, M2), plus the `submit::BoxError` default
  error alias
- `async_validation::AsyncFieldValidation<H>`, the executor-free async
  per-field validation contract (M2)
- `path::FieldPath` + `path::PathSegment` for typed field naming (backlog
  feature #8; milestone M3 extended the segment representation to the typed
  `PathSegment { Name(&'static str), Index(usize) }` enum — decision [D8] of
  the feature-parity plan — so list-item paths like `tags.2` are one uniform
  `FieldPath` with a typed index and never a formatted string). `PathSegment`
  and `FieldPath` gained derived/manual `Ord`/`PartialOrd` (Name < Index)
  so paths sort deterministically for touched sets.
- `text::` pure slug/UUID helpers plus `SlugValidation`/`UuidValidation`
  koruma validators behind the `koruma` feature (backlog #18)

## Modules

- `src/lib.rs`: module export surface (re-exports `FieldPath`,
  `PathSegment`, `FormFieldErrors`,
  `FormState`, `TouchedFields`, `ValidationCache`, `SubmitTracker`,
  `SubmitAction`, `AsyncFieldValidation`, `BoxError`, and the
  `async_validation`/`fields`/`path`/`state`/`submit`/`validation` modules)
- `src/numeric.rs`: signed and unsigned text-entry validation helpers
- `src/phone.rs`: optional parser-backed phone validation helpers behind the
  `phone` feature
- `src/path.rs`: `FieldPath` typed field-path primitive and its
  `PathSegment` enum, with the `from_segments`/`push_name`/`push_index`/
  `join` composition constructors (M3). `FieldPath::new(&[&'static str])`
  stays the names-only constructor for flat paths
- `src/state.rs`: `FormState<H>` form-state helper
- `src/fields.rs`: `TouchedFields` touched-field bitset
- `src/validation.rs`: `FormFieldErrors` trait + `ValidationCache<H, O>`
- `src/submit.rs`: `SubmitTracker<E>`, `SubmitAction<H>`, `BoxError`
- `src/async_validation.rs`: `AsyncFieldValidation<H>` trait
- `src/text.rs`: slug/UUID pure predicates (`is_valid_slug`,
  `validate_optional_slug`, `validate_required_slug`, `is_valid_uuid`,
  `validate_optional_uuid`, `validate_required_uuid`) and, behind `koruma`,
  `SlugValidation<T>`/`UuidValidation<T>` modelled on koruma-collection's
  `EmailValidation` (`#[validator]`, `#[koruma(value)] actual`,
  `Validate<T> for T: AsRef<str>`, unconditional `Display`). Strict
  validators reject `""`; optional-field handling stays with
  `validate_optional_*` / koruma's `Option` unwrapping. No new dependency
  beyond the optional `koruma` dep; email/URL deliberately stay
  koruma-collection attrs (no hand-rolled parsers in core).

## Phone Validation

`phone.rs` is behind the `phone` feature because it pulls in the `phonenumber`
parser. The module stays UI-neutral: callers provide raw input and optionally a
default or selected `country::Id`, and the helper returns
`PhoneNumberValidation`.

The module exposes two validation modes:

- `validate_phone_number`: general mode. It accepts any valid parsed phone
  number. A default country can be supplied for national-format input.
- `validate_phone_number_for_country_label`: strict country mode. It checks
  both parser validity and whether the parsed number country matches the
  selected country.

Strict mode prevents international input such as `+1 415 550 2222` from passing
when the UI's country select is set to France.

Wave additions, all pure and behind the same `phone` feature:

- `PhoneCountry for country::Id` (local trait, foreign type — allowed
  here): `phone_country_id()` returns itself; `phone_country_label()` is the
  variant name over `Debug` (`Id` has no `Display`). This is what lets a
  generated `phone_input(country = <field>)` validator delegate through
  `PhoneCountry` for both `country::Id` siblings and custom enums.
- `parse_phone_country_code(&str) -> Option<country::Id>`: trim +
  ASCII-uppercase + `Id::from_str`, with a 2-byte ASCII guard (rejects
  `"USA"`, `"U1"`, non-ASCII). Codegen validates `region` strings at parse
  time against its static region list; this helper is called by the derive's
  generated runtime static-region validator for
  `phone_input(region = "US")` (the generated entity gate is the draft
  filter below, not this parser).
- `is_valid_phone_input_draft(&str) -> bool`: the prefix-safe entity-layer
  gate the generated `PhoneInputComponent` wires into
  `InputState::validate(...)` for every `phone_input` form. Strictly
  prefix-closed (typed prefixes and backspace results always pass), empty
  accepted, optional leading `+` only before any digit/formatting char,
  digits/whitespace/`-`/`(`/`)`/`.`/`/` anywhere, letters rejected. Full
  parser validity deliberately stays out of the per-keystroke path.
- `validate_phone_number_for_optional_country<S: AsRef<str>>(Option<&S>, Option<country::Id>, &str) -> bool`:
  the boolean predicate the generated `<Name>FormPhoneCountryValidation`
  delegates to — `None`/blank passes (requiredness is a separate rule), a
  selected country goes through `validate_phone_number_for_country_label`,
  `None` falls back to global validity. Keeping the predicate here means the
  derive emits no country-matching logic of its own.

Classification order inside `validate_phone_number_for_country_label` /
`classify_parsed_number` is validity-first, country-second — load-bearing for
multi-region countries sharing a calling code (`+1` US/CA, `+44`
GB/GG/IM/JE, `+61` AU/CX, `+7` RU/KZ), where `phonenumber` reports the parsed
country as `None` or the code's main country: (1) a number invalid under
every region is `InvalidForCountry` for the selected country, never
`WrongCountry` (running the country check first misclassified these);
(2) a valid number whose parsed country is the selected country, or which
`is_valid_for_country` accepts against the selected region's own metadata
under the same calling code (general descriptor + at least one specific
descriptor match — the reimplemented libphonenumber valid-for-region check),
is `Valid`; (3) any other valid number is `WrongCountry`. Parse failures
retry hint-free (and with the parsed country as hint) adopting only a valid
retry, which avoids `phonenumber`'s national-prefix stripping corrupting
explicit international input.

## FormState

`state.rs` defines `FormState<H>`, the pure, GPUI-free side of form-state
persistence and dirty tracking (feature #1). It owns two private copies of a
holder value `H`:

- `baseline`: the value captured at `new` (or last `sync_baseline`); the "saved"
  reference point.
- `current`: the live, possibly-edited value the UI mutates.

The baseline is a clone of whatever holder `new` received, not one rebuilt from
field defaults. A form can open on an existing record whose values differ from
the defaults, and `FormState<H>` does not require `H: Default`. Putting the
baseline inside the holder was rejected: it would make the holder heavier and
couple a runtime concern into generated code.

Both fields are private; callers reach them only through accessors so the two
slots cannot drift out of the baseline/current pairing by accident. The impl is
split by trait bound:

- `H: Clone` for construction and the mutating helpers (`new`, `current_mut`,
  `replace_current`, `into_current`, `reset_to_baseline`, `sync_baseline`).
- `H: PartialEq` for `is_dirty` and `diff_against`.

Scope boundaries (documented in rustdoc and user-facing docs):

- The type stores holder **data** only. It owns no GPUI types and no component
  runtime UI state (open menus, scroll positions, `InfiniteSelectState`
  snapshots).
- Dirty/diff is **boolean-level** (`current != baseline` / `current != other`).
  Field-level patch and delta reporting (backlog #9), touched tracking, and the
  per-form facade that couples them live in the derive's generated
  `<Name>FormState` (see the derive crate's architecture doc); `FormState<H>`
  stays a frozen two-slot generic. Adding touched or error state to it would
  change the constructor and bounds of a published type, so new state goes in
  separate types that the generated facade composes.
- The holder's serde derives live on the derive crate behind its `serde`
  feature; `FormState` itself is unconditional (no feature gate, no new
  dependencies). The facade re-exports it as `gpui_form::FormState`.

## TouchedFields

`fields.rs` defines `TouchedFields`, the headless touched-field bitset for the
field-level state model (M1): a dense `Box<[u64]>` keyed by declaration-order
field index plus the field count it was sized for, plus a
`BTreeSet<FieldPath>` of nested/list paths (`contacts.1.email`) that have no
dense index. Core stays form-agnostic — the generated `<Name>FormState`
facade supplies the path-to-index mapping (`<Name>FormPath::field_index`)
and sizes the bitset from `<Name>FormPath::FIELD_COUNT`.

Nested/list surface (additive; existing index APIs unchanged):
`touch_path` / `is_touched_path` / `clear_path -> bool` / `touched_paths()`
(sorted), `clear_paths_with_prefix(field_name)`, and the remappers
`on_list_insert` (indices >= insert shift up), `on_list_remove` (item dropped,
later shift down), `on_list_move` (`Vec::remove`+`insert` semantics;
`from == to` no-op) and `on_list_swap` (`a == b` no-op).
`is_any_touched()` and `clear_all()` now cover both stores. The facade's
list ops call the remappers; direct holder mutation cannot (documented).

Behavioral contract:

- Unknown indices are a no-op on every mutator and `false` on every query, so
  hand-built paths that name no field can never corrupt the bitset.
- `touched_indices()` iterates in ascending index order — declaration order
  for declaration-order indices, so UI lists render deterministically.
- Touched records user engagement, not value deltas: it is deliberately
  independent of `FormState`'s baseline/current model.
- No serde surface: touched state is transient UI-session state; persistence
  stays holder-only. This mirrors the layering rule that keeps runtime state
  out of generated holders.

The facade re-exports it as `gpui_form::TouchedFields`.

## FormFieldErrors

`validation.rs` defines the `FormFieldErrors` trait — `is_empty()` plus
`failing_paths() -> Vec<FieldPath>` — the form-agnostic contract the derive's
generated `<Name>FormFieldErrors` maps implement (one per koruma form), so
GPUI glue, tests, and application code can be generic over any form's errors
using the shared `FieldPath` primitive. The concrete map (koruma typed error
structs re-keyed by typed paths, `error_for`, `issue_keys`) is generated in
the derive crate; core owns only the generic contract.

`validation.rs` also defines `required_when(requires, present)` — the pure
conditional-required predicate (M4, backlog #13) every generated
`required_if` koruma validator delegates to. Core owns no rule engine and no
expression language (R19): the predicate is a bool function, and the
sibling-shape decisions (`bool` / `Option<bool>` / `Option<T>`) happen at
derive time in generated code. Re-exported at the crate root and through the
facade as `gpui_form::required_when`.

## ValidationCache (M2)

`validation.rs` also defines `ValidationCache<H, O>`, the outcome cache behind
a live `is_valid`. The freshness rule is **snapshot-compare** (feature-parity
plan [D6]): the cache stores `(validated snapshot, outcome)` and `get` returns
the outcome iff `current == snapshot`. Consequences:

- Sound under every mutation route — `&mut` escapes included — with zero
  invalidation discipline: a changed holder stops comparing equal.
- Cost profile: one holder clone per `store` and one `PartialEq` per `get`
  (form-scale data, no per-field allocation).
- Non-reflexive `PartialEq` values (NaN) make `get` conservatively report
  stale — never wrong, just uncached. `stored()` is the exact-read companion
  used by generated facades right after their own `store`, precisely to
  avoid that trap.
- No serde surface: the cache is transient by construction; it never lives
  on the value holder.

The koruma-gated generated `<Name>FormState` facade composes it as the
`validation` slot and adds `validate`/`validation`/`is_valid`/
`invalidate_validation`/`error_for` (see the derive crate's architecture
doc). The facade's reset-style mutators invalidate explicitly (a
reverted-to-same-value form must not keep the old verdict); `sync_baseline`
does not invalidate (validity depends only on `current`).

## SubmitTracker / SubmitAction (M2)

`submit.rs` defines the headless submit lifecycle (backlog #7):

- `SubmitTracker<E>`: `submitting`, `submit_count`, `last_error`, a
  monotonic `generation`, the in-flight attempt's `active_generation`, and
  the last terminal verdict. The generation/epoch guard ([D7]/R12) is the
  load-bearing piece: `begin()` bumps the generation and pins the attempt as
  active; `reset()` bumps the generation and clears everything; `finish()`
  is honored only while the in-flight attempt matches — completions arriving
  after a reset (or with no attempt in flight, e.g. after `abandon()`) are
  ignored entirely. `set_error`/`clear_error` inject server-side errors
  without rewriting terminal verdicts.
- `SubmitAction<H>`: the executor-free submit hook (`async fn submit(&mut
  self, holder: &H)`; `Output`/`Error` associated types; no `Send` bound —
  GPUI futures are typically non-Send, plan OQ 3).
- `BoxError`: the default error alias for forms without a koruma error
  type.

Scope boundaries: the tracker stores state and runs nothing — driving the
future (GPUI `cx.spawn`, tokio) is glue; the holder flows through submit by
`&H` and is never mutated; the save protocol (`sync_baseline`) is the
application's. The derive exposes `SubmitTracker` per form through the
opt-in `#[gpui_form(submit)]` attribute as `<Name>FormSubmission`.

## AsyncFieldValidation (M2)

`async_validation.rs` defines `AsyncFieldValidation<H>` —
`async fn validate_field(&self, holder: &H, field: &FieldPath) ->
Result<(), Self::Error>` — the executor-free async per-field validation
contract. Placement rationale: an async fn in a trait adds no dependency and
no executor, so the contract belongs with the other headless primitives and
is implementable by tokio revalidation, tests, and GPUI glue alike.
Deliberately excluded from core (the module doc states it): anything that
runs, times, or cancels a future — no clock, no debounce timer, no
cancellation token. Those belong to the driving layer (the future GPUI glue
in `gpui-form-component`, or the app via natural drop-based cancellation).
Async outcomes are NOT merged into the generated `<Name>FormFieldErrors`
maps in this phase (merge semantics deferred, plan OQ 5). The derive-side
`validate(async_fn = ...)` attribute parses and records metadata only.

## FieldPath

`path.rs` defines `FieldPath`, the headless, GPUI-free, serde-free typed
field-path primitive (backlog feature #8, FLAT v1). It is the shared naming
foundation for the field-level validation (#6) and field-level diff/delta
reporting (#9) surfaces shipped on the generated `<Name>FormState` facade,
and for the upcoming schema export (#14) and nested/list paths (#2/#3).

Representation choice: `Box<[&'static str]>`. Clones perform a single box
allocation (no per-segment heap work), satisfying the "clones are cheap"
contract for handing paths to validation, dirty-tracking, analytics, or schema
code. The implementer is free to switch to a single-segment-optimized enum
later without changing the public surface, since the representation is private.

Public surface (EXACT per the feature contract):

- `pub fn new(segments: &[&'static str]) -> Self`
- `pub fn segments(&self) -> &[&'static str]`
- `pub fn is_empty(&self) -> bool`

Trait impls: `Clone`, `core::fmt::Debug` (debug-list render `["a", "b"]`),
`Eq`/`PartialEq` (by segment sequence, order matters), `core::hash::Hash`
(by segment slice), `core::fmt::Display` (segments joined by `.`; empty path
renders as `""`).

Scope boundaries (documented in rustdoc and user-facing docs):

- FLAT v1: a path is a list of static segments, typically a single field name.
  Typed nested-path and list-item-path constructors arrive with backlog
  features #2 ("Nested forms") and #3 ("Repeated fields"). Hand-built
  multi-segment paths via `FieldPath::new(&["a", "b"])` work today; typed
  composition is later.
- The primitive is unconditional (no feature gate). When the derive crate's
  `serde` feature is on, the generated `<Name>FormPath` newtypes (which wrap
  this primitive) MAY carry a serialization story; the core primitive itself
  stays serde-free, mirroring how `FormState` handles serialization.
- The derive crate wraps this primitive per form as `<Name>FormPath`, reachable
  via `Deref`/`AsRef`/`into_path` through the facade as
  `gpui_form::FieldPath`.

## Numeric Validation Semantics

`numeric.rs` validates editable text before parsing it into the destination
type.

The helpers intentionally allow intermediate editing states:

- empty strings
- `-` for signed numeric entry

They intentionally reject invalid forms early:

- leading zero patterns such as `01` and `00`
- misplaced or repeated `-`
- non-digit characters for unsigned entry

An optional `require_parse` flag determines whether the helper only validates
the text shape or also verifies that the text can parse into `T`.

## Data Flow

1. `gpui-form-codegen` emits `number_input` handlers that call numeric helpers
   through facade paths such as `gpui_form::numeric::*`.
1. The facade re-exports this crate as `gpui_form::core`, the numeric module as
   `gpui_form::numeric`, `FormState` plus the `state` module as
   `gpui_form::FormState` / `gpui_form::state`, `FieldPath` plus the `path`
   module as `gpui_form::FieldPath` / `gpui_form::path`, and (M1)
   `TouchedFields`/`FormFieldErrors` plus the `fields`/`validation` modules as
   `gpui_form::TouchedFields` / `gpui_form::FormFieldErrors`.
1. Generated number-input code uses the helpers during incremental text edits
   before committing parsed values into the holder.
1. Application code wraps a generated `...FormValueHolder` in `FormState` to
   track edits, reset, or diff against a restored value, or in the generated
   `<Name>FormState` facade to also get touched tracking, the field-level
   diff, and (koruma forms) the cached validation verdict (the facade
   composes `FormState` + `TouchedFields` + `ValidationCache`).
1. Generated `<Name>FormPath` types wrap `FieldPath` so validation, dirty
   tracking, analytics, and schema export share ONE typed way to name fields.

## Boundary

This crate should remain:

- UI-neutral
- independent from GPUI entity types
- small enough that lower layers can depend on it without dragging in runtime
  dependencies

If logic needs GPUI state, subscriptions, or component types, it belongs in
`gpui-form-component` instead.

## When To Update This Document

Update this file when:

- new helper modules are added
- numeric validation semantics change
- generated `number_input` code starts depending on new core helpers
- `FormState` API, trait bounds, or scope boundaries change
- the `FieldPath` public surface, trait impls, representation, or FLAT-v1
  scope boundary changes
- the `ValidationCache` freshness rule, the `SubmitTracker` generation
  guard semantics, or the `AsyncFieldValidation` contract (bounds, path
  keying) change
