# gpui-form User API Map

Use this reference for application code that consumes `gpui-form`. It lists
facade imports, component and attribute names, generated names, and pattern
skeletons. Install snippets, rules, and worked examples live in the docs pages
at `https://gpui-form.freeoxide.com/docs/<page>/` (source: `web/src/content/docs/<page>.md`). Do not
transcribe them here.

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui` |
| :------------------- | :--------- | :-------------------- |
| `0.11` (crates.io)   | `0.8.1`    | `0.3.9` (`gpui-pre`)  |
| `master` (git)       | `1.0.0`    | `0.3.0`             |

`master` also moves to `jiff` 1.0. Both need Rust 1.95.

The packages publish under `freeoxide-` names and the library is `gpui_form`.
The crates.io `gpui-form` package belongs to the original
`stayhydated/gpui-form` project, not this one. Features: `inventory`,
`serde`, `phone`, and `koruma` (`master` only). See <https://gpui-form.freeoxide.com/docs/installation/>.

A new project cannot resolve koruma 0.9, which `gpui-form` depends on, because
its only release, 0.9.0, is yanked. A `Cargo.lock` that already pins it still
builds. To start a new project on `master`, copy the repository's
`Cargo.lock`.

## Facade Imports

Prefer imports from `gpui_form`:

```rust
use gpui_form::{CustomComponentState, GpuiForm, InfiniteSelect, SelectItem};
```

Useful facade paths:

- `gpui_form::custom`
- `gpui_form::date_picker`
- `gpui_form::file_picker`
- `gpui_form::infinite_select`
- `gpui_form::numeric`
- `gpui_form::path` (pure field-path module from `gpui-form-core`)
- `gpui_form::phone` (parser-backed phone validation helpers; `phone` feature)
- `gpui_form::text` (pure slug/UUID helpers; `SlugValidation`/`UuidValidation`
  koruma validators behind the `koruma` feature)
- `gpui_form::state` (pure form-state module from `gpui-form-core`)
- `gpui_form::i18n` (rust-i18n locale bridge: `init`, `change_locale`,
  `localize_message`; built-in runtime copy ships en/fr-FR/zh-CN)
- `gpui_form::FieldPath` (typed field-path primitive; no feature flag)
- `gpui_form::FormFieldErrors` (generic per-form error-map contract; koruma forms)
- `gpui_form::FormState` (dirty tracking / reset / diff helper)
- `gpui_form::TouchedFields` (touched-field bitset composed by the generated
  `<Name>FormState` facade)
- `gpui_form::ValidationCache` (snapshot-compare validation-outcome cache
  composed by koruma-gated facades)
- `gpui_form::SubmitTracker`, `gpui_form::SubmitAction`,
  `gpui_form::submit` (headless submit lifecycle; `BoxError` default error)
- `gpui_form::AsyncFieldValidation` (executor-free async per-field
  validation contract; no `Send` bound)
- `gpui_form::custom_component_shape!`

## Supported Components and Attributes

Read the linked page for the options, type requirements, and `master`-only
marks before you use a name from these lists.

- Components (`component(...)`): `input`, `number_input`, `phone_input`,
  `checkbox`, `switch`, `select`, `infinite_select`, `date_picker`,
  `file_picker`, `textarea`, `radio`, `slider`, `custom`, `nested`, `list`.
  See <https://gpui-form.freeoxide.com/docs/components/>.
- Value attributes: `default`, `skip`, `type`, `from`, `into`. See
  <https://gpui-form.freeoxide.com/docs/components/>.
- Layout hints: `section`, `label`, `description`, `placeholder`, `width`,
  `step`, `disabled`, `collapsible`, `columns`. They are metadata and do not
  change rendering. See <https://gpui-form.freeoxide.com/docs/layout-hints/>.
- `serde(...)` on a field or struct. See
  <https://gpui-form.freeoxide.com/docs/persistence/>.
- `depends_on` and `required_if`. See
  <https://gpui-form.freeoxide.com/docs/dependencies/>.
- `validate(async_fn = <path>)` records the path as metadata; nothing runs it.
  See <https://gpui-form.freeoxide.com/docs/submit/>.
- Struct attributes: `empty`, `koruma`, `koruma(fluent)`, `submit`. See
  <https://gpui-form.freeoxide.com/docs/validation/> and
  <https://gpui-form.freeoxide.com/docs/submit/>.

## Generated Names

For a source struct named `UserProfile`:

```rust
UserProfileFormFields
UserProfileFormComponents
UserProfileFormValueHolder
UserProfileFormPath
UserProfileFormState
UserProfileFormPatch
UserProfileFormFieldErrors
UserProfileFormSubmission
UserProfileFormSchema
```

`UserProfileFormFieldErrors` exists on Koruma forms only, and
`UserProfileFormSubmission` needs `#[gpui_form(submit)]`.

Members, with the page that describes them:

