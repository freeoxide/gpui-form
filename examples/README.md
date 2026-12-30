# Examples

This directory is the canonical index for runnable `gpui-form` workspace
examples.

## some-lib

Source structs and enums that demonstrate the supported derive surface:

- basic input, number input, checkbox, switch, and select fields
- searchable select, date-picker conversion, and skipped-field workflows
- a three-level nested `InfiniteSelect` enum hierarchy
- a nested form (`component(nested)` `Address` composed into `PostEditor`)
  and a scalar-item repeated field (`component(list(item = input))` tags with
  `each(...)` element validators), covered by the `typed_paths` tests (composed
  `address.city` paths, typed `tags.2` item paths)
- field dependencies: `User.state` records `depends_on = country`, and
  `User.email` is conditionally required via
  `required_if = subscribe_newsletter`, which reports through the typed field
  errors
- Koruma validation wiring
- newtype-backed numeric validation
- `cfg_attr`-gated derive usage
- empty forms and date conversion

## prototyping

Generator example that walks `GpuiFormShape` inventory data and emits scaffolded
form files into `examples/prototyping/output`. Generated form titles use the
example app's active locale, and generated labels/descriptions resolve
through `rust_i18n::t!` keys listed in the emitted `<FORM>_I18N_KEYS` consts.

Run it with:

```sh
cargo run -p prototyping
```

## forms-demo

Standalone GPUI app with a `#[derive(GpuiForm)]` signup form that covers:

- a required text input, and a number input with range validation
- an email field that is optional until the newsletter checkbox makes it
  required (`required_if = newsletter`), and is checked as an email address
  when filled in
- searchable and plain selects over `#[select_item(fluent)]` enums, and a `state`
  select with `depends_on = country` that a country change resets (holder value
  and widget)
- checkbox and switch fields
- a newtype-backed invite code (`#[koruma(newtype)]`) whose `Inner` error maps
  to a localized key
- a `component(date_picker)` field bounded with `min = "1900-01-01"`
- a `#[gpui_form(skip)]` field that is absent from the holder and typed paths
- a nested `Address` form, with two app-owned inputs writing into
  `AddressFormValueHolder` and touched state tracked on `address_root()`
- a tags list with a new-tag input and add/remove buttons over
  `add_tags`/`remove_tags`/`tags_items`; `each(...)` failures show their
  failing indices

The window also has a standalone date picker and a multiple-mode file picker.

The app drives the generated `SignupFormState` facade. Text inputs are marked
touched on blur and on change, other components on change. Per-field errors come
from `error_for(&SignupFormPath::..)` and `issue_keys()`, and the footer shows
the locale, the dirty, changed, touched, valid and submitting state, submit
attempts, picked paths and the typed field paths.

- Submit drives the `SignupFormSubmission` tracker (`#[gpui_form(submit)]`)
  through `begin()`, a spawned `SubmitAction` future with simulated latency,
  and `finish()`. Failed attempts count too, the button is disabled while
  submitting, success syncs the baseline, and failures show localized
  `last_error` banners.
- A simulated availability check on the email field implements
  `AsyncFieldValidation` and ignores stale completions.
- "Save changes (touched only)" prints the patch filtered to touched fields.
- "Schema" toggles the exported `SignupFormSchema::schema()` document
  (component kinds, validations, dependencies, nested and list composition).
- EN/FR/中文 buttons switch the shared `gpui-form-i18n` locale, including
  validation messages and pluralized count text.

Run it with:

```sh
cargo run -p forms-demo
```

CI builds it in release on macOS and uploads the binary as the
`forms-demo-macos` artifact on every run except the nightly schedule.

## Localization

Each example crate owns its own `locales/{en,fr-FR,zh-CN}.yml` files plus
`rust_i18n::i18n!("locales", fallback = "en")` at its crate root. `t!` keys
are crate-local, so nothing is shared between them. Example apps switch the
locale through the `gpui-form-i18n` bridge helpers (`init`, `change_locale`);
generated and app rendering resolve text through `rust_i18n::t!` and
app-owned keys.
