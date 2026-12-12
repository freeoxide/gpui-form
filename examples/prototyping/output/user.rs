use ::some_lib::structs::user::*;
use ::gpui::{Subscription, div};
use ::gpui::prelude::FluentBuilder as _;
use ::gpui_form::runtime::date_picker::{DatePicker, DatePickerEvent, DatePickerState};
use ::gpui_kit::component::ActiveTheme as _;
use ::gpui_kit::component::checkbox::Checkbox;
use ::gpui_kit::component::form::field;
use ::gpui_kit::component::input::{
    Input, InputEvent, InputState, NumberInput, NumberInputEvent, StepAction,
};
use ::gpui_kit::component::select::{SearchableVec, Select, SelectEvent, SelectState};
use ::gpui_kit::component::switch::Switch;
/// i18n keys this scaffold resolves via `::rust_i18n::t!`; declare
/// them in the consumer crate's `locales/` for en, fr-FR and zh-CN.
/// - user.username_description
/// - user.email_description
/// - user.age_label
/// - user.age_description
/// - user.balance_label
/// - user.balance_description
/// - user.debt_label
/// - user.debt_description
/// - user.subscribe_newsletter_label
/// - user.subscribe_newsletter_description
/// - user.preferred_label
/// - user.preferred_description
/// - user.country_label
/// - user.country_description
/// - user.state_label
/// - user.state_description
/// - user.birth_date_label
/// - user.birth_date_description
#[allow(dead_code)]
pub const USER_I18N_KEYS: &[&str] = &[
    "user.username_description",
    "user.email_description",
    "user.age_label",
    "user.age_description",
    "user.balance_label",
    "user.balance_description",
    "user.debt_label",
    "user.debt_description",
    "user.subscribe_newsletter_label",
    "user.subscribe_newsletter_description",
    "user.preferred_label",
    "user.preferred_description",
    "user.country_label",
    "user.country_description",
    "user.state_label",
    "user.state_description",
    "user.birth_date_label",
    "user.birth_date_description",
];
use ::gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement as _, Render, Styled, Window,
};
use ::gpui_kit::component::Disableable as _;
use ::gpui_kit::base::StyledExt as _;
use ::gpui_kit::component::separator::Separator;
use ::gpui_kit::component::form::v_form;
use ::gpui_kit::component::v_flex;
use ::some_lib::structs::form_action::FormAction;
const CONTEXT: &str = "UserForm";
fn localize(cx: &impl ::std::borrow::Borrow<App>, key: &str) -> String {
    crate::i18n::localize_message(cx, key)
}
pub struct UserForm {
    current_data: UserFormValueHolder,
    fields: UserFormFields,
    focus_handle: FocusHandle,
    _subscriptions: Vec<Subscription>,
}
impl Focusable for UserForm {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
impl UserForm {
    fn on_username_input_event(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(_cx).value();
                self.current_data.username = if text.is_empty() {
                    None
                } else {
                    text.parse::<String>().ok()
                };
            }
            _ => {}
        }
    }
    fn on_email_input_event(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(_cx).value();
                self.current_data.email = if text.is_empty() {
                    None
                } else {
                    text.parse::<String>().ok()
                };
            }
            _ => {}
        }
    }
    fn on_age_input_event(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(_cx).value();
                self.current_data.age = text.parse::<u32>().ok();
            }
            _ => {}
        }
    }
    fn on_age_number_input_event(
        &mut self,
        this: &Entity<InputState>,
        event: &NumberInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            NumberInputEvent::Step(step_action) => {
                match step_action {
                    StepAction::Decrement => {
                        let new_value = self
                            .current_data
                            .age
                            .unwrap_or_default()
                            .saturating_sub(1);
                        self.current_data.age = Some(new_value);
                        this.update(
                            cx,
                            |input, cx| {
                                input.set_value(new_value.to_string(), window, cx);
                            },
                        );
                    }
                    StepAction::Increment => {
                        let new_value = self
                            .current_data
                            .age
                            .unwrap_or_default()
                            .saturating_add(1);
                        self.current_data.age = Some(new_value);
                        this.update(
                            cx,
                            |input, cx| {
                                input.set_value(new_value.to_string(), window, cx);
                            },
                        );
                    }
                }
            }
        }
    }
    fn on_balance_input_event(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(_cx).value();
                self.current_data.balance = text.parse().ok();
            }
            _ => {}
        }
    }
    fn on_balance_number_input_event(
        &mut self,
        this: &Entity<InputState>,
        event: &NumberInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            NumberInputEvent::Step(step_action) => {
                match step_action {
                    StepAction::Decrement => {
                        let new_value = self
                            .current_data
                            .balance
                            .unwrap_or_default()
                            .saturating_sub(1u8.into());
                        self.current_data.balance = Some(new_value.into());
                        this.update(
                            cx,
                            |input, cx| {
                                input.set_value(new_value.to_string(), window, cx);
                            },
                        );
                    }
                    StepAction::Increment => {
                        let new_value = self
                            .current_data
                            .balance
                            .unwrap_or_default()
                            .saturating_add(1u8.into());
                        self.current_data.balance = Some(new_value.into());
                        this.update(
                            cx,
                            |input, cx| {
                                input.set_value(new_value.to_string(), window, cx);
                            },
                        );
                    }
                }
            }
        }
    }
    fn on_debt_input_event(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(_cx).value();
                self.current_data.debt = text.parse().ok();
            }
            _ => {}
        }
    }
    fn on_debt_number_input_event(
        &mut self,
        this: &Entity<InputState>,
        event: &NumberInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            NumberInputEvent::Step(step_action) => {
                match step_action {
                    StepAction::Decrement => {
                        let new_value = self
                            .current_data
                            .debt
                            .unwrap_or_default()
                            .saturating_sub(1u8.into());
                        self.current_data.debt = Some(new_value.into());
                        this.update(
                            cx,
                            |input, cx| {
                                input.set_value(new_value.to_string(), window, cx);
                            },
                        );
                    }
                    StepAction::Increment => {
                        let new_value = self
                            .current_data
                            .debt
                            .unwrap_or_default()
                            .saturating_add(1u8.into());
                        self.current_data.debt = Some(new_value.into());
                        this.update(
                            cx,
                            |input, cx| {
                                input.set_value(new_value.to_string(), window, cx);
                            },
                        );
                    }
                }
            }
        }
    }
    fn on_preferred_select_event(
        &mut self,
        _this: &Entity<SelectState<Vec<PreferredLanguage>>>,
        event: &SelectEvent<Vec<PreferredLanguage>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            SelectEvent::Confirm(value) => {
                if let Some(value) = value {
                    self.current_data.preferred = value.clone();
                }
            }
        }
    }
    fn on_country_select_event(
        &mut self,
        _this: &Entity<SelectState<SearchableVec<EnumCountry>>>,
        event: &SelectEvent<SearchableVec<EnumCountry>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            SelectEvent::Confirm(value) => {
                self.current_data.country = value.clone();
                self.current_data.state = ::core::option::Option::None;
            }
        }
    }
    fn on_state_select_event(
        &mut self,
        _this: &Entity<SelectState<Vec<EnumUsState>>>,
        event: &SelectEvent<Vec<EnumUsState>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        match event {
            SelectEvent::Confirm(value) => {
                self.current_data.state = value.clone();
            }
        }
    }
    fn on_birth_date_date_picker_event(
        &mut self,
        _this: &Entity<DatePickerState>,
        event: &DatePickerEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        match event {
            DatePickerEvent::Change(date) => {
                self.current_data.birth_date = date
                    .and_then(::gpui_form::runtime::date_picker::parse_form_date);
            }
        }
    }
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let current_data = UserFormValueHolder::default();
        let username_input = cx.new(|cx| UserFormComponents::username_input(window, cx));
        let email_input = cx.new(|cx| UserFormComponents::email_input(window, cx));
        let age_number_input = cx
            .new(|cx| UserFormComponents::age_number_input(window, cx));
        let balance_number_input = cx
            .new(|cx| UserFormComponents::balance_number_input(window, cx));
        let debt_number_input = cx
            .new(|cx| UserFormComponents::debt_number_input(window, cx));
        let preferred_select = cx
            .new(|cx| UserFormComponents::preferred_select(window, cx));
        let country_select = cx.new(|cx| UserFormComponents::country_select(window, cx));
        let state_select = cx.new(|cx| UserFormComponents::state_select(window, cx));
        let birth_date_date_picker = cx
            .new(|cx| UserFormComponents::birth_date_date_picker(window, cx));
        let mut _subscriptions = vec![
            cx.subscribe_in(& username_input, window, Self::on_username_input_event), cx
            .subscribe_in(& email_input, window, Self::on_email_input_event), cx
            .subscribe_in(& age_number_input, window, Self::on_age_input_event), cx
            .subscribe_in(& age_number_input, window, Self::on_age_number_input_event),
            cx.subscribe_in(& balance_number_input, window,
            Self::on_balance_input_event), cx.subscribe_in(& balance_number_input,
            window, Self::on_balance_number_input_event), cx.subscribe_in(&
            debt_number_input, window, Self::on_debt_input_event), cx.subscribe_in(&
            debt_number_input, window, Self::on_debt_number_input_event), cx
            .subscribe_in(& preferred_select, window, Self::on_preferred_select_event),
            cx.subscribe_in(& country_select, window, Self::on_country_select_event), cx
            .subscribe_in(& state_select, window, Self::on_state_select_event), cx
            .subscribe_in(& birth_date_date_picker, window,
            Self::on_birth_date_date_picker_event)
        ];
        if let Some(value) = current_data.username.as_ref() {
            username_input
                .update(
                    cx,
                    |state, cx| {
                        state.set_value(value.to_string(), window, cx);
                    },
                );
        }
        if let Some(value) = current_data.email.as_ref() {
            email_input
                .update(
                    cx,
                    |state, cx| {
                        state.set_value(value.to_string(), window, cx);
                    },
                );
        }
        if let Some(value) = current_data.age.as_ref() {
            age_number_input
                .update(
                    cx,
                    |state, cx| {
                        state.set_value(value.to_string(), window, cx);
                    },
                );
        }
        if let Some(value) = current_data.balance.as_ref() {
            balance_number_input
                .update(
                    cx,
                    |state, cx| {
                        state.set_value(value.to_string(), window, cx);
                    },
                );
        }
        if let Some(value) = current_data.debt.as_ref() {
            debt_number_input
                .update(
                    cx,
                    |state, cx| {
                        state.set_value(value.to_string(), window, cx);
                    },
                );
        }
        if let Some(value) = current_data.birth_date.as_ref() {
            birth_date_date_picker
                .update(
                    cx,
                    |state, cx| {
                        state.set_date(value.to_string().parse().ok(), window, cx);
                    },
                );
        }
        Self {
            current_data,
            fields: UserFormFields {
                username_input,
                email_input,
                age_number_input,
                balance_number_input,
                debt_number_input,
                preferred_select,
                country_select,
                state_select,
                birth_date_date_picker,
            },
            focus_handle: cx.focus_handle(),
            _subscriptions,
        }
    }
    fn reset_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        *self = Self::new(window, cx);
        cx.notify();
    }
    fn submit_payload(&self) -> Result<UserFormValueHolder, String> {
        match self.current_data.validate() {
            Ok(_) => Ok(self.current_data.clone()),
            Err(error) => Err(format!("{error:?}")),
        }
    }
    fn submit_button(
        &self,
        cx: &mut Context<Self>,
        label: impl Into<::gpui::SharedString>,
        on_submit: impl Fn(
            Result<UserFormValueHolder, String>,
            &mut Window,
            &mut Context<Self>,
        ) + 'static,
    ) -> ::gpui_kit::component::button::Button {
        ::gpui_kit::component::button::Button::new(
                format!("{}-submit-button", "user-form"),
            )
            .label(label)
            .disabled(self.current_data.validate().is_err())
            .on_click(
                cx
                    .listener(move |this, _, window, cx| {
                        on_submit(this.submit_payload(), window, cx);
                    }),
            )
    }
    fn reset_button(
        &self,
        cx: &mut Context<Self>,
        label: impl Into<::gpui::SharedString>,
    ) -> ::gpui_kit::component::button::Button {
        ::gpui_kit::component::button::Button::new(
                format!("{}-reset-button", "user-form"),
            )
            .label(label)
            .on_click(
                cx
                    .listener(|this, _, window, cx| {
                        this.reset_form(window, cx);
                    }),
            )
    }
    fn action_buttons(
        &self,
        cx: &mut Context<Self>,
        on_submit: impl Fn(
            Result<UserFormValueHolder, String>,
            &mut Window,
            &mut Context<Self>,
        ) + 'static,
    ) -> impl IntoElement {
        div()
            .flex()
            .gap_2()
            .child(
                self.submit_button(cx, localize(cx, FormAction::Submit.key()), on_submit),
            )
            .child(self.reset_button(cx, localize(cx, FormAction::Reset.key())))
    }
}
impl Render for UserForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let validation_errors = self.current_data.validate().err();
        v_flex()
            .key_context(CONTEXT)
            .id("user-form")
            .size_full()
            .p_4()
            .justify_start()
            .gap_3()
            .child(v_flex().text_lg().font_semibold().child(localize(cx, "user_label")))
            .child(Separator::horizontal())
            .child(
                v_form()
                    .child(field().label("Account"))
                    .child(
                        field()
                            .label("Username")
                            .description_fn({
                                let description = {
                                    let key: &str = "user.username_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Username".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                let error = {
                                    validation_errors
                                        .as_ref()
                                        .and_then(|e| {
                                            let errs = e.username().all();
                                            if errs.is_empty() {
                                                None
                                            } else {
                                                Some(
                                                    errs
                                                        .iter()
                                                        .map(|v| format!("{v:?}"))
                                                        .collect::<Vec<_>>()
                                                        .join("\n"),
                                                )
                                            }
                                        })
                                };
                                let error_color = cx.theme().danger;
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                        .when(
                                            error.is_some(),
                                            |this| {
                                                this.child(
                                                    div()
                                                        .text_color(error_color)
                                                        .child(error.clone().unwrap_or_default()),
                                                )
                                            },
                                        )
                                }
                            })
                            .child(Input::new(&self.fields.username_input)),
                    )
                    .child(
                        field()
                            .label("Email address")
                            .description_fn({
                                let description = {
                                    let key: &str = "user.email_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Email".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                let error = {
                                    validation_errors
                                        .as_ref()
                                        .and_then(|e| {
                                            let errs = e.email().all();
                                            if errs.is_empty() {
                                                None
                                            } else {
                                                Some(
                                                    errs
                                                        .iter()
                                                        .map(|v| format!("{v:?}"))
                                                        .collect::<Vec<_>>()
                                                        .join("\n"),
                                                )
                                            }
                                        })
                                };
                                let error_color = cx.theme().danger;
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                        .when(
                                            error.is_some(),
                                            |this| {
                                                this.child(
                                                    div()
                                                        .text_color(error_color)
                                                        .child(error.clone().unwrap_or_default()),
                                                )
                                            },
                                        )
                                }
                            })
                            .child(Input::new(&self.fields.email_input)),
                    )
                    .child(field().label("Financial"))
                    .child(
                        field()
                            .label({
                                let key: &str = "user.age_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Age".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.age_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Age".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                let error = {
                                    validation_errors
                                        .as_ref()
                                        .and_then(|e| {
                                            let errs = e.age().all();
                                            if errs.is_empty() {
                                                None
                                            } else {
                                                Some(
                                                    errs
                                                        .iter()
                                                        .map(|v| format!("{v:?}"))
                                                        .collect::<Vec<_>>()
                                                        .join("\n"),
                                                )
                                            }
                                        })
                                };
                                let error_color = cx.theme().danger;
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                        .when(
                                            error.is_some(),
                                            |this| {
                                                this.child(
                                                    div()
                                                        .text_color(error_color)
                                                        .child(error.clone().unwrap_or_default()),
                                                )
                                            },
                                        )
                                }
                            })
                            .child(NumberInput::new(&self.fields.age_number_input)),
                    )
                    .child(
                        field()
                            .label({
                                let key: &str = "user.balance_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Balance".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.balance_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Balance".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                let error = {
                                    validation_errors
                                        .as_ref()
                                        .and_then(|e| {
                                            let errs = e.balance().all();
                                            if errs.is_empty() {
                                                None
                                            } else {
                                                Some(
                                                    errs
                                                        .iter()
                                                        .map(|v| format!("{v:?}"))
                                                        .collect::<Vec<_>>()
                                                        .join("\n"),
                                                )
                                            }
                                        })
                                };
                                let error_color = cx.theme().danger;
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                        .when(
                                            error.is_some(),
                                            |this| {
                                                this.child(
                                                    div()
                                                        .text_color(error_color)
                                                        .child(error.clone().unwrap_or_default()),
                                                )
                                            },
                                        )
                                }
                            })
                            .child(NumberInput::new(&self.fields.balance_number_input)),
                    )
                    .child(
                        field()
                            .label({
                                let key: &str = "user.debt_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Debt".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.debt_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Debt".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                let error = {
                                    validation_errors
                                        .as_ref()
                                        .and_then(|e| {
                                            let errs = e.debt().all();
                                            if errs.is_empty() {
                                                None
                                            } else {
                                                Some(
                                                    errs
                                                        .iter()
                                                        .map(|v| format!("{v:?}"))
                                                        .collect::<Vec<_>>()
                                                        .join("\n"),
                                                )
                                            }
                                        })
                                };
                                let error_color = cx.theme().danger;
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                        .when(
                                            error.is_some(),
                                            |this| {
                                                this.child(
                                                    div()
                                                        .text_color(error_color)
                                                        .child(error.clone().unwrap_or_default()),
                                                )
                                            },
                                        )
                                }
                            })
                            .child(NumberInput::new(&self.fields.debt_number_input)),
                    )
                    .child(
                        field()
                            .label({
                                let key: &str = "user.subscribe_newsletter_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Subscribe Newsletter".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.subscribe_newsletter_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Subscribe Newsletter".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                }
                            })
                            .child(
                                Checkbox::new("subscribe-newsletter-checkbox")
                                    .checked(self.current_data.subscribe_newsletter)
                                    .on_click(
                                        cx
                                            .listener(|v, _, _, _| {
                                                v.current_data.subscribe_newsletter = !v
                                                    .current_data
                                                    .subscribe_newsletter;
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        field()
                            .label("Enable notifications")
                            .description_fn({
                                let description = "Toggles whether we email you product updates"
                                    .to_string();
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                }
                            })
                            .child(
                                Switch::new("enable-notifications-switch")
                                    .checked(self.current_data.enable_notifications)
                                    .on_click(
                                        cx
                                            .listener(move |v, checked, _, cx| {
                                                v.current_data.enable_notifications = *checked;
                                                cx.notify();
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        field()
                            .label({
                                let key: &str = "user.preferred_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Preferred".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.preferred_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Preferred".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                }
                            })
                            .child(Select::new(&self.fields.preferred_select)),
                    )
                    .child(
                        field()
                            .label({
                                let key: &str = "user.country_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Country".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.country_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Country".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                }
                            })
                            .child(Select::new(&self.fields.country_select)),
                    )
                    .child(
                        field()
                            .label({
                                let key: &str = "user.state_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "State".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.state_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "State".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                }
                            })
                            .child(Select::new(&self.fields.state_select)),
                    )
                    .child(field().label("Advanced"))
                    .child(
                        field()
                            .label({
                                let key: &str = "user.birth_date_label";
                                let translated = ::rust_i18n::t!(key);
                                if &*translated == key {
                                    "Birth Date".to_string()
                                } else {
                                    translated.into_owned()
                                }
                            })
                            .description_fn({
                                let description = {
                                    let key: &str = "user.birth_date_description";
                                    let translated = ::rust_i18n::t!(key);
                                    if &*translated == key {
                                        "Birth Date".to_string()
                                    } else {
                                        translated.into_owned()
                                    }
                                };
                                move |_, _| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().child(description.clone()))
                                }
                            })
                            .child(DatePicker::new(&self.fields.birth_date_date_picker)),
                    )
                    .child(
                        field()
                            .label_indent(false)
                            .child(
                                self
                                    .action_buttons(
                                        cx,
                                        |payload, _, _| {
                                            let _ = payload;
                                        },
                                    ),
                            ),
                    ),
            )
            .child(Separator::horizontal())
            .child({
                let mut form_state = ::gpui_form::FormState::new(
                    UserFormValueHolder::default(),
                );
                form_state.replace_current(self.current_data.clone());
                format!("form_state.is_dirty: {}", form_state.is_dirty())
            })
            .child(
                format!(
                    "field_paths: {}", vec![UserFormPath::username().to_string(),
                    UserFormPath::email().to_string(), UserFormPath::age().to_string(),
                    UserFormPath::balance().to_string(), UserFormPath::debt()
                    .to_string(), UserFormPath::subscribe_newsletter().to_string(),
                    UserFormPath::enable_notifications().to_string(),
                    UserFormPath::preferred().to_string(), UserFormPath::country()
                    .to_string(), UserFormPath::state().to_string(),
                    UserFormPath::birth_date().to_string()] .join(", ")
                ),
            )
            .child(format!("value_holder: {:?}", self.current_data))
            .child(
                format!(
                    "into_original: incomplete; present_fields_json: {}", self
                    .current_data.present_fields_json()
                ),
            )
    }
}
