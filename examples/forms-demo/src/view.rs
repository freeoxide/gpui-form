use ::gpui::{
    Context, Div, Entity, Hsla, InteractiveElement as _, IntoElement as _, MouseButton,
    ParentElement as _, Styled as _, div,
};
use gpui_form::runtime::date_picker::DatePicker;
use gpui_form::runtime::file_picker::FilePicker;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    form::{Field, field},
    h_flex,
    input::{Input, InputState},
    select::Select,
    switch::Switch,
    v_flex, *,
};
use gpui_kit::*;
use rust_i18n::t;
use unic_langid::LanguageIdentifier;

use crate::{EmailCheck, FormsDemo, SignupFormFieldErrors, SignupFormPath, SignupFormValueHolder};

impl FormsDemo {
    pub(crate) fn header(&self, cx: &mut Context<Self>) -> Div {
        h_flex()
            .justify_between()
            .items_center()
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_lg()
                            .font_semibold()
                            .child(t!("app.title").to_string()),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(t!("app.subtitle").to_string()),
                    ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(t!("app.locale_hint").to_string()),
                    )
                    .child(self.locale_button("locale-en", "EN", "en", cx))
                    .child(self.locale_button("locale-fr", "FR", "fr-FR", cx))
                    .child(self.locale_button("locale-zh", "中文", "zh-CN", cx)),
            )
    }

    fn locale_button(
        &self,
        id: &'static str,
        label: &'static str,
        lang: &'static str,
        cx: &mut Context<Self>,
    ) -> Button {
        let active = rust_i18n::locale().to_string() == lang;
        let mut button = Button::new(id).label(label).small();
        if active {
            button = button.primary();
        }
        let root_focus = self.focus_handle.clone();
        button.on_click(cx.listener(move |_, _, window, cx| {
            // why: gpui-kit buttons take focus on mouse-down, so refocus the root to fire the input's blur/touched (github.com/longbridge/gpui-kit/issues/3183).
            root_focus.focus(window, cx);
            let lang_id: LanguageIdentifier = lang.parse().expect("valid language id");
            let _ = gpui_form::i18n::change_locale(cx, lang_id);
            cx.notify();
        }))
    }

    // why: gpui-kit's Input padded wrapper tracks a separate frame-focus handle, so border clicks miss the editor (github.com/longbridge/gpui-kit/issues/3183).
    pub(crate) fn click_to_focus(&self, state: &Entity<InputState>) -> Div {
        let state = state.clone();
        div()
            .w_full()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                state.update(cx, |state, cx| state.focus(window, cx));
            })
    }

    pub(crate) fn username_field(&self, locale: &str, danger: Hsla) -> Field {
        let error = self.localized_path_error(locale, &SignupFormPath::username());
        error_field(
            t!(SignupFormValueHolder::USERNAME_LABEL_KEY).to_string(),
            error,
            danger,
        )
        .child(
            self.click_to_focus(&self.fields.username_input)
                .child(Input::new(&self.fields.username_input)),
        )
    }

    pub(crate) fn email_field(&self, locale: &str, danger: Hsla) -> Field {
        let email_error = self.localized_path_error(locale, &SignupFormPath::email());
        let email_async = match &self.email_check {
            EmailCheck::Pending => Some(t!("app.checking").to_string()),
            EmailCheck::Failed(key) => Some(t!(*key, locale = locale).to_string()),
            EmailCheck::Idle => None,
        };

        field()
            .label(t!(SignupFormValueHolder::EMAIL_LABEL_KEY).to_string())
            .description_fn(move |_, _| match (&email_error, &email_async) {
                (Some(error), _) => div()
                    .text_color(danger)
                    .child(error.clone())
                    .into_any_element(),
                (None, Some(async_state)) => div().child(async_state.clone()).into_any_element(),
                (None, None) => div().into_any_element(),
            })
            .child(
                self.click_to_focus(&self.fields.email_input)
                    .child(Input::new(&self.fields.email_input)),
            )
    }

    pub(crate) fn select_fields(&self) -> [Field; 3] {
        [
            field()
                .label(t!(SignupFormValueHolder::COUNTRY_LABEL_KEY).to_string())
                .child(Select::new(&self.fields.country_select)),
            field()
                .label(t!(SignupFormValueHolder::STATE_LABEL_KEY).to_string())
                .child(Select::new(&self.fields.state_select)),
            field()
                .label(t!(SignupFormValueHolder::LANGUAGE_LABEL_KEY).to_string())
                .child(Select::new(&self.fields.language_select)),
        ]
    }

    pub(crate) fn newsletter_field(&self, cx: &mut Context<Self>) -> Field {
        field()
            .label(t!(SignupFormValueHolder::NEWSLETTER_LABEL_KEY).to_string())
            .child(
                Checkbox::new("newsletter-checkbox")
                    .checked(self.form.current().newsletter)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.form.current_mut().newsletter = *checked;
                        this.form.touch(&SignupFormPath::newsletter());
                        this.revalidate();
                        cx.notify();
                    })),
            )
    }

    pub(crate) fn notifications_field(&self, cx: &mut Context<Self>) -> Field {
        field()
            .label(t!(SignupFormValueHolder::NOTIFICATIONS_LABEL_KEY).to_string())
            .child(
                Switch::new("notifications-switch")
                    .checked(self.form.current().notifications)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.form.current_mut().notifications = *checked;
                        this.form.touch(&SignupFormPath::notifications());
                        this.revalidate();
                        cx.notify();
                    })),
            )
    }

    pub(crate) fn code_field(&self, locale: &str, danger: Hsla) -> Field {
        let error = self.localized_path_error(locale, &SignupFormPath::code());
        error_field(
            t!(SignupFormValueHolder::CODE_LABEL_KEY).to_string(),
            error,
            danger,
        )
        .child(
            self.click_to_focus(&self.fields.code_input)
                .child(Input::new(&self.fields.code_input)),
        )
    }

    pub(crate) fn birth_date_field(&self) -> Field {
        field()
            .label(t!(SignupFormValueHolder::BIRTH_DATE_LABEL_KEY).to_string())
            .child(DatePicker::new(&self.fields.birth_date_date_picker))
    }

    pub(crate) fn address_section(&self, locale: &str, cx: &mut Context<Self>) -> Div {
        let city_error = self.localized_address_city_error(locale);

        v_flex()
            .gap_2()
            .border_1()
            .rounded_md()
            .p_2()
            .child(
                div()
                    .font_semibold()
                    .child(t!("signup.address_label").to_string()),
            )
            .child(
                error_field(
                    t!("signup.address_city_label").to_string(),
                    city_error,
                    cx.theme().danger,
                )
                .child(
                    self.click_to_focus(&self.address_city_input)
                        .child(Input::new(&self.address_city_input)),
                ),
            )
            .child(
                field()
                    .label(t!("signup.address_zip_label").to_string())
                    .child(
                        self.click_to_focus(&self.address_zip_input)
                            .child(Input::new(&self.address_zip_input)),
                    ),
            )
    }

    pub(crate) fn tags_section(&self, locale: &str, cx: &mut Context<Self>) -> Div {
        let error = self.localized_tags_error(locale);
        let danger = cx.theme().danger;

        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .font_semibold()
                            .child(t!("app.tags_section").to_string()),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!(
                                "{}: {}",
                                t!("app.tags_count"),
                                self.form.current().tags_items().len()
                            )),
                    ),
            )
            .children(error.map(|text| div().text_color(danger).child(text)))
            .children(
                self.form
                    .current()
                    .tags_items()
                    .iter()
                    .enumerate()
                    .map(|(index, tag)| tag_row(index, tag.to_string(), cx)),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        self.click_to_focus(&self.new_tag_input)
                            .child(Input::new(&self.new_tag_input)),
                    )
                    .child(
                        Button::new("tags-add")
                            .label(t!("app.add_tag").to_string())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.focus_handle.focus(window, cx);
                                this.add_pending_tag(window, cx);
                            })),
                    ),
            )
    }

    fn add_pending_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.new_tag_input.read(cx).value();
        if text.is_empty() {
            return;
        }
        self.form.current_mut().add_tags(text.to_string());
        self.form.touch(&SignupFormPath::tags_root());
        self.revalidate();
        self.new_tag_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        cx.notify();
    }

    pub(crate) fn standalone_date_field(&self) -> Field {
        let picked = self.picked_date.clone();

        field()
            .label(t!("app.date_section").to_string())
            .description_fn(move |_, _| match &picked {
                Some(date) => div()
                    .child(format!("{}: {date}", t!("app.picked")))
                    .into_any_element(),
                None => div().into_any_element(),
            })
            .child(
                DatePicker::new(&self.standalone_picker)
                    .cleanable(true)
                    .number_of_months(1),
            )
    }

    pub(crate) fn file_field(&self) -> Field {
        field().label(t!("app.file_section").to_string()).child(
            FilePicker::new(&self.file_picker)
                .multiple(true)
                .cleanable(true),
        )
    }

    pub(crate) fn action_bar(&self, cx: &mut Context<Self>) -> Div {
        h_flex()
            .gap_2()
            .child(
                Button::new("validate")
                    .primary()
                    .label(t!("app.validate").to_string())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.focus_handle.focus(window, cx);
                        this.show_validation(cx);
                    })),
            )
            .child(
                Button::new("submit")
                    .primary()
                    .disabled(!self.submission.can_submit())
                    .label(if self.submission.is_submitting() {
                        t!("app.submitting").to_string()
                    } else {
                        t!("app.submit").to_string()
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.focus_handle.focus(window, cx);
                        this.submit(cx);
                    })),
            )
            .child(
                Button::new("reset")
                    .label(t!("app.reset").to_string())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.reset(window, cx);
                        this.focus_handle.focus(window, cx);
                    })),
            )
            .child(
                Button::new("save-changes")
                    .label(t!("app.save_changes").to_string())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.focus_handle.focus(window, cx);
                        this.show_touched_patch(cx);
                    })),
            )
            .child(
                Button::new("schema-toggle")
                    .label(t!("app.schema").to_string())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.focus_handle.focus(window, cx);
                        this.show_schema = !this.show_schema;
                        cx.notify();
                    })),
            )
    }

    fn show_validation(&mut self, cx: &mut Context<Self>) {
        self.revalidate();
        self.errors_shown = true;
        self.status = Some(
            if self.form.is_valid() {
                t!("app.all_valid").to_string()
            } else {
                t!("app.invalid").to_string()
            }
            .into(),
        );
        cx.notify();
    }

    fn show_touched_patch(&mut self, cx: &mut Context<Self>) {
        let payload = self.touched_patch_summary();
        self.status = Some(
            if payload.is_empty() {
                t!("app.nothing_touched").to_string()
            } else {
                format!("{}: {payload}", t!("app.touched_payload"))
            }
            .into(),
        );
        cx.notify();
    }

    pub(crate) fn submit_error_banner(&self, locale: &str, danger: Hsla) -> Option<Div> {
        let text = self
            .submission
            .last_error()
            .map(|error| {
                SignupFormFieldErrors::from_koruma_errors(error)
                    .failing_fields()
                    .flat_map(|(_, field_error)| field_error.issue_keys())
                    .map(|key| t!(key, locale = locale).to_string())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .filter(|text| !text.is_empty())?;

        Some(
            div()
                .text_color(danger)
                .child(format!("{}: {text}", t!("app.submit_failed"))),
        )
    }

    pub(crate) fn state_panel(&self, cx: &mut Context<Self>) -> Div {
        let dirty = self.form.is_dirty();
        let changed = comma_joined(self.form.changed_fields());
        let touched = comma_joined(self.form.touched_fields());
        let is_valid = self.form.is_valid();
        let submitting = self.submission.is_submitting();
        let submit_attempts = self.submission.submit_count();

        v_flex()
            .gap_1()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(format!("locale: {}", &*rust_i18n::locale()))
            .child(format!("{}: {dirty}", t!("app.dirty")))
            .child(format!("{}: {changed}", t!("app.changed")))
            .child(format!("{}: {touched}", t!("app.touched")))
            .child(format!("{}: {is_valid}", t!("app.valid")))
            .child(format!("{}: {submitting}", t!("app.submitting_state")))
            .child(format!("{}: {submit_attempts}", t!("app.submit_count")))
            .child(format!(
                "{}: {}",
                t!("app.paths"),
                self.file_picker.read(cx).paths().len()
            ))
            .child(t!("app.paths_note").to_string())
            .child(comma_joined([
                SignupFormPath::username(),
                SignupFormPath::email(),
                SignupFormPath::age(),
                SignupFormPath::country(),
                SignupFormPath::state(),
                SignupFormPath::language(),
                SignupFormPath::newsletter(),
                SignupFormPath::notifications(),
                SignupFormPath::code(),
                SignupFormPath::birth_date(),
                SignupFormPath::address_root(),
                SignupFormPath::tags_root(),
            ]))
            .children(self.status.clone().map(|s| div().child(s)))
    }

    pub(crate) fn schema_panel(&self) -> Option<Div> {
        self.show_schema.then(|| {
            v_flex()
                .gap_1()
                .text_sm()
                .child(format!("{}:", t!("app.schema")))
                .children(
                    Self::schema_debug_lines()
                        .into_iter()
                        .map(|line| div().child(line)),
                )
        })
    }
}

fn error_field(label: String, error: Option<String>, danger: Hsla) -> Field {
    field()
        .label(label)
        .description_fn(move |_, _| match &error {
            Some(text) => div()
                .text_color(danger)
                .child(text.clone())
                .into_any_element(),
            None => div().into_any_element(),
        })
}

fn tag_row(index: usize, tag: String, cx: &mut Context<FormsDemo>) -> Div {
    h_flex().justify_between().child(div().child(tag)).child(
        Button::new(format!("tags-remove-{index}"))
            .label(t!("app.remove_tag").to_string())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.focus_handle.focus(window, cx);
                this.form.current_mut().remove_tags(index);
                this.form.touch(&SignupFormPath::tags_root());
                this.revalidate();
                cx.notify();
            })),
    )
}

fn comma_joined(paths: impl IntoIterator<Item = impl ToString>) -> String {
    paths
        .into_iter()
        .map(|path| path.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
