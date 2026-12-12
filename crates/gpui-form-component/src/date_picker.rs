use std::{ops::Deref as _, str::FromStr as _};

use chrono::{Datelike as _, NaiveDate};
use gpui::{
    App, AppContext as _, ClickEvent, Context, ElementId, Empty, Entity, EventEmitter, FocusHandle,
    Focusable, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Subscription, Window, anchored, deferred, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::component::{
    ActiveTheme as _, Disableable, Icon, IconName, Sizable, Size, StyleSized as _, StyledExt as _,
    ThemeStyled as _,
    button::{Button, ButtonVariants as _},
    h_flex,
};
use icu_calendar::Date as IcuDate;
use icu_locale_core::{Locale, locale};
use jiff::civil::Date as JiffDate;

use crate::calendar::{Calendar, CalendarEvent, CalendarState, Date as CalendarDate};
use crate::date_format::{self, DateFormatKind};
use crate::i18n::DatePickerText;

/// Localized date display widths for the runtime date picker.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DateDisplayStyle {
    Short,
    #[default]
    Medium,
    Long,
}

/// Events emitted by the runtime date picker.
#[derive(Clone)]
pub enum DatePickerEvent {
    Change(Option<JiffDate>),
}

/// Events emitted by the runtime date range picker.
#[derive(Clone)]
pub enum DateRangePickerEvent {
    Change(Option<JiffDate>, Option<JiffDate>),
}

pub struct DatePickerState {
    focus_handle: FocusHandle,
    date: Option<JiffDate>,
    open: bool,
    calendar: Entity<CalendarState>,
    display_locale: Option<Locale>,
    display_style: DateDisplayStyle,
    min_date: Option<JiffDate>,
    max_date: Option<JiffDate>,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for DatePickerState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<DatePickerEvent> for DatePickerState {}

pub struct DateRangePickerState {
    focus_handle: FocusHandle,
    start_date: Option<JiffDate>,
    end_date: Option<JiffDate>,
    open: bool,
    calendar: Entity<CalendarState>,
    display_locale: Option<Locale>,
    display_style: DateDisplayStyle,
    min_date: Option<JiffDate>,
    max_date: Option<JiffDate>,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for DateRangePickerState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<DateRangePickerEvent> for DateRangePickerState {}

impl DatePickerState {
    /// Create a new date state.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| {
            let mut this = CalendarState::new(window, cx);
            this.set_date(CalendarDate::Single(None), window, cx);
            this
        });

        let subscriptions = vec![cx.subscribe_in(
            &calendar,
            window,
            |this, _, ev: &CalendarEvent, window, cx| match ev {
                CalendarEvent::Selected(CalendarDate::Single(date)) => {
                    this.update_date(date.and_then(jiff_date_from_chrono), true, window, cx);
                    this.focus_handle.focus(window, cx);
                },
                CalendarEvent::Selected(CalendarDate::Range(_, _)) => {},
            },
        )];

