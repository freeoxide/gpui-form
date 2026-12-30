# gpui-form-derive Architecture

`gpui-form-derive` owns the main proc-macro entry points for the workspace.

It parses user structs and enums, delegates component modeling to
`gpui-form-codegen`, and emits the generated types and inventory metadata that
power the rest of the ecosystem.

## Entry Points

`src/lib.rs` defines:

- `#[derive(GpuiForm)]`
- `#[derive(SelectItem)]`
- `#[derive(CustomComponentState)]`

`#[derive(InfiniteSelect)]` is not part of this crate. It lives in
`gpui-form-component-derive` and is re-exported by the facade as
`gpui_form::InfiniteSelect`.

## Module Layout

- `src/derives/gpui_form/mod.rs`: `GpuiForm` entry module
- `src/derives/gpui_form/structs.rs`: `darling` option model for field/struct
  attributes (`GpuiFormOptions`, `ComponentField`, `ComponentStruct`),
  including the layout hints (`section`/`label`/`description`/`placeholder`/
  `step` as `Option<String>`, `width` via a custom `FromMeta` on
  `LayoutWidthMeta` that accepts a bare ident `full|half|third` or a quoted
  string, modeled on `TypeOverride`, bare-word `disabled`/`collapsible`, and
  `columns` as `Option<u8>`), the bare-word `submit` struct flag
  (backlog #7), `validate(async_fn = <path>, debounce = <expr>)` via
  `AsyncValidate`/`AsyncFnPath` (M2 emission sketch; metadata only),
  `serde(...)` via `SerdeFieldAttrs`/`SerdeStructAttrs` (whitelist-validated
  manual `FromMeta::from_list`; segments store `(key, TokenStream)` in
  declaration order so the holder can splice them verbatim and the patch can
  filter to wire keys), and the phone-country rule record
  (`PhoneCountryRule::{Sibling, StaticRegion, Global}` on `FieldOptionality`)
- `src/derives/gpui_form/expansion.rs`: top-level `GpuiForm` expansion
  pipeline; also builds the per-field `FieldLayout` tokens and appends them to
  the emitted `FieldVariant` builder chain via `.with_layout(...)` using the
  facade path `::gpui_form::schema::layout::...`
- `src/derives/gpui_form/components.rs`: delegates component fields into
  codegen layouts
- `src/derives/gpui_form/value_holder.rs`: generated holder types, defaults,
  conversion logic, and skip-field handling
- `src/derives/gpui_form/form_state.rs`: generated `<Name>FormState` facade +
  `<Name>FormPatch` (field-level state model, M1: touched tracking + per-field
  dirty/patch; M2: the koruma-gated validation cache slot and its methods)
- `src/derives/gpui_form/submit.rs`: the opt-in `#[gpui_form(submit)]`
  `<Name>FormSubmission` alias (backlog #7, M2)
- `src/derives/gpui_form/schema_export.rs`: the `<Name>FormSchema` unit type
  and its `schema()` accessor (backlog #14, M5) — hosts the form's ONE
  `GpuiFormShape` construction chain as the `SHAPE` const and projects it
  into the owned, serializable
  `::gpui_form::schema::registry::FormSchema` document via
  `From<&GpuiFormShape>`; the inventory submission references this const
- `src/derives/gpui_form/errors.rs`: generated `<Name>FormFieldErrors` map,
  `<Name>FormFieldError` borrowing enum, and the holder's `validate_fields()`
  (backlog #6 typed error access, koruma-gated; M3 adds nested-slot routing
  over `<field>...` paths, the `<field>_errors()` recursion accessor over the
  nested form's own map, list-slot routing for `<field>` and typed-index
  `<field>.<i>` paths, and the `<field>_element_error(index)` accessor)
- `src/derives/gpui_form/field_path.rs`: generated `<Name>FormPath` typed
  field-path newtype (backlog feature #8, FLAT v1; M3 adds the
  `<field>_root()` constructors plus nested consuming appenders, typed-index
  list constructors, and cross-form `join`)
- `src/derives/gpui_form/koruma.rs`: Koruma metadata mirroring helpers
- `src/derives/gpui_form/cfg_attr.rs`: `cfg_attr` flattening before parse-time
  inspection — a hand-rolled recursive static evaluator (no `syn-cfg-attr`
  dependency): nested `cfg_attr` conditions combine with AND, `all`/`any`/`not`
  and the boolean literals `true`/`false` evaluate statically, statically-false
  wrappers are dropped, and unevaluable predicates (`feature = ...`,
  `target_os = ...`, …) are kept verbatim for the compiler
- `src/derives/select_item.rs`: `SelectItem` expansion
- `src/derives/custom_component_state.rs`: `CustomComponentState` expansion

## `GpuiForm` Expansion Pipeline

1. Parse the input with `syn`.
1. Flatten `cfg_attr` wrappers so downstream parsing sees effective
   `#[gpui_form(...)]` data (recursive static evaluation in `cfg_attr.rs`;
   statically-false conditions drop their attributes, unevaluable ones stay).
1. Parse struct-level and field-level `#[gpui_form(...)]` data with `darling`.
1. Parse Koruma field metadata through `koruma-derive-core`.
1. Resolve each field's composed holder shape (M3 + follow-ups):
   `component(nested)` resolves the nested form's `<Name>FormValueHolder` by
   naming convention (Plain storage, `From` conversion composition, module
   prefixes preserved); `component(list(item = <scalar>))` requires `Vec<T>`
   (or `Option<Vec<T>>`) and stores the plain item Vec;
   `component(list(item = nested))` stores `Vec<ItemHolder>` with elementwise
   conversions; `component(list(item = custom(...)))` stores identity
   `Vec<T>` with custom metadata on the list variant. All list forms gain
   holder `add_<field>`/`remove_<field>`/`insert_<field>`/`move_<field>`/
   `swap_<field>`/`<field>_items`/`<field>_items_mut` and facade delegates.
   Element validators stay element-scoped (`each(..)`) on list holder fields
   so koruma reports failures per item index. Phone fields desugar (see
   Koruma Integration) and layout hints emit into the `FieldLayout` chain.
1. For each component field, delegate component-specific modeling to
   `gpui-form-codegen`.
1. Emit:
   - `FormFields`
   - `FormComponents`
   - `FormValueHolder`
   - `FormPath` (typed field-path newtype wrapping `::gpui_form::core::FieldPath`,
     plus the `FIELD_NAMES`/`FIELD_COUNT`/`all_paths()`/`field_index()`/
     `path_for_index()` tables added in M1)
   - `FormState` + `FormPatch` (the field-level state facade and patch type from
     `form_state.rs`; unconditional, spliced into BOTH the empty-form early
     return and the main expansion)
   - `FormFieldErrors` + `FormFieldError` + the holder's `validate_fields()`
     (from `errors.rs`; gated on `needs_koruma_derive` in `value_holder.rs`)
   - `FormSchema` + its `schema()` accessor (from `schema_export.rs`;
     unconditional, spliced into BOTH return sites like the facade — the
     export needs only the registry types, not the `inventory` feature)
   - conversions between the original type and the holder
   - optional inventory metadata

## Value Holder Responsibilities

`value_holder.rs` owns:

- optionality normalization between model fields and editable form state
- default-value seeding
- `type`/`from`/`into` conversions
- `#[gpui_form(skip)]` reconstruction behavior
- Koruma mirroring for holder validation

The holder stays PLAIN DATA: the only member M1 adds is the pure
`validate_fields()` method (koruma-gated, a function of the value like
koruma's own `validate()`). Touched/dirty/error/submit state never lives on
the holder — it lives on the generated `<Name>FormState` facade and the core
primitives it composes.

Important behaviors:

- originally optional fields stay optional in the holder
- input-style fields usually wrap in `Option<T>` to represent empty UI state
- skipped fields are still prefilled when converting from the original model
  into the holder
- reverse conversion becomes explicit `into_original(...)` when skipped fields
  prevent a fully automatic round trip; that generated fn always carries
  `#[allow(clippy::too_many_arguments, reason = "form reconstruction takes each
  skipped source field from its application owner")]` (unconditional `allow`,
  not a threshold-gated `expect`, so consumer clippy configs cannot turn it
  into an unfulfilled-lint-expectation error)

### Feature `serde` (form-state persistence)

The holder's `#[derive(...)]` list is built in `value_holder/declaration.rs` and starts from
`Clone, Debug` (plus `Default`, the `bon::Builder` when skipped fields are
present, and the relevant `Koruma` derives). `::core::cmp::PartialEq` is ALWAYS
pushed onto that list, regardless of features. Under `#[cfg(feature = "serde")]`
the block additionally pushes `::serde::Serialize` and `::serde::Deserialize`.

Rationale:

- `PartialEq` (not `Eq`) is emitted unconditionally and deliberately.
  `number_input(as = f64)` and other non-`Eq` field types would break
  compilation under `Eq`, and `PartialEq` is the exact bound required by
  `gpui_form_core::FormState::is_dirty` / `diff_against` — both of which are
  exported unconditionally. Gating `PartialEq` behind `serde` would mean
  `is_dirty` fails to compile on default features, so the holder must derive
  `PartialEq` even when serialization is off.
- The facade forwards its `serde` feature to `gpui-form-derive/serde`, so any
  expansion produced while the derive crate is built with the feature inherits
  the `Serialize`/`Deserialize` derives. Serialization is opt-in; comparison
  is not.

A holder carrying `#[gpui_form(skip)]` fields still round-trips through serde on
its own, but cannot fully reconstruct the source struct via `into_original`
(skipped values are absent from the holder). This mirrors the existing
`has_skipped_fields` behavior.

#### Serde passthrough (`#[gpui_form(serde(...))]`, backlog #15)

`structs.rs` parses both levels with hand-written `FromMeta::from_list`
(the `ListOptions` precedent), storing structured segments
`Vec<(String, TokenStream)>` in declaration order:

- **Field** (`SerdeFieldAttrs`): value keys `rename`, `alias` (repeatable —
  duplicates allowed only here), `default`, `skip_serializing_if`, `with`,
  `serialize_with`, `deserialize_with`, `bound` (`getter` is rejected: serde
  only permits it with `remote`, which is unsupported); word keys
  `default`, `skip`, `skip_serializing`, `skip_deserializing`; list forms
  `rename(serialize = ..., deserialize = ...)` (at least one required) and
  `bound(...)`. Everything else — `flatten`, `transparent`, `crate`,
  `rename_all*`, … — is rejected with a spanned holder-scope error.
- **Struct** (`SerdeStructAttrs`): `rename_all` (name-value or split
  `rename_all(serialize = ..., deserialize = ...)`, mirroring field-level
  split `rename` and mirrored onto the patch), `bound` (name-value or
  list), and word `deny_unknown_fields`; all else rejected the same way.

Guards in `expansion.rs` (spanned errors, boundary-explicit): `serde(...)`
without the derive `serde` feature is a compile error naming the feature;
`serde(...)` on a `#[gpui_form(skip)]` field and without `component(...)` on
the same field are rejected (the passthrough would otherwise vanish silently,
unlike layout hints which are documented-ignored on skipped fields).

Emission is feature-gated on the **derive crate's** `serde` feature (both
pre-existing emission sites already key on it, because `::serde::...` paths
resolve in the consumer crate):

- **Holder**: `SerdeFieldAttrs::holder_tokens()` splices the verbatim
  `#[serde(...)]` into the per-field attrs vec in `value_holder.rs` (the
  same splice that carries mirrored koruma attrs); struct tokens land beside
  the holder struct. Paths therefore evaluate against the **holder** field
  type (`Option<T>` when wrapped) — documented as the holder-type trap
  (`default = "fn"` must return the holder type; `with`/`*_with` paths are
  holder-typed on the holder and adapted on the patch, see below).
- **Patch**: adapted, never verbatim. `patch_segments()` filters fields to
  `rename`/`alias`/`skip`/`skip_serializing`/`skip_deserializing` and
  `patch_tokens()` filters the struct to
  `rename_all`/`deny_unknown_fields`/`bound` (wire-key identity + bounds),
  merged alongside the patch's own tri-state
  `#[serde(skip_serializing_if = "Option::is_none", default)]` in
  `form_state.rs`. Copying e.g. a user `skip_serializing_if` onto the patch
  slot would test the outer `Option<holder_type>`, not the value, so
  `default` and user `skip_serializing_if` stay holder-only. Three
  generated mechanisms keep one wire format across holder and patch:
  a double-`Option` deserialize helper
  (`__gpui_form_patch_de_double_option_<Name>`) preserves `Some(None)`
  (present-null = cleared) distinctly from absent on wrapped fields;
  `with`/`serialize_with`/`deserialize_with` get generated patch adapters
  (`__gpui_form_patch_serialize_<Name>_<field>` unwraps the outer `Option`
  before calling the user function, the deserialize adapter re-wraps with
  `Some`), so non-`serde` holder types round-trip with the same wire
  format; and `bound` generation mirrors a field bound when the field has
  a custom adapter or its bound mentions a form generic parameter, plus a
  generated field-level `bound(deserialize = "<T>: Deserialize<'de>")` for
  generic wrapped fields whose base type mentions a form parameter
  (serde suppresses inferred bounds for `deserialize_with` fields, and a
  struct-wide bound would wrongly suppress inference for plain fields).
- **Scope**: generated holder/patch only. The source struct's own serde
  derives are untouched; nothing is recorded in `FieldVariant`/schema export.

### Field Path Generation (feature #8, FLAT v1)

`field_path.rs` owns `generate_field_path(original_input, fields)`, spliced
into BOTH expansion branches — the empty-form early-return in `expansion.rs`
AND the main non-empty expansion — so every form emits a path type even with
zero non-skipped fields. It mirrors how `value_holder.rs` is invoked right
before it at each call site.

The generated `<Name>FormPath` (`format_ident!("{}FormPath", input.ident)`,
the same convention as `<Name>FormValueHolder` in `value_holder.rs`):

- is a newtype `pub struct <Name>FormPath(::gpui_form::core::FieldPath)` with
  a PRIVATE tuple field, reached via `path()`/`into_path()`/`Deref`/`AsRef`
- derives `Clone, Debug, Eq, PartialEq, ::core::hash::Hash` unconditionally —
  no `serde` derives, no `#[cfg]` gates (the wrapped primitive is headless
  and not behind a feature flag)
- exposes `new(&[&'static str])` plus one same-named `pub fn <field>() -> Self`
  per NON-skipped field. Skipped fields are excluded by the same
  `filter(|f| !f.skip)` used for component fields, mirroring how skipped
  fields are absent from the holder. If a form has zero non-skipped fields,
  the type is still emitted with `new`/`path`/`into_path` and no per-field ctors
- carries NO generics, even for generic source structs. A path only names
  fields — it stores no typed values — so `Display`, `AsRef`, and `Deref`
  impls likewise take no generics. This diverges from `value_holder.rs`, which
  threads `split_for_impl()` through the holder struct and its impls
- reaches the shared primitive via the facade path
  `::gpui_form::core::FieldPath`, mirroring how `value_holder.rs` reaches
  `::gpui_form::bon` and how `expansion.rs` reaches `::gpui_form::schema`.
  Do NOT use `::gpui_form_core` directly in emitted tokens

FLAT v1 scope: each constructor names a single field. Typed nested-path and
list-item-path constructors arrive with backlog features #2 ("Nested forms")
and #3 ("Repeated fields"); hand-built multi-segment paths via
`<Name>FormPath::new(&["a", "b"])` work today.

M1 extends the same impl with the declaration-order tables the field-level
state model keys on: `FIELD_NAMES` (`&'static [&'static str]`, non-skipped
fields only), `FIELD_COUNT`, `all_paths()` (declaration order),
`field_index()` (dense index, `Some` only for FLAT v1 single-segment paths
naming a real field), and `path_for_index()` (the inverse, a generated
`match`). Iteration for touched/dirty/error surfaces comes from
`all_paths()` — never from ad-hoc per-field string lists — so M3's
multi-segment paths extend one surface.

### Field-Level State Facade + Patch (M1: touched, per-field dirty, patch)

`form_state.rs` owns `generate_form_state(original_input, fields)`, spliced
into BOTH expansion branches next to the path tokens. It emits:

- `<Name>FormState`: a facade COMPOSING the standalone core primitives —
  `::gpui_form::core::FormState<<Name>FormValueHolder>` (baseline/current)
  and `::gpui_form::core::TouchedFields` (sized from `FIELD_COUNT`) — never
  new state fields on the holder or on core `FormState<H>` (which stays a
  frozen two-slot generic). Facade methods: value accessors and
  escapes (`state()`/`state_mut()`), reset semantics
  (`reset_to_baseline` clears touched; `reset_to_baseline_keeping_touched`
  and `sync_baseline`/`replace_current` keep it), touched accessors
  (`touch`/`is_touched`/`touched_fields`/`clear_touched`/`clear_all_touched`,
  all path-keyed and inert for unknown paths), and per-field dirty
  (`is_field_dirty` — a generated `match` on path segments comparing holder
  fields, `false` + `debug_assert!` for unknown paths; empty forms emit a
  plain `false` arm since they have no valid paths at all),
  `changed_fields`, `patch`.
- `<Name>FormPatch`: one `Option<holder-field-type>` slot per non-skipped
  field (so wrapped/originally-optional fields read as `Option<Option<T>>`;
  `Some(None)` = changed-to-cleared). `between`/`is_empty`/`changed_fields`/
  `apply_to` are pure holder-typed operations — comparison happens on holder
  field types, which all implement `PartialEq` because the holder derives it,
  so `type`/`from`/`into` conversion fields need no special handling. Under
  the derive crate's `serde` feature the patch also derives
  `Serialize`/`Deserialize` with
  `#[serde(skip_serializing_if = "Option::is_none", default)]` per field
  (the PATCH tri-state wire format: absent = unchanged, `null` =
  `Some(None)` cleared — preserved on JSON round-trip by the generated
  double-`Option` deserialize helper). Mirrored `skip*`/`bound` segments and
  adapted `with`/`*_with` adapters share the holder's wire format (see the
  serde-passthrough patch bullet); struct/field `bound` mirrors onto the
  patch struct/fields under the rules described there, including the
  generated deserialize bound for generic wrapped fields.

Generics note: the facade and patch carry the source struct's generics
verbatim, diverging from `<Name>FormPath`'s no-generics rule. A path names no
types so it can be generics-free; the facade names the holder
(`FormState<<Name>FormValueHolder<..>>`) and a generics-free facade would
break generic source structs that compile today.

### Validation-State Cache (M2: live `is_valid`)

`form_state.rs` (same generator, `enable_validation` flag) additionally emits,
under `needs_koruma_derive` AND non-generic source structs — the same combined
gate as the `<Name>FormFieldErrors` map the cache stores (koruma's generated
error types for generic structs carry a usage-analysis generics subset that
cannot be reconstructed here):

- a `validation` slot of
  `::gpui_form::core::ValidationCache<<Name>FormValueHolder, <Name>FormFieldErrors>`;
- `validate(&mut self) -> &<Name>FormFieldErrors` (compute, store, return —
  via `ValidationCache::stored()` so a NaN-bearing holder can never trip the
  equality path), `validation(&self)` (fresh read: `Some` iff
  `current == validated snapshot`), `is_valid(&self)` (cached verdict when
  fresh, fresh compute WITHOUT caching otherwise — render-safe),
  `invalidate_validation(&mut self)`, and `error_for(&mut self, &path)`
  (serves the cached outcome without revalidating when fresh;
  validate-and-cache on miss, then the map's lookup);
- explicit invalidation in the facade's own mutators (`current_mut`,
  `replace_current`, both resets) so a reverted-to-same-value form does not
  keep the old verdict; `sync_baseline` deliberately does not invalidate;
  `state_mut()` is the documented escape hatch (snapshot-compare keeps it
  sound, `invalidate_validation()` the recourse).

### Per-field reset, per-field validation, and list operations

`form_state.rs` additionally emits, unconditionally:

- `reset_field(&mut self, field: &<Name>FormPath)` — a generated match on the
  path's first segment resets that one holder field from the baseline
  (`self.state.baseline().<field>.clone()` through `current_mut()`, so the
  validation cache invalidates) and clears touched state for it: the root
  bitset index (`<field>()` for flat, `<field>_root()` for composed) plus
  `clear_paths_with_prefix`. Unknown paths are a no-op. This is reset to
  **baseline**; reset to the declared `default = ...` expression is not
  retained (`default_expr` is parse-time only) and remains a design item.
- List facade delegates for every `List` composition:
  `add_<field>(value)` / `remove_<field>(index)` / `insert_<field>(index, value)` /
  `move_<field>(from, to)` / `swap_<field>(a, b)` — each delegates to the
  holder op (which invalidates the validation cache via `current_mut()`) and
  then remaps per-item touched paths through
  `TouchedFields::on_list_insert` / `on_list_remove` / `on_list_move` /
  `on_list_swap`. There is deliberately no facade `<field>_items_mut`
  delegate: that escape hatch is holder-only, and direct holder mutation
  cannot remap touched paths (documented).
- Per-item touched recording: `touch`/`is_touched` accept typed-index and
  joined nested paths in addition to flat roots (multi-segment/item paths
  go to `TouchedFields::touch_path` & friends; `field_index()` stays
  root-only). `is_any_touched` and both resets cover the nested set.

Koruma-gated facades (`enable_validation`) also gain
`validate_field(&mut self, field: &<Name>FormPath)` — re-run the whole-form
`validate()` (koruma has no per-field entry point and cross-field captured
validators need siblings anyway, so filtering is semantically identical),
cache exactly like `validate()`, and return `error_for(field)`.

### Submit Alias (backlog #7, M2)

`submit.rs` owns `generate_submit_alias(original_input, emit, koruma_enabled)`,
spliced into BOTH expansion branches. When `#[gpui_form(submit)]` is present
it emits exactly one item:

- `pub type <Name>FormSubmission = ::gpui_form::core::submit::SubmitTracker<E>;`

`E` is `<#holder as ::koruma::ValidateExt>::Error` when the holder derives
koruma and the struct is non-generic (note `ValidateExt`, which owns the
associated `Error` type — `Validate<T>` is the validator trait and has no
associated types), else the core `submit::BoxError`. No holder state, no
button wiring ([D5]): forms that do not opt in see zero emitted diff.

### Async-Validator Metadata (M2 emission sketch)

`expansion.rs` appends `.with_async_validator(Some("<path>"))` to the
`FieldVariant` builder chain when a field carries
`validate(async_fn = <path>)`. Parse-and-record only: nothing executes the
path. (The once-reserved `async-validation` feature flags were removed —
they gated nothing; a future wiring phase can re-introduce a gate when
emission actually lands.)

### Field Dependencies and Conditional Requiredness (backlog #12/#13, M4)

`structs.rs` parses `depends_on = <field>` / `required_if = <field>` as
`SiblingField` (a bare ident or a quoted ident — never an expression; R19
rejects a rule DSL). `expansion.rs` existence-checks each sibling against
the non-skipped field set and, for `required_if`, validates the shapes
(target holder field stores `Option<T>`; controlling sibling holds `bool`,
`Option<bool>`, or another `Option<T>`) before resolving a `RequiredIfRule`
that names the per-form validator (`<Name>FormRequiredIfValidation`) and the
sibling's truthiness shape. Both attributes require `component(...)` on the
carrying field (the `FieldVariant` metadata home exists only for component
fields).

`value_holder.rs` emits the validator once per form — a `#[koruma::validator]`
struct shaped like `RequiredValidation` plus a captured `when: bool` — and
mirrors `#validator::<Option<_>>.when(<sibling expr>)` onto the
holder field, where koruma's own generated `validate()` constructs it with
the sibling's live value. The `Validate` impl delegates to
`::gpui_form::core::required_when` (single source of truth in core), the
Display impl keeps `koruma(fluent)`'s `KorumaAllDisplay` delegation working,
and `validation_issue_key_for_kind` maps the per-form validator name to the
shared `validation.required` key (no new locale keys). Because the rule runs
inside koruma, `errors.rs` includes the field in the error map and mirrors
the validator's getter, so violations are path-addressable — not
display-only. `required_if` also forces the koruma derive (a rule that
cannot run would be metadata-only, which backlog #13 rejects) and suppresses
the synthetic unconditional `RequiredValidation` (`needs_required_validation`).
Metadata: `expansion.rs` records `.with_depends_on(Some("<field>"))` /
`.with_required_if(Some("<field>"))` and adds the `"RequiredIfValidation"`
rule kind to the `FieldVariant` validations list.

Partial holders (backlog #10) are NOT emitted: decision D10 found the M1
`<Name>FormPatch` tri-state (`Some(None)` = cleared, `None` = unchanged,
serde absent/null/value) already expresses cleared-vs-unchanged, so
"send only touched fields" is patch-filtering, not a new generated type.

### Phone-country enforcement (backlog #18)

`component(phone_input)`, `component(phone_input(country = <field>))`, and
`component(phone_input(region = "XX"))` desugar in `expansion.rs` into a
`PhoneCountryRule` (`Sibling { validator, field, sibling_wrapped }` |
`StaticRegion { validator, region }` | `Global { validator }` for the bare
form) on `FieldOptionality`. (The entity layer is separate: codegen's
`PhoneInputComponent` wires `is_valid_phone_input_draft` into
`InputState::validate` for all three forms, so typing/backspace work before
any value-layer validation runs.) Derive-time
checks (spanned errors): the sibling exists among non-skipped fields, is not
the phone field itself, and is flat (not nested/list) — fixing the old
silent-typo metadata behaviour. `region` + `country` conflict is rejected in
codegen.

Enforcement is **value-layer and koruma-gated**: the rule only lowers when
koruma is already enabled on the struct (struct-level or field attrs,
mirroring how `required_if` forces its path — except phone does *not* force
enablement, so koruma-less forms gain no validator and keep metadata/entity
behaviour). `value_holder.rs` then emits ONE
`<Name>FormPhoneCountryValidation<T>` per form (`maybe_country` setter,
dual `Validate<T>` / `Validate<Option<T>>` impls delegating to
`::gpui_form::phone::validate_phone_number_for_optional_country`, so the
`validate_fields().is_empty() == validate().is_ok()` invariant survives —
no post-merge in `validate_fields()`). Since Wave 3A the sibling arm
delegates through `PhoneCountry::phone_country_id` /
`phone_country_label`, so both `phonenumber::country::Id` siblings (which
impl the trait in core) and custom `PhoneCountry` enums work, wrapped
(`Option<Country>`: `maybe_country` + label-or-default) or plain
(`Some(clone)` + formatted label). The static-region arm captures
`parse_phone_country_code(region)` + the region string as label.
`validation_issue_key_for_kind` maps the validator to
`validation.phone_number`; `errors.rs` mirrors its getter and
`expansion.rs` records the synthetic rule name in the schema validations
list. For an optional field, empty/`None` passes this validator (presence is
`RequiredValidation`'s job) and a `None` optional sibling falls back to global
validity; for a required `phone: String` field the same validator rejects
present-but-blank values (`Some("")`/`Some("   ")`) with
`validation.phone_number`. A flat `#[koruma(nested)]` on the same field as
`phone_input` (or `required_if`) is a spanned compile error: koruma prohibits
mixing `nested` with field validators, so the derive refuses the combination
instead of emitting an uncompilable mirror.

### Nested-list validation (`list(item = nested)`, backlog #3 follow-up)

Koruma has no `each(nested)`: `nested` is a standalone modifier, an
`is_nested` field short-circuits to `self.<field>.validate()` (a compile
error on `Vec<Holder>`), and `each(...)` cannot recurse. So the derive
**synthesises** validation instead of mirroring: raw `#[koruma(nested)]` is
stripped from Vec list holder fields (`koruma.rs` also splits it off before
parsing, because koruma rejects `nested` next to validators), and
`value_holder.rs` emits (once per
form with such a field) `<Name>FormNestedListValidation` — a
`#[koruma::validator]` generic over the whole `Vec<H>` (koruma's `::<_>`
substitution binds `_` to the full field type) whose `Validate` impl is
`value.iter().all(|item| item.validate().is_ok())`. The holder field attr
becomes that validator's builder; the captured `actual: Vec<H>` clone per
`validate()` is the cost class of every capturing validator.

`errors.rs` gives the slot a dedicated per-item shape (map storage
`Vec<(usize, ItemFormFieldErrors)>`): `<field>_item_errors(index) ->
Option<&ItemFormFieldErrors>` and
`<field>_failing_items() -> impl Iterator<Item = (usize, &<Item>FormFieldErrors)> + '_`,
typed-index `error_for([Name(f), Index(i), ..])` routes to the item variant,
and the root is pushed in `failing_fields` only for whole-vec failures
(not duplicated for pure per-item failures). Issue key is
`validation.invalid` (via `validation_issue_key_for_kind`'s
`FormNestedListValidation` special case), consistent with single-nested.
`participates_in_field_errors` includes nested-list fields carrying
`#[koruma(nested)]` even without `each(...)` validators. Scalar `each(...)`
validators on the same field keep the existing element-error accessor.

### Typed Field Errors (backlog #6, M1)

`errors.rs` owns `generate_field_errors(original_input, fields)`, invoked from
`value_holder.rs` under `needs_koruma_derive` — the SAME gate that puts
`#[derive(Koruma)]` on the holder (NOT `koruma_options.is_some()`, which
would silently drop field-attr-only koruma forms). It emits:

- `<Name>FormFieldErrors`: one accessor per koruma-participating non-skipped
  field. Koruma only generates a top-level error
  getter for holder fields that carry koruma attrs, so the emitter filters on
  the exact predicate `value_holder.rs` uses to mirror attrs
  (synthetic-required OR field validators OR element validators OR newtype).
  Koruma's error structs are not `Clone`, so the map holds one
  `gpui_form::core::SharedError` handle (an `Arc`) and the accessors borrow
  from it. Only nested-list slots store their own per-item maps.
- `<Name>FormFieldError<'a>`: a borrowing enum, one variant per participating
  field, with `path()` and `issue_keys()` (the failed field-level validators'
  `validation.*` keys, mirrored from the holder's koruma attr list — the same
  getter-name computation koruma uses, the validator's label or the snake case
  of its last path segment). A single uniform `all()` method is NOT
  emitted: the per-field koruma validator enums are distinct types, so a
  per-variant return type cannot exist on one method; koruma's `all()`
  stays reachable through the variant payloads.
- the holder's `validate_fields()`: runs koruma `validate()` once and re-keys
  the result; `map.is_empty()` == `validate().is_ok()`.

Slot shapes mirror koruma's top-level getters: regular fields and
newtype-with-validators expose `&<Holder><Field>KorumaValidationError`;
`#[koruma(nested)]` fields expose `Option<&<Inner as ValidateExt>::Error>`;
bare newtypes expose the inner error directly (behind `Option` when the
holder field is option-wrapped). Inner failures (newtype `Inner`, nested)
report the generic `validation.invalid` key in `issue_keys()` — inner
validator kinds live on the inner type and are invisible to this crate.
`error_for`/`failing_fields` match on the FULL single-segment path, so
unknown and multi-segment paths return `None`. `failing_fields` agrees with
`error_for` at the root: a list slot pushes its `<field>` root path whenever
the slot is populated (plus one path per failing item index), so a combined
element + whole-`Vec` failure reports the root alongside the items instead of
dropping the whole-field error.

Generic source structs are excluded (the emitter returns an empty stream):
koruma's generated error types carry a subset of the source generics chosen
by usage analysis that cannot be reconstructed here. Generic koruma forms
keep compiling exactly as before, minus this opt-in surface.

`gpui-form-core::validation::FormFieldErrors` is the form-agnostic trait the
generated map implements (`is_empty`, `failing_paths`).

## Koruma Integration

`GpuiForm` can enable Koruma-aware holder generation even when the source
struct only contains field-level `#[koruma(...)]` attributes.

The derive layer:

- reads normalized validator metadata from `koruma-derive-core`
- propagates malformed `#[koruma(...)]` failures as compile errors:
  `parse_field` errors are collected in `expansion.rs`, combined
  into one `syn::Error`, and emitted via `to_compile_error()` before any
  holder is generated (a malformed attr must never silently drop the field's
  validators)
- mirrors validators into the holder type
- preserves labels, `full(...)`/`unwrapped(...)` targets and setter chains
- injects required-value behavior where holder optionality would otherwise lose
  source-model required semantics
- gates the exported metadata on the same flag: `expansion.rs` records
  `"RequiredValidation"` in the `FieldVariant` validations list only when the
  koruma path is active, so plain (non-koruma) forms never export a required
  rule their runtime cannot enforce

Under `koruma(fluent)` the holder additionally derives `KorumaAllDisplay` and
emits an i18n surface — `<FORM>_I18N_KEY_PREFIX`,
per-field `<FIELD>_LABEL_KEY`, `validation_issue_key`, and
`localized_validation_issue` backed by `rust_i18n::t!` — that resolves against
the consuming crate's `rust-i18n` backend.

## Inventory Integration

When the `inventory` feature is enabled:

1. `GpuiForm` emits one `GpuiFormShape` per derived struct.
1. Each field becomes a `FieldVariant` with behavior metadata from
   `gpui-form-codegen`.
1. Metadata includes validation rule identifiers, defaults, full value type
   paths, custom component UI paths, skipped-field information, and a
   `FieldLayout` built from the field's layout hints for downstream generators.
1. The `FieldLayout` is appended to the `FieldVariant` builder chain as
   `.with_layout(::gpui_form::schema::layout::FieldLayout::new()#section#label#description#placeholder#step#disabled#collapsible#columns.with_width(...))`
   (`columns = 0` is a spanned compile error at parse time).
   Layout hints on `#[gpui_form(skip)]` fields are ignored: the
   `FieldVariant`-construction `filter_map` returns `None` for skipped fields
   before any layout tokens are built, so no variant (and no layout) is emitted.

The shape-construction chain is emitted ONCE per form: it lives in the
`<Name>FormSchema::SHAPE` const (always emitted, built once in
`expansion.rs`), and the `inventory::submit!` registration (feature-gated)
references that const by name — `inventory::submit!` evaluates its value
inside a `static` initializer (`value: &{ <expr> }`), so a const path is a
legal value and no second copy of the chain is emitted. Naming one const is
the single-metadata-source contract made structural: nested/list (M3) and
dependency (M4) payloads cannot drift between the inventory surface and the
export because there is only one chain.

## Other Derives

### `SelectItem`

- implements `::gpui_kit::component::select::SelectItem`
- accepts `#[select_item(fluent)]` for enums that do not implement `Display`;
  emits `title()` bodies that resolve `"<enum_snake>.<variant_snake>"` through
  `rust_i18n::t!` and fall back to the variant name on a miss (the emitted
  tokens resolve against the consuming crate's `rust-i18n` backend, so that
  crate must host `rust_i18n::i18n!` at its root)

### `CustomComponentState`

- emits a `CustomComponentShape` impl directly for a state type
- defaults constructor wiring to `Self::new(window, cx)`
- optionally stores a component path for prototyping output

## Coordination Rules

When adding a component or attribute:

1. update parse-time option support in `gpui-form-codegen`
1. update holder behavior in this crate if optionality or conversion changes
1. update `gpui-form-schema` metadata emission
1. update `gpui-form-prototyping-core` generator support
1. update the matching page in `web/src/content/docs`

If the change also affects `InfiniteSelect`, update
`gpui-form-component-derive`, `gpui-form-component`, and their docs in the same
change.

## Tests

- targeted `GpuiForm` expansion tests live in
  `src/derives/gpui_form/tests.rs`
- compile-fail UI tests live under `tests/ui`
- `tests/serde_round_trip.rs` exercises the `serde` feature end-to-end (holder
  serde round-trip, `Option` fields, skipped-field holder, and `PartialEq`
  comparability). It is gated with `#![cfg(feature = "serde")]`, so it is
  excluded from the default-feature build that proves feature-OFF still compiles.
- `tests/form_state_dirty_without_serde.rs` is the UNGATED regression test that
  proves `FormState::is_dirty` compiles and behaves under DEFAULT features
  (no `serde`). It locks in the unconditional `PartialEq` derive on the holder;
  if `PartialEq` ever gets re-gated behind `serde`, this test stops compiling.
- `tests/field_path.rs` exercises the feature-#8 path type end-to-end (per-field
  ctors, skip exclusion, `Display`/`Deref`/`AsRef`/`into_path`, empty-form
  branch, distinct types per form). It is NOT gated — `FieldPath` is
  unconditional.
- `tests/form_state_facade.rs` exercises the M1 facade + path tables (touched
  lifecycle, reset semantics, `FIELD_COUNT`/`all_paths`/`field_index`
  round-trips, skipped-field exclusion, empty-form branch).
- `tests/patch_diff.rs` exercises the M1 patch (storage tri-state coverage:
  `WrappedOption`/`OriginallyOptional`/`Plain`, conversion fields, `apply_to`,
  declaration-order `changed_fields`). Deliberately not serde-gated.
- `tests/error_for.rs` exercises the koruma-gated typed error surface
  (field-attr-only koruma forms, struct-level koruma forms, newtype
  wrapper/bare getter shapes, `issue_keys`, the `FormFieldErrors` trait).
- `tests/field_level_state_without_serde.rs` is the R13 default-features
  regression test for the M1 emission (mirrors
  `form_state_dirty_without_serde.rs`): the facade/patch/error surface must
  compile and behave with the `serde` feature OFF.
- `tests/ui/error_for_koruma_pass.rs` is a trybuild pass fixture compiling the
  whole M1 surface (facade + patch + `error_for`) end-to-end in one binary.
- `tests/validation_cache.rs` exercises the M2 validation cache (fresh
  compute does not cache; `validate` stores and serves; the `state_mut`
  escape is caught by the snapshot comparison; resets invalidate even a
  matching snapshot; `sync_baseline` keeps the cache; `error_for` caches on
  miss) over both koruma enablement routes. Its hit-side contracts
  (core-hit-tests section) use a counting `#[validator]` whose only
  observable is a static call counter — revalidation is invisible to a
  plain form, so the counter is the oracle: one test pins zero revalidation
  on warm `error_for`/`validation()`/`is_valid` reads (and again after the
  cache is re-armed), one pins that a hit read does not disturb the cached
  snapshot (`hit_side_error_for_leaves_the_cached_snapshot_intact`), and
  one pins mutator→read ordering keeping hit-path verdicts accurate
  (`error_for_hit_reads_stay_accurate_across_mutator_ordering`).
- `tests/submit_state.rs` exercises the M2 submit alias (typed koruma error
  parameter on both koruma routes, `BoxError` on plain/empty forms,
  begin→finish(Err)→finish(Ok) transitions, stale-generation completions
  ignored, `SubmitAction` driving leaves the holder unchanged, and the
  submit gate composing with the facade cache).
- `tests/ui/submit_attr_pass.rs` is a trybuild pass fixture for the alias
  end-to-end; `tests/ui/submit_attr_takes_no_args.rs` and
  `tests/ui/async_validate_bad_args.rs` (+ `.stderr` snapshots) pin the
  parse-time rejections (`submit = foo`, `async_fn = 123`, bare `validate()`).
- `tests/schema_export.rs` exercises the M5 export end-to-end: the document
  carries nested/list (M3) and dependency (M4) metadata plus layout hints and
  skipped-field semantics, round-trips through serde_json, covers the
  empty-form branch, and the nested form exports its own schema. The
  token-level companion (`schema_export_reuses_the_inventory_shape_chain` in
  `src/derives/gpui_form/tests.rs`) pins that the export is unconditional
  (inventory-off) and reuses the registry shape chain.

- `tests/serde_round_trip.rs` (extended): rename, split
  `rename(serialize/deserialize)`, repeatable `alias`, `default = "fn"`,
  `skip_serializing_if`, struct `rename_all`/`deny_unknown_fields`,
  `skip_serializing`, patch wire-key mirroring, plus feature-off rejection;
  trybuild cases pin `flatten` rejection and serde-on-skip rejection.
- `tests/new_components.rs`: end-to-end schema export for date_picker ISO +
  expression bounds, textarea, radio, slider (int/float/negative/default),
  and custom introspection.
- `tests/phone_country_validation.rs`: dynamic US/FR sibling, `Option<Id>`
  fallback, plain `Id`, static region, required-presence interplay, and
  koruma-less structs gaining no validator.
- `tests/text_validators.rs`: `gpui_form::text` Slug/UUID plus
  koruma-collection Email/Url end-to-end with issue keys.
- `tests/list_nested.rs` / `tests/list_custom.rs` /
  `tests/list_reorder_and_touched.rs`: nested-list holder conversions and
  per-item errors, custom items, and insert/move/swap + per-item touched
  remapping through the facade; trybuild flipped to
  `list_item_nested_pass` / `list_item_custom_pass` (bare custom still fails).
- `tests/skipped_fields_lint.rs` (`#![deny(warnings)]`, 6 + 7 skipped
  fields): pins the unconditional `into_original` clippy allow.

## When To Update This Document

Update this file when:

- the expansion pipeline changes
- holder conversion behavior changes
- the holder derive list (`Clone`/`Debug`/`Default`/`Builder`/`Koruma` plus the
  unconditional `PartialEq`, plus the `serde` feature's
  `Serialize`/`Deserialize`) changes
- inventory or Koruma emission rules change
- macro responsibilities move between modules
- the generated `<Name>FormPath` shape changes (constructors, generics,
  trait impls, or the facade path convention)
- the layout-hint attribute set, `LayoutWidthMeta` parsing, or the emitted
  `.with_layout(...)` chain changes
