export const installNote =
  "Until the next release, depend on the master branch from git. The crates.io release, 0.11.0, does not resolve in a new project because its koruma 0.9 dependency is yanked.";

export const installSnippet = `[dependencies]
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form" }
strum = { version = "0.28", features = ["derive"] }`;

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