        Self {
            focus_handle: cx.focus_handle(),
            date: None,
            open: false,
            calendar,
            display_locale: None,
            display_style: DateDisplayStyle::default(),
            min_date: None,
            max_date: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn date(&self) -> Option<JiffDate> {
        self.date
    }

    pub fn set_date(
        &mut self,
        date: impl Into<Option<JiffDate>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.update_date(date.into(), false, window, cx);
    }

    /// Builder form of [`Self::set_min_date`]: set the earliest selectable
    /// date; earlier calendar days render disabled and reject clicks.
    /// Default: no lower bound. The bound is synced to the calendar when
    /// a date is set or the picker is opened, expanding the year picker's
    /// range to cover the bound years.
    pub fn min_date(mut self, date: impl Into<Option<JiffDate>>) -> Self {
        self.min_date = date.into();
        // Builders run at construction time, so both bounds being set with
        // min > max is a plain programming error. (Runtime setters below
        // deliberately assert nothing: moving a bound window calls
        // set_min_date/set_max_date sequentially and can pass through a
        // transient min > max.)
        debug_assert!(
            self.min_date
                .zip(self.max_date)
                .is_none_or(|(min, max)| min <= max),
            "min_date must not be after max_date"
        );
        self
    }

    /// Builder form of [`Self::set_max_date`]: set the latest selectable
    /// date; later calendar days render disabled and reject clicks.
    /// Default: no upper bound. The bound is synced to the calendar when
    /// a date is set or the picker is opened, expanding the year picker's
    /// range to cover the bound years.
    pub fn max_date(mut self, date: impl Into<Option<JiffDate>>) -> Self {
        self.max_date = date.into();
        // See min_date: construction-time builders may assert on the final
        // ordering; runtime setters may not (sequential window moves).
        debug_assert!(
            self.min_date
                .zip(self.max_date)
                .is_none_or(|(min, max)| min <= max),
            "min_date must not be after max_date"
        );
        self
    }

    /// The earliest selectable date, if a lower bound is set.
    pub fn min_date_bound(&self) -> Option<JiffDate> {
        self.min_date
    }

    /// The latest selectable date, if an upper bound is set.
    pub fn max_date_bound(&self) -> Option<JiffDate> {
        self.max_date
    }

    /// Runtime setter for the lower bound: updates the stored bound and
    /// re-renders so the calendar disables out-of-bounds days. Also
    /// syncs the bound to the calendar, expanding its year range and
    /// (range picker) clearing a pending start now outside the bounds.
    /// Deliberately no `min <= max` assertion: moving a window calls
    /// `set_min_date`/`set_max_date` sequentially in either order and
    /// may pass through a transient `min > max`; callers own the final
    /// ordering.
    pub fn set_min_date(&mut self, min_date: impl Into<Option<JiffDate>>, cx: &mut Context<Self>) {
        self.min_date = min_date.into();
        self.sync_calendar_bounds(cx);
        cx.notify();
    }

    /// Runtime setter for the upper bound: updates the stored bound and
    /// re-renders so the calendar disables out-of-bounds days. Also
    /// syncs the bound to the calendar, expanding its year range and
    /// (range picker) clearing a pending start now outside the bounds.
    /// Deliberately no `min <= max` assertion: moving a window calls
    /// `set_min_date`/`set_max_date` sequentially in either order and
    /// may pass through a transient `min > max`; callers own the final
    /// ordering.
    pub fn set_max_date(&mut self, max_date: impl Into<Option<JiffDate>>, cx: &mut Context<Self>) {
        self.max_date = max_date.into();
        self.sync_calendar_bounds(cx);
        cx.notify();
    }

    /// Push the current bounds into the calendar entity: expands the
    /// year picker's range to cover bound years and, for the range
    /// picker, clears a pending start that is now outside the bounds
    /// (committed picker values are left unchanged).
    fn sync_calendar_bounds(&self, cx: &mut Context<Self>) {
        let min_date = self.min_date.and_then(chrono_date_from_jiff);
        let max_date = self.max_date.and_then(chrono_date_from_jiff);
        self.calendar
            .update(cx, |state, cx| state.sync_bounds(min_date, max_date, cx));
    }

    /// Override the locale used for display formatting.
    pub fn display_locale(mut self, locale: impl Into<Locale>) -> Self {
        self.display_locale = Some(locale.into());
        self
    }

    /// Set the localized display width used for the input text.
    pub fn display_style(mut self, display_style: DateDisplayStyle) -> Self {
        self.display_style = display_style;
        self
    }

    fn update_date(
        &mut self,
        date: Option<JiffDate>,
        emit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.date = date;
        self.sync_calendar_bounds(cx);
        self.calendar.update(cx, |state, cx| {
            state.set_date(
                CalendarDate::Single(date.and_then(chrono_date_from_jiff)),
                window,
                cx,
            );
        });
        self.open = false;
        if emit {
            cx.emit(DatePickerEvent::Change(date));
        }
        cx.notify();
    }

    fn close_calendar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_back_if_need(window, cx);
        self.open = false;
        cx.notify();
    }

    fn focus_back_if_need(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }

        if let Some(focused) = window.focused(cx)
            && focused.contains(&self.focus_handle, window)
        {
            self.focus_handle.focus(window, cx);
        }
    }

    fn clean(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.update_date(None, true, window, cx);
    }

    fn toggle_calendar(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.sync_calendar_bounds(cx);
        self.open = !self.open;
        cx.notify();
    }
}

