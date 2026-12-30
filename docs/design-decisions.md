# Design decisions

The rules behind the generated form state, validation and submit types. The architecture notes and `remaining-work-plan.md` cite them by number.

| ID | Decision | Reason |
|----|----------|--------|
| D1 | `FormState<H>` stays frozen: no new fields, bounds or methods. Per-form state is a generated `<Name>FormState` facade over core primitives, and each primitive works on its own. | `FormState<H>` is published, and `current_mut()` hands out `&mut H`, so state kept inside it could go stale unseen. |
| D2 | Holders never gain touched, dirty, error or submit fields, or serde for them. Generated code references only `::gpui_form::…` paths for new runtime types, which are written by hand in `gpui-form-core` or `gpui-form-component`. | Session state would corrupt save and restore, and every new crate in generated code becomes a direct dependency for each user. |
| D3 | Koruma is the only validation engine. `error_for`, `field_errors` and `validate_fields` are generated bridges over its typed error structs. Error maps keyed by `String` are rejected. | Koruma already reports every error per field. String keys lose the typing that `FieldPath` adds. |
| D4 | Touched tracking follows blur for the input family. Other components mark a field touched when its value changes. | Only the input family reports blur the same way. |
| D5 | The derive generates state and metadata. Subscriptions, blur hooks and change handlers belong to the app or the prototyping scaffold. | GPUI panics when an entity is updated again during its own update, and a generated handler would do that easily. |
| D6 | The validation cache is fresh only while the current value equals the validated snapshot. | It stays correct when callers change the value through `current_mut()`. |
| D7 | `SubmitTracker` is headless and has a generation guard. Forms expose it through the opt-in `#[gpui_form(submit)]` alias. | A completion that arrives after a reset or a second submit must not overwrite newer state. |
| D8 | Path segments are `enum PathSegment { Name(&'static str), Index(usize) }`. Formatted strings such as `format!("tags.{}", i)` are rejected. | List items need an index, and a formatted string cannot be checked. |
| D9 | A breaking change takes a minor version while the crates are on 0.x. A new facade feature is added only for a new optional dependency. | Each feature multiplies the build combinations to test. |
| D10 | There is no separate partial holder type. | `<Name>FormPatch` already tells unchanged, cleared and set apart. |

## Out of scope

- A `watch()` layer or per-field render control. GPUI has entity observation and coalesced renders.
- Field mount and unmount hooks. The app view creates and owns all field entities up front.
- Drag to reorder. It is widget work, and the holders provide `move_*` and `swap_*`.
- A rule engine or expression language for cross-field checks. Each rule becomes a generated koruma validator.