- Paths: `<field>()`, `<field>_root()`, `<field>(index)`, `join`,
  `FIELD_NAMES`, `FIELD_COUNT`, `all_paths()`, `field_index()`,
  `path_for_index()`. <https://gpui-form.freeoxide.com/docs/field-paths/>
- Facade: `current`, `current_mut`, `touch`, `is_touched`, `touched_fields`,
  `is_field_dirty`, `changed_fields`, `patch`, `reset_field`,
  `reset_to_baseline`, `reset_to_baseline_keeping_touched`, `sync_baseline`.
  <https://gpui-form.freeoxide.com/docs/form-state/>
- Koruma forms: `validate`, `validation`, `is_valid`,
  `invalidate_validation`, `validate_field` on the facade, and
  `validate_fields`, `error_for`, `issue_keys` for typed errors.
  <https://gpui-form.freeoxide.com/docs/submit/> and <https://gpui-form.freeoxide.com/docs/validation/>
- Lists: `add_<field>`, `remove_<field>`, `insert_<field>`, `move_<field>`,
  `swap_<field>`, `<field>_items`, `<field>_items_mut` (holder only).
  <https://gpui-form.freeoxide.com/docs/nested-and-lists/>
- Nested and list errors: `<field>_errors()`, `<field>_element_error(index)`,
  `<field>_item_errors(index)`, `<field>_failing_items()`.
  <https://gpui-form.freeoxide.com/docs/nested-and-lists/>

## Select Pattern

```rust
use gpui_form::SelectItem;
use strum::{Display, EnumIter};

#[derive(Clone, Debug, Default, Display, EnumIter, PartialEq, SelectItem)]
pub enum Country {
    #[default]
    UnitedStates,
    France,
}
```

## Infinite Select Pattern

```rust
use gpui_form::{GpuiForm, InfiniteSelect};

#[derive(Clone, Debug, Default, InfiniteSelect, PartialEq)]
pub enum City {
    #[default]
    Paris,
    Lyon,
}

#[derive(Clone, Debug, InfiniteSelect, PartialEq)]
pub enum Country {
    France(City),
}

impl Default for Country {
    fn default() -> Self {
        Self::France(City::default())
    }
}

#[derive(Clone, Debug, Default, GpuiForm)]
pub struct LocationForm {
    #[gpui_form(component(infinite_select))]
    pub location: Country,
}
```

<https://gpui-form.freeoxide.com/docs/infinite-select/>

## Type Conversion Pattern

```rust
#[gpui_form(
    type = chrono::NaiveDate,
    from = to_form_date,
    into = to_model_timestamp,
    component(date_picker)
)]
pub birth_date: Option<Timestamp>,
```

<https://gpui-form.freeoxide.com/docs/components/> and <https://gpui-form.freeoxide.com/docs/dates-and-files/>

## Custom Component Pattern

```rust
gpui_form::custom_component_shape!(
    pub EmailInputShape,
    state = gpui_kit::component::input::InputState,
    new = gpui_kit::component::input::InputState::new,
    component = gpui_kit::component::input::Input,
);
```

<https://gpui-form.freeoxide.com/docs/custom-components/>

## Submit Pattern

```rust
#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(submit)]
pub struct Signup {
    #[gpui_form(component(input))]
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>::builder())]
    pub username: String,
}

let mut state = SignupFormState::new(SignupFormValueHolder::default());
state.validate();
let valid = state.is_valid();

let mut submission: SignupFormSubmission = gpui_form::SubmitTracker::new();
if submission.begin() {
    if !state.is_valid() {
        submission.finish(state.current().validate());
    } else {
        let result = save(&state.current()).await;
        submission.finish(result.map(|_: ()| ()));
        if submission.is_submit_successful() {
            state.sync_baseline();
        }
    }
}
```

<https://gpui-form.freeoxide.com/docs/submit/>

## Field Dependency Pattern

```rust
#[derive(GpuiForm)]
pub struct Signup {
    #[gpui_form(component(select(searchable)))]
    pub country: Option<Country>,

    #[gpui_form(component(select), depends_on = country)]
    pub state: Option<UsState>,

    #[gpui_form(component(switch))]
    pub subscribe: bool,

    #[gpui_form(component(input), required_if = subscribe)]
    pub email: Option<String>,
}
```

Read the conditional failure by path:

```rust
let errors = holder.validate_fields();
let error = errors.error_for(&SignupFormPath::email()).unwrap();
assert_eq!(error.issue_keys(), vec!["validation.required"]);
```

Clear the dependent value and its widget when the parent changes:

```rust
self.form.current_mut().state = None;
state_select.update(cx, |s, cx| s.set_selected_index(None, window, cx));
```

<https://gpui-form.freeoxide.com/docs/dependencies/>

## Touched-Only Patch Pattern

```rust
let touched: HashSet<String> = state
    .touched_fields()
    .iter()
    .map(|path| path.to_string())
    .collect();
let mut patch = state.patch();
if !touched.contains("state") {
    patch.state = None;
}
```

<https://gpui-form.freeoxide.com/docs/form-state/>