impl DateRangePickerState {
    /// Create a new date range state.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| {
            let mut this = CalendarState::new(window, cx);
            this.set_date(CalendarDate::Range(None, None), window, cx);
            this
        });

        let subscriptions = vec![cx.subscribe_in(
            &calendar,
            window,
            |this, _, ev: &CalendarEvent, window, cx| match ev {
                CalendarEvent::Selected(CalendarDate::Range(start_date, end_date)) => {
                    this.update_range(
                        start_date.and_then(jiff_date_from_chrono),
                        end_date.and_then(jiff_date_from_chrono),
                        true,
                        window,
                        cx,
                    );
                    this.focus_handle.focus(window, cx);
                },
                CalendarEvent::Selected(CalendarDate::Single(_)) => {},
            },
        )];

        Self {
            focus_handle: cx.focus_handle(),
            start_date: None,
            end_date: None,
            open: false,
            calendar,
            display_locale: None,
            display_style: DateDisplayStyle::default(),
            min_date: None,
            max_date: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn range(&self) -> (Option<JiffDate>, Option<JiffDate>) {
        (self.start_date, self.end_date)
    }

    pub fn set_range(
        &mut self,
        start_date: impl Into<Option<JiffDate>>,
        end_date: impl Into<Option<JiffDate>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.update_range(start_date.into(), end_date.into(), false, window, cx);
    }

    /// Builder form of [`Self::set_min_date`]: set the earliest selectable
    /// date; earlier calendar days render disabled and reject clicks.
    /// Default: no lower bound. The bound is synced to the calendar when
    /// a date is set or the picker is opened, expanding the year picker's
    /// range to cover the bound years.
    pub fn min_date(mut self, date: impl Into<Option<JiffDate>>) -> Self {
        self.min_date = date.into();
        // Builders run at construction time, so both bounds being set with
        // min > max is a plain programming error. (Runtime setters below
        // deliberately assert nothing: moving a bound window calls
        // set_min_date/set_max_date sequentially and can pass through a
        // transient min > max.)
        debug_assert!(
            self.min_date
                .zip(self.max_date)
                .is_none_or(|(min, max)| min <= max),
            "min_date must not be after max_date"
        );
        self
    }

    /// Builder form of [`Self::set_max_date`]: set the latest selectable
    /// date; later calendar days render disabled and reject clicks.
    /// Default: no upper bound. The bound is synced to the calendar when
    /// a date is set or the picker is opened, expanding the year picker's
    /// range to cover the bound years.
    pub fn max_date(mut self, date: impl Into<Option<JiffDate>>) -> Self {
        self.max_date = date.into();
        // See min_date: construction-time builders may assert on the final
        // ordering; runtime setters may not (sequential window moves).
        debug_assert!(
            self.min_date
                .zip(self.max_date)
                .is_none_or(|(min, max)| min <= max),
            "min_date must not be after max_date"
        );
        self
    }

    /// The earliest selectable date, if a lower bound is set.
    pub fn min_date_bound(&self) -> Option<JiffDate> {
        self.min_date
    }

    /// The latest selectable date, if an upper bound is set.
    pub fn max_date_bound(&self) -> Option<JiffDate> {
        self.max_date
    }

    /// Runtime setter for the lower bound: updates the stored bound and
    /// re-renders so the calendar disables out-of-bounds days. Also
    /// syncs the bound to the calendar, expanding its year range and
    /// (range picker) clearing a pending start now outside the bounds.
    /// Deliberately no `min <= max` assertion: moving a window calls
    /// `set_min_date`/`set_max_date` sequentially in either order and
    /// may pass through a transient `min > max`; callers own the final
    /// ordering.
    pub fn set_min_date(&mut self, min_date: impl Into<Option<JiffDate>>, cx: &mut Context<Self>) {
        self.min_date = min_date.into();
        self.sync_calendar_bounds(cx);
        cx.notify();
    }

    /// Runtime setter for the upper bound: updates the stored bound and
    /// re-renders so the calendar disables out-of-bounds days. Also
    /// syncs the bound to the calendar, expanding its year range and
    /// (range picker) clearing a pending start now outside the bounds.
    /// Deliberately no `min <= max` assertion: moving a window calls
    /// `set_min_date`/`set_max_date` sequentially in either order and
    /// may pass through a transient `min > max`; callers own the final
    /// ordering.
    pub fn set_max_date(&mut self, max_date: impl Into<Option<JiffDate>>, cx: &mut Context<Self>) {
        self.max_date = max_date.into();
        self.sync_calendar_bounds(cx);
        cx.notify();
    }

    /// Push the current bounds into the calendar entity: expands the
    /// year picker's range to cover bound years and, for the range
    /// picker, clears a pending start that is now outside the bounds
    /// (committed picker values are left unchanged).
    fn sync_calendar_bounds(&self, cx: &mut Context<Self>) {
        let min_date = self.min_date.and_then(chrono_date_from_jiff);
        let max_date = self.max_date.and_then(chrono_date_from_jiff);
        self.calendar
            .update(cx, |state, cx| state.sync_bounds(min_date, max_date, cx));
    }

    /// Override the locale used for display formatting.
    pub fn display_locale(mut self, locale: impl Into<Locale>) -> Self {
        self.display_locale = Some(locale.into());
        self
    }

    /// Set the localized display width used for the input text.
    pub fn display_style(mut self, display_style: DateDisplayStyle) -> Self {
        self.display_style = display_style;
        self
    }

    fn update_range(
        &mut self,
        start_date: Option<JiffDate>,
        end_date: Option<JiffDate>,
        emit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.start_date = start_date;
        self.end_date = end_date;
        self.sync_calendar_bounds(cx);
        self.calendar.update(cx, |state, cx| {
            state.set_date(
                CalendarDate::Range(
                    start_date.and_then(chrono_date_from_jiff),
                    end_date.and_then(chrono_date_from_jiff),
                ),
                window,
                cx,
            );
        });
        self.open = false;
        if emit {
            cx.emit(DateRangePickerEvent::Change(start_date, end_date));
        }
        cx.notify();
    }

    fn close_calendar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_back_if_need(window, cx);
        self.open = false;
        cx.notify();
    }

    fn focus_back_if_need(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }

        if let Some(focused) = window.focused(cx)
            && focused.contains(&self.focus_handle, window)
        {
            self.focus_handle.focus(window, cx);
        }
    }

    fn clean(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.update_range(None, None, true, window, cx);
    }

    fn toggle_calendar(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.sync_calendar_bounds(cx);
        self.open = !self.open;
        cx.notify();
    }
}

