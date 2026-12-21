export const installSnippet = `[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"
freeoxide-gpui-form = "0.11"`;

export const quickStart = `use gpui_form::{GpuiForm, SelectItem};
use strum::{Display, EnumIter};

#[derive(Clone, Debug, Default, Display, EnumIter, PartialEq, SelectItem)]
pub enum Country {
    #[default]
    UnitedStates,
    France,
    Japan,
}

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
}`;

export const profileLines = [
  { code: "#[derive(Clone, Debug, Default, GpuiForm)]\npub struct UserProfile {" },
  { field: "username", code: "    #[gpui_form(component(input))]\n    pub username: Option<String>," },
  { field: "age", code: "    #[gpui_form(component(number_input))]\n    pub age: Option<u32>," },
  {
    field: "country",
    code: "    #[gpui_form(component(select), default = Country::France)]\n    pub country: Country,",
  },
  { field: "subscribe", code: "    #[gpui_form(component(checkbox))]\n    pub subscribe: bool," },
  { code: "}" },
] as const;

export const generated = [
  {
    value: "fields",
    label: "FormFields",
    text: "One GPUI entity per field that needs one. Value-only controls such as checkboxes are left out.",
    href: "/docs/quick-start/",
    code: `pub struct UserProfileFormFields {
    pub username_input: Entity<InputState>,
    pub age_number_input: Entity<InputState>,
    pub country_select: Entity<SelectState<Vec<Country>>>,
}`,
  },
  {
    value: "components",
    label: "FormComponents",
    text: "A constructor for each of those entities, with input filters and select options already set.",
    href: "/docs/components/",
    code: `impl UserProfileFormComponents {
    pub fn username_input(window: &mut Window, cx: &mut Context<InputState>) -> InputState;
    pub fn age_number_input(window: &mut Window, cx: &mut Context<InputState>) -> InputState;
    pub fn country_select(
        window: &mut Window,
        cx: &mut Context<SelectState<Vec<Country>>>,
    ) -> SelectState<Vec<Country>>;
}`,
  },
  {
    value: "holder",
    label: "FormValueHolder",
    text: "The plain data being edited. It converts from and back into your struct.",
    href: "/docs/form-state/",
    code: `pub struct UserProfileFormValueHolder {
    pub username: Option<String>,
    pub age: Option<u32>,
    pub country: Country,
    pub subscribe: bool,
}

impl From<UserProfile> for UserProfileFormValueHolder;
impl From<UserProfileFormValueHolder> for UserProfile;`,
  },
  {
    value: "path",
    label: "FormPath",
    text: "One constructor per field, so errors, dirty checks, and focus never rely on field-name strings.",
    href: "/docs/field-paths/",
    code: `impl UserProfileFormPath {
    pub const FIELD_NAMES: &'static [&'static str] = &["username", "age", "country", "subscribe"];

    pub fn username() -> Self;
    pub fn age() -> Self;
    pub fn country() -> Self;
    pub fn subscribe() -> Self;
}`,
  },
  {
    value: "state",
    label: "FormState",
    text: "A baseline, a current value, and touched tracking, keyed by those paths.",
    href: "/docs/form-state/",
    code: `impl UserProfileFormState {
    pub fn new(holder: UserProfileFormValueHolder) -> Self;
    pub fn is_dirty(&self) -> bool;
    pub fn changed_fields(&self) -> Vec<UserProfileFormPath>;
    pub fn patch(&self) -> UserProfileFormPatch;
    pub fn touch(&mut self, field: &UserProfileFormPath);
    pub fn reset_to_baseline(&mut self);
    pub fn sync_baseline(&mut self);
}`,
  },
] as const;

export const wiring = `let username_input = cx.new(|cx| {
    UserProfileFormComponents::username_input(window, cx)
});

let subscription = cx.subscribe_in(
    &username_input,
    window,
    Self::on_username_input_event,
);`;

export const saving = `let holder = UserProfileFormValueHolder::from(profile);
let mut state = UserProfileFormState::new(holder);

state.current_mut().username = Some("ada".into());

if state.is_dirty() {
    let profile = UserProfile::from(state.current().clone());
    save(profile);
    state.sync_baseline();
}`;

export const versionColumns = ["Feature", "0.11 on crates.io", "master"];

export const versionRows = [
  ["GPUI", "gpui-pre 0.3.9", "gpui 0.3.0"],
  ["gpui-kit", "0.8.1", "1.0.0"],
  ["Text, number, select, date, file, and phone inputs", "Yes", "Yes"],
  ["Nested forms and scalar lists", "Yes", "Yes"],
  ["textarea, radio, slider", "No", "Yes"],
  ["Lists of nested or custom items", "No", "Yes"],
  ["Serde attribute passthrough", "No", "Yes"],
  ["Wizard steps in layout hints", "No", "Yes"],
];
