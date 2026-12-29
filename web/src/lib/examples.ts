export const installSnippet = `[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"
freeoxide-gpui-form = "0.11"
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