impl Render for DatePickerState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl Render for DateRangePickerState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// A localized date picker element.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    style: StyleRefinement,
    state: Entity<DatePickerState>,
    cleanable: bool,
    placeholder: Option<SharedString>,
    size: Size,
    number_of_months: usize,
    appearance: bool,
    disabled: bool,
}

/// A localized date range picker element.
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    style: StyleRefinement,
    state: Entity<DateRangePickerState>,
    cleanable: bool,
    placeholder: Option<SharedString>,
    size: Size,
    number_of_months: usize,
    appearance: bool,
    disabled: bool,
}

impl Sizable for DatePicker {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Sizable for DateRangePicker {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Focusable for DatePicker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.state.focus_handle(cx)
    }
}

impl Focusable for DateRangePicker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.state.focus_handle(cx)
    }
}

impl Styled for DatePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Styled for DateRangePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for DatePicker {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Disableable for DateRangePicker {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl DatePicker {
    /// Create a new `DatePicker` with the given `DatePickerState`.
    pub fn new(state: &Entity<DatePickerState>) -> Self {
        Self {
            id: ("date-picker", state.entity_id()).into(),
            state: state.clone(),
            cleanable: false,
            placeholder: None,
            size: Size::default(),
            style: StyleRefinement::default(),
            number_of_months: 2,
            appearance: true,
            disabled: false,
        }
    }

    /// Set the placeholder text, default: `Select date`.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Set whether to show the clear button when a date is selected.
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    /// Set the number of months to show, default is `2`.
    pub fn number_of_months(mut self, number_of_months: usize) -> Self {
        self.number_of_months = number_of_months;
        self
    }

    /// Set whether to render the picker with the default bordered input style.
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }
}

impl DateRangePicker {
    /// Create a new `DateRangePicker` with the given `DateRangePickerState`.
    pub fn new(state: &Entity<DateRangePickerState>) -> Self {
        Self {
            id: ("date-range-picker", state.entity_id()).into(),
            state: state.clone(),
            cleanable: false,
            placeholder: None,
            size: Size::default(),
            style: StyleRefinement::default(),
            number_of_months: 2,
            appearance: true,
            disabled: false,
        }
    }

    /// Set the placeholder text, default: `Select date`.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Set whether to show the clear button when a range is selected.
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    /// Set the number of months to show, default is `2`.
    pub fn number_of_months(mut self, number_of_months: usize) -> Self {
        self.number_of_months = number_of_months;
        self
    }

    /// Set whether to render the picker with the default bordered input style.
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_focused = self.focus_handle(cx).contains_focused(window, cx);
        let state = self.state.read(cx);
        let show_clean = self.cleanable && state.date.is_some();
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| DatePickerText::SelectDate.default_text().into());
        let locale = state.display_locale.clone().unwrap_or_else(active_locale);
        let display_title = state
            .date
            .and_then(|date| format_display_date(date, &locale, state.display_style))
            .unwrap_or_else(|| placeholder.clone());

        div()
            .id(self.id.clone())
            .track_focus(&self.focus_handle(cx).tab_stop(true))
            .flex_none()
            .w_full()
            .relative()
            .input_text_size(self.size)
            .refine_style(&self.style)
            .child(
                div()
                    .id("date-picker-input")
                    .debug_selector(|| "gpfd-date-picker-input".to_string())
                    .relative()
                    .flex()
                    .items_center()
                    .justify_between()
                    .when(self.appearance, |this| {
                        this.bg(cx.theme().background)
                            .text_color(cx.theme().foreground)
                            .when(self.disabled, |this| this.opacity(0.5))
                            .border_1()
                            .border_color(cx.theme().input)
                            .rounded(cx.theme().radius)
                            .when(cx.theme().shadow, |this| this.shadow_xs())
                            .when(is_focused, |this| this.focus_ring_style(window, cx))
                    })
                    .overflow_hidden()
                    .input_text_size(self.size)
                    .input_size(self.size)
                    .when(!self.disabled, |this| {
                        this.on_click(
                            window.listener_for(&self.state, DatePickerState::toggle_calendar),
                        )
                    })
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .w_full()
                                    .overflow_hidden()
                                    .when(state.date.is_none(), |this| {
                                        this.text_color(cx.theme().muted_foreground)
                                    })
                                    .child(display_title),
                            )
                            .when(!self.disabled, |this| {
                                this.when(show_clean, |this| {
                                    this.child(
                                        Button::new(("clear-date", self.state.entity_id()))
                                            .small()
                                            .ghost()
                                            .icon(IconName::Close)
                                            .on_click(
                                                window.listener_for(
                                                    &self.state,
                                                    DatePickerState::clean,
                                                ),
                                            ),
                                    )
                                })
                                .when(!show_clean, |this| {
                                    this.child(
                                        Icon::new(IconName::Calendar)
                                            .xsmall()
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                })
                            }),
                    ),
            )
            .when(state.open && !self.disabled, |this| {
                this.child(
                    deferred(
                        anchored().snap_to_window_with_margin(px(8.)).child(
                            div()
                                .occlude()
                                .mt_1p5()
                                .p_3()
                                .border_1()
                                .border_color(cx.theme().border)
                                .shadow_lg()
                                .rounded((cx.theme().radius * 2.).min(px(8.)))
                                .bg(cx.theme().popover)
                                .text_color(cx.theme().popover_foreground)
                                .on_mouse_up_out(
                                    MouseButton::Left,
                                    window.listener_for(&self.state, |state, _, window, cx| {
                                        state.close_calendar(window, cx);
                                    }),
                                )
                                .child(
                                    Calendar::new(&state.calendar)
                                        .display_locale(locale.clone())
                                        .number_of_months(self.number_of_months)
                                        .min_date(state.min_date.and_then(chrono_date_from_jiff))
                                        .max_date(state.max_date.and_then(chrono_date_from_jiff))
                                        .border_0()
                                        .rounded_none()
                                        .p_0()
                                        .with_size(self.size),
                                ),
                        ),
                    )
                    .with_priority(2),
                )
            })
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_focused = self.focus_handle(cx).contains_focused(window, cx);
        let state = self.state.read(cx);
        let show_clean = self.cleanable && (state.start_date.is_some() || state.end_date.is_some());
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| DatePickerText::SelectDate.default_text().into());
        let locale = state.display_locale.clone().unwrap_or_else(active_locale);
        let display_title = format_display_range(
            state.start_date,
            state.end_date,
            &locale,
            state.display_style,
        )
        .unwrap_or_else(|| placeholder.clone());

        div()
            .id(self.id.clone())
            .track_focus(&self.focus_handle(cx).tab_stop(true))
            .flex_none()
            .w_full()
            .relative()
            .input_text_size(self.size)
            .refine_style(&self.style)
            .child(
                div()
                    .id("date-range-picker-input")
                    .debug_selector(|| "gpfd-date-range-picker-input".to_string())
                    .relative()
                    .flex()
                    .items_center()
                    .justify_between()
                    .when(self.appearance, |this| {
                        this.bg(cx.theme().background)
                            .text_color(cx.theme().foreground)
                            .when(self.disabled, |this| this.opacity(0.5))
                            .border_1()
                            .border_color(cx.theme().input)
                            .rounded(cx.theme().radius)
                            .when(cx.theme().shadow, |this| this.shadow_xs())
                            .when(is_focused, |this| this.focus_ring_style(window, cx))
                    })
                    .overflow_hidden()
                    .input_text_size(self.size)
                    .input_size(self.size)
                    .when(!self.disabled, |this| {
                        this.on_click(
                            window.listener_for(&self.state, DateRangePickerState::toggle_calendar),
                        )
                    })
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .w_full()
                                    .overflow_hidden()
                                    .when(
                                        state.start_date.is_none() && state.end_date.is_none(),
                                        |this| this.text_color(cx.theme().muted_foreground),
                                    )
                                    .child(display_title),
                            )
                            .when(!self.disabled, |this| {
                                this.when(show_clean, |this| {
                                    this.child(
                                        Button::new(("clear-date-range", self.state.entity_id()))
                                            .small()
                                            .ghost()
                                            .icon(IconName::Close)
                                            .on_click(window.listener_for(
                                                &self.state,
                                                DateRangePickerState::clean,
                                            )),
                                    )
                                })
                                .when(!show_clean, |this| {
                                    this.child(
                                        Icon::new(IconName::Calendar)
                                            .xsmall()
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                })
                            }),
                    ),
            )
            .when(state.open && !self.disabled, |this| {
                this.child(
                    deferred(
                        anchored().snap_to_window_with_margin(px(8.)).child(
                            div()
                                .occlude()
                                .mt_1p5()
                                .p_3()
                                .border_1()
                                .border_color(cx.theme().border)
                                .shadow_lg()
                                .rounded((cx.theme().radius * 2.).min(px(8.)))
                                .bg(cx.theme().popover)
                                .text_color(cx.theme().popover_foreground)
                                .on_mouse_up_out(
                                    MouseButton::Left,
                                    window.listener_for(&self.state, |state, _, window, cx| {
                                        state.close_calendar(window, cx);
                                    }),
                                )
                                .child(
                                    Calendar::new(&state.calendar)
                                        .display_locale(locale.clone())
                                        .number_of_months(self.number_of_months)
                                        .min_date(state.min_date.and_then(chrono_date_from_jiff))
                                        .max_date(state.max_date.and_then(chrono_date_from_jiff))
                                        .border_0()
                                        .rounded_none()
                                        .p_0()
                                        .with_size(self.size),
                                ),
                        ),
                    )
                    .with_priority(2),
                )
            })
    }
}

/// Construct a civil date without depending on `jiff` directly, for
/// macro-generated bounds: `::gpui_form::runtime::date_picker::civil_date(...)`.
///
/// # Panics
///
/// Panics (or fails const evaluation) on an invalid calendar date such
/// as `civil_date(2023, 2, 29)`. When called from codegen the date is
/// validated at macro time (`DateBound` ISO parsing), so generated
/// bounds are always valid; direct callers must pass a real calendar date.
pub const fn civil_date(year: i16, month: i8, day: i8) -> JiffDate {
    jiff::civil::date(year, month, day)
}

/// Parse a selected date into a form field value using its `FromStr` implementation.
pub fn parse_form_date<T>(date: JiffDate) -> Option<T>
where
    T: std::str::FromStr,
{
    T::from_str(&date.to_string()).ok()
}

fn chrono_date_from_jiff(date: JiffDate) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(
        i32::from(date.year()),
        u32::from(date.month().unsigned_abs()),
        u32::from(date.day().unsigned_abs()),
    )
}

fn jiff_date_from_chrono(date: NaiveDate) -> Option<JiffDate> {
    let year = i16::try_from(date.year()).ok()?;
    let month = i8::try_from(date.month()).ok()?;
    let day = i8::try_from(date.day()).ok()?;
    JiffDate::new(year, month, day).ok()
}

fn active_locale() -> Locale {
    let raw = gpui_kit::component::locale();
    let normalized = raw.deref().replace('_', "-");
    Locale::from_str(&normalized).unwrap_or(locale!("en-US"))
}

/// Formats one civil date for `locale` at `display_style` via the shared
/// ICU4X formatter path. Returns `None` when no formatter can be built for
/// `locale` or the date is outside the Gregorian range.
pub fn format_display_date(
    date: JiffDate,
    locale: &Locale,
    display_style: DateDisplayStyle,
) -> Option<SharedString> {
    let kind = match display_style {
        DateDisplayStyle::Short => DateFormatKind::DateShort,
        DateDisplayStyle::Medium => DateFormatKind::DateMedium,
        DateDisplayStyle::Long => DateFormatKind::DateLong,
    };

    let icu_date = IcuDate::try_new_gregorian(
        i32::from(date.year()),
        date.month().unsigned_abs(),
        date.day().unsigned_abs(),
    )
    .ok()?;

    Some(date_format::format_date(kind, locale, &icu_date)?.into())
}

fn format_display_range(
    start_date: Option<JiffDate>,
    end_date: Option<JiffDate>,
    locale: &Locale,
    display_style: DateDisplayStyle,
) -> Option<SharedString> {
    match (start_date, end_date) {
        (None, None) => None,
        (Some(start_date), Some(end_date)) => Some(
            format!(
                "{} - {}",
                format_display_date(start_date, locale, display_style)?.as_ref(),
                format_display_date(end_date, locale, display_style)?.as_ref()
            )
            .into(),
        ),
        (Some(start_date), None) => Some(
            format!(
                "{} - ...",
                format_display_date(start_date, locale, display_style)?.as_ref()
            )
            .into(),
        ),
        (None, Some(end_date)) => Some(
            format!(
                "... - {}",
                format_display_date(end_date, locale, display_style)?.as_ref()
            )
            .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use gpui::TestAppContext;
    use icu_locale_core::locale;
    use jiff::civil::date;

    use super::{
        DateDisplayStyle, DatePickerState, DateRangePickerState, format_display_date,
        format_display_range, parse_form_date,
    };

    #[test]
    fn formats_dates_with_icu4x() {
        let formatted = format_display_date(
            date(2025, 1, 15),
            &locale!("en-US"),
            DateDisplayStyle::Medium,
        )
        .expect("formatted date");

        assert_eq!(formatted.to_string(), "Jan 15, 2025");
    }

    #[test]
    fn parses_dates_through_jiff_display() {
        let parsed = parse_form_date::<NaiveDate>(date(2025, 1, 15)).expect("parsed date");

        assert_eq!(parsed, NaiveDate::from_ymd_opt(2025, 1, 15).unwrap());
    }

    #[test]
    fn formats_date_ranges_with_icu4x() {
        let formatted = format_display_range(
            Some(date(2025, 1, 15)),
            Some(date(2025, 1, 20)),
            &locale!("en-US"),
            DateDisplayStyle::Medium,
        )
        .expect("formatted date range");

        assert_eq!(formatted.to_string(), "Jan 15, 2025 - Jan 20, 2025");
    }

    #[test]
    fn output_is_identical_after_locale_switch_and_cache_hit() {
        let d = date(2025, 1, 15);
        let en_first =
            format_display_date(d, &locale!("en-US"), DateDisplayStyle::Medium).expect("en first");
        let fr = format_display_date(d, &locale!("fr-FR"), DateDisplayStyle::Medium).expect("fr");
        let zh = format_display_date(d, &locale!("zh-CN"), DateDisplayStyle::Medium).expect("zh");

        let en_cached =
            format_display_date(d, &locale!("en-US"), DateDisplayStyle::Medium).expect("en hit");
        let fr_cached =
            format_display_date(d, &locale!("fr-FR"), DateDisplayStyle::Medium).expect("fr hit");

        assert_eq!(en_first, en_cached);
        assert_eq!(fr, fr_cached);
        assert_ne!(en_first, fr);
        assert_eq!(zh.to_string(), "2025年1月15日");
    }

    #[test]
    fn output_is_identical_after_display_style_switch_and_cache_hit() {
        let d = date(2025, 1, 15);
        let fr = locale!("fr-FR");

        let first_short = format_display_date(d, &fr, DateDisplayStyle::Short).expect("short");
        let first_medium = format_display_date(d, &fr, DateDisplayStyle::Medium).expect("medium");
        let first_long = format_display_date(d, &fr, DateDisplayStyle::Long).expect("long");

        let cached_long = format_display_date(d, &fr, DateDisplayStyle::Long).expect("long hit");
        let cached_medium =
            format_display_date(d, &fr, DateDisplayStyle::Medium).expect("medium hit");
        let cached_short = format_display_date(d, &fr, DateDisplayStyle::Short).expect("short hit");

        assert_eq!(first_short, cached_short);
        assert_eq!(first_medium, cached_medium);
        assert_eq!(first_long, cached_long);
        assert_eq!(first_short.to_string(), "15/01/2025");
        assert_eq!(first_medium.to_string(), "15 janv. 2025");
        assert_eq!(first_long.to_string(), "15 janvier 2025");
    }

    #[gpui::test]
    async fn date_picker_bounds_are_recorded_and_in_bounds_selection_works(
        cx: &mut TestAppContext,
    ) {
        let (state, cx) = cx.add_window_view(|window, cx| {
            DatePickerState::new(window, cx)
                .min_date(date(2025, 1, 5))
                .max_date(date(2025, 1, 20))
        });

        cx.read(|app| {
            let state = state.read(app);
            assert_eq!(state.min_date, Some(date(2025, 1, 5)));
            assert_eq!(state.max_date, Some(date(2025, 1, 20)));
        });

        state.update_in(cx, |state, window, cx| {
            state.set_date(date(2025, 1, 10), window, cx);
        });
        assert_eq!(
            cx.read(|app| state.read(app).date()),
            Some(date(2025, 1, 10))
        );

        state.update_in(cx, |state, window, cx| {
            state.set_date(None, window, cx);
        });
        assert_eq!(cx.read(|app| state.read(app).date()), None);
    }

    #[gpui::test]
    async fn date_range_picker_bounds_are_recorded_and_in_bounds_selection_works(
        cx: &mut TestAppContext,
    ) {
        let (state, cx) = cx.add_window_view(|window, cx| {
            DateRangePickerState::new(window, cx)
                .min_date(date(2025, 1, 5))
                .max_date(date(2025, 1, 20))
        });

        cx.read(|app| {
            let state = state.read(app);
            assert_eq!(state.min_date, Some(date(2025, 1, 5)));
            assert_eq!(state.max_date, Some(date(2025, 1, 20)));
        });

        state.update_in(cx, |state, window, cx| {
            state.set_range(date(2025, 1, 6), date(2025, 1, 19), window, cx);
        });
        assert_eq!(
            cx.read(|app| state.read(app).range()),
            (Some(date(2025, 1, 6)), Some(date(2025, 1, 19)))
        );
    }
}
