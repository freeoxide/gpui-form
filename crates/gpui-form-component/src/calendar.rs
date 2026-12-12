use chrono::{Datelike as _, Duration, Local, NaiveDate};
use gpui::{
    App, ClickEvent, Context, Div, ElementId, Empty, Entity, EventEmitter, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, RenderOnce, SharedString,
    Stateful, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    prelude::FluentBuilder as _, px, relative,
};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Selectable as _, Sizable, Size, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
};
use icu_calendar::{
    Date as IcuDate,
    types::Weekday,
    week::{WeekInformation, WeekPreferences},
};
use icu_locale_core::{Locale, locale};

use crate::date_format::{self, DateFormatKind};

/// Events emitted by the calendar.
pub enum CalendarEvent {
    /// The user selected a date.
    Selected(Date),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Date {
    Single(Option<NaiveDate>),
    Range(Option<NaiveDate>, Option<NaiveDate>),
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Single(Some(date)) => write!(f, "{}", date),
            Self::Single(None) => write!(f, "nil"),
            Self::Range(Some(start), Some(end)) => write!(f, "{} - {}", start, end),
            Self::Range(None, None) => write!(f, "nil"),
            Self::Range(Some(start), None) => write!(f, "{} - nil", start),
            Self::Range(None, Some(end)) => write!(f, "nil - {}", end),
        }
    }
}

impl From<NaiveDate> for Date {
    fn from(date: NaiveDate) -> Self {
        Self::Single(Some(date))
    }
}

impl From<(NaiveDate, NaiveDate)> for Date {
    fn from((start, end): (NaiveDate, NaiveDate)) -> Self {
        Self::Range(Some(start), Some(end))
    }
}

impl Date {
    fn is_complete(&self) -> bool {
        matches!(self, Self::Range(Some(_), Some(_)) | Self::Single(Some(_)))
    }

    fn start(&self) -> Option<NaiveDate> {
        match self {
            Self::Single(Some(date)) => Some(*date),
            Self::Range(Some(start), _) => Some(*start),
            _ => None,
        }
    }

    fn end(&self) -> Option<NaiveDate> {
        match self {
            Self::Range(_, Some(end)) => Some(*end),
            _ => None,
        }
    }

    fn is_active(&self, v: &NaiveDate) -> bool {
        let v = *v;
        match self {
            Self::Single(d) => Some(v) == *d,
            Self::Range(start, end) => Some(v) == *start || Some(v) == *end,
        }
    }

    fn is_single(&self) -> bool {
        matches!(self, Self::Single(_))
    }

    fn is_in_range(&self, v: &NaiveDate) -> bool {
        let v = *v;
        match self {
            Self::Range(Some(start), Some(end)) => v >= *start && v <= *end,
            Self::Range(_, _) => false,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ViewMode {
    Day,
    Month,
    Year,
}

impl ViewMode {
    fn is_day(&self) -> bool {
        matches!(self, Self::Day)
    }

    fn is_month(&self) -> bool {
        matches!(self, Self::Month)
    }

    fn is_year(&self) -> bool {
        matches!(self, Self::Year)
    }
}

#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    size: Size,
    state: Entity<CalendarState>,
    style: StyleRefinement,
    number_of_months: usize,
    display_locale: Locale,
    min_date: Option<NaiveDate>,
    max_date: Option<NaiveDate>,
}

pub struct CalendarState {
    focus_handle: FocusHandle,
    view_mode: ViewMode,
    date: Date,
    current_year: i32,
    current_month: u8,
    years: Vec<Vec<i32>>,
    year_page: i32,
    today: NaiveDate,
    min_date: Option<NaiveDate>,
    max_date: Option<NaiveDate>,
    year_bounds: (i32, i32),
}

impl CalendarState {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let today = Local::now().naive_local().date();
        Self {
            focus_handle: cx.focus_handle(),
            view_mode: ViewMode::Day,
            date: Date::Single(None),
            current_month: today.month() as u8,
            current_year: today.year(),
            years: vec![],
            year_page: 0,
            today,
            min_date: None,
            max_date: None,
            year_bounds: (0, 0),
        }
        .year_range((today.year() - 50, today.year() + 50))
    }

    pub fn set_date(&mut self, date: impl Into<Date>, _: &mut Window, cx: &mut Context<Self>) {
        let date = date.into();

        self.date = date;
        match self.date {
            Date::Single(Some(date)) => {
                self.current_month = date.month() as u8;
                self.current_year = date.year();
            },
            Date::Range(Some(start), _) => {
                self.current_month = start.month() as u8;
                self.current_year = start.year();
            },
            _ => {},
        }

        // Keep the year picker in sync with the displayed year: expand the
        // configured year range to cover it if needed, and point the
        // current page at the page containing it.
        self.ensure_year_in_range(self.current_year);
        self.year_page = year_page_for(&self.years, self.current_year);

        cx.notify()
    }

    /// Sync the calendar with picker-level bounds: store them, expand the
    /// year range so bound years are reachable in the year picker, and
    /// clear a pending range start that fell outside the new bounds
    /// (a committed range held by the picker is left unchanged).
    pub(crate) fn sync_bounds(
        &mut self,
        min_date: Option<NaiveDate>,
        max_date: Option<NaiveDate>,
        cx: &mut Context<Self>,
    ) {
        self.min_date = min_date;
        self.max_date = max_date;
        if let Some(min) = min_date {
            self.ensure_year_in_range(min.year());
        }
        if let Some(max) = max_date {
            self.ensure_year_in_range(max.year());
        }
        self.ensure_year_in_range(self.current_year);
        self.year_page = year_page_for(&self.years, self.current_year);
        if let Date::Range(Some(start), None) = self.date
            && date_outside_bounds(&start, self.min_date, self.max_date)
        {
            self.date = Date::Range(None, None);
        }
        cx.notify();
    }

    fn ensure_year_in_range(&mut self, year: i32) {
        let expanded = expand_year_range(self.year_bounds, year);
        if expanded != self.year_bounds {
            self.year_bounds = expanded;
            self.years = year_pages(expanded);
            self.year_page = year_page_for(&self.years, self.current_year);
        }
    }

    pub fn date(&self) -> Date {
        self.date
    }

    /// Set the year range of the calendar, default is 50 years before and after the current year.
    pub fn year_range(mut self, range: (i32, i32)) -> Self {
        self.apply_year_range(range);
        self
    }

    fn apply_year_range(&mut self, range: (i32, i32)) {
        self.year_bounds = range;
        self.years = year_pages(range);
        self.year_page = year_page_for(&self.years, self.current_year);
    }

    fn offset_year_month(&self, offset_month: usize) -> (i32, u32) {
        let mut month = self.current_month as i32 + offset_month as i32;
        let mut year = self.current_year;
        while month < 1 {
            month += 12;
            year -= 1;
        }
        while month > 12 {
            month -= 12;
            year += 1;
        }

        (year, month as u32)
    }

    fn has_prev_year_page(&self) -> bool {
        self.year_page > 0
    }

    fn has_next_year_page(&self) -> bool {
        self.year_page < self.years.len() as i32 - 1
    }

    fn prev_year_page(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.has_prev_year_page() {
            return;
        }

        self.year_page -= 1;
        cx.notify()
    }

    fn next_year_page(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.has_next_year_page() {
            return;
        }

        self.year_page += 1;
        cx.notify()
    }

    fn prev_month(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.current_month = if self.current_month == 1 {
            12
        } else {
            self.current_month - 1
        };
        self.current_year = if self.current_month == 12 {
            self.current_year - 1
        } else {
            self.current_year
        };
        cx.notify()
    }

    fn next_month(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.current_month = if self.current_month == 12 {
            1
        } else {
            self.current_month + 1
        };
        self.current_year = if self.current_month == 1 {
            self.current_year + 1
        } else {
            self.current_year
        };
        cx.notify()
    }

    fn month_name(&self, offset_month: usize, locale: &Locale) -> SharedString {
        let (year, month) = self.offset_year_month(offset_month);
        format_month_name(year, month, locale)
    }

    fn year_name(&self, offset_month: usize, locale: &Locale) -> SharedString {
        let (year, _) = self.offset_year_month(offset_month);
        format_year_name(year, locale)
    }

    fn set_view_mode(&mut self, mode: ViewMode, _: &mut Window, cx: &mut Context<Self>) {
        self.view_mode = mode;
        cx.notify();
    }
}

impl Render for CalendarState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl Calendar {
    /// Create a new calendar element with [`CalendarState`].
    pub fn new(state: &Entity<CalendarState>) -> Self {
        Self {
            id: ("calendar", state.entity_id()).into(),
            size: Size::default(),
            state: state.clone(),
            style: StyleRefinement::default(),
            number_of_months: 1,
            display_locale: locale!("en-US"),
            min_date: None,
            max_date: None,
        }
    }

    /// Set the earliest selectable date; earlier days render disabled and
    /// reject clicks. Default: no lower bound.
    pub fn min_date(mut self, date: impl Into<Option<NaiveDate>>) -> Self {
        self.min_date = date.into();
        self
    }

    /// Set the latest selectable date; later days render disabled and reject
    /// clicks. Default: no upper bound.
    pub fn max_date(mut self, date: impl Into<Option<NaiveDate>>) -> Self {
        self.max_date = date.into();
        self
    }

    /// Set number of months to show, default is 1.
    pub fn number_of_months(mut self, number_of_months: usize) -> Self {
        self.number_of_months = number_of_months;
        self
    }

    /// Set the locale used for calendar labels and week layout.
    pub fn display_locale(mut self, locale: impl Into<Locale>) -> Self {
        self.display_locale = locale.into();
        self
    }

    fn render_day(
        &self,
        d: &NaiveDate,
        offset_month: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let state = self.state.read(cx);
        let (_, month) = state.offset_year_month(offset_month);
        let day = format_day_name(d, &self.display_locale);
        let is_current_month = d.month() == month;
        let is_active = state.date.is_active(d);
        let is_in_range = state.date.is_in_range(d);

        let date = *d;
        let is_today = *d == state.today;
        let disabled = date_outside_bounds(d, self.min_date, self.max_date);
        let min_date = self.min_date;
        let max_date = self.max_date;

        let date_id: SharedString = format!("{}_{}", date.format("%Y-%m-%d"), offset_month).into();

        self.item_button(
            date_id,
            day,
            is_active,
            is_in_range,
            !is_current_month || disabled,
            disabled,
            window,
            cx,
        )
        .debug_selector(move || format!("gpfd-day-{}", date.format("%Y-%m-%d")))
        .when(is_today && !is_active, |this| {
            this.border_1().border_color(cx.theme().border)
        })
        .when(!disabled, |this| {
            this.on_click(window.listener_for(
                &self.state,
                move |view, _: &ClickEvent, window, cx| {
                    if view.date.is_single() {
                        view.set_date(date, window, cx);
                        cx.emit(CalendarEvent::Selected(view.date()));
                    } else {
                        let start = view.date.start();
                        let end = view.date.end();

                        if start.is_none() && end.is_none() {
                            view.set_date(Date::Range(Some(date), None), window, cx);
                        } else if start.is_some() && end.is_none() {
                            let start = start.unwrap();
                            if date < start || date_outside_bounds(&start, min_date, max_date) {
                                // Either the clicked day precedes the pending
                                // start, or the pending start fell outside
                                // bounds tightened at runtime since it was
                                // clicked. Never commit such a range: start a
                                // fresh pending range at the clicked day.
                                view.set_date(Date::Range(Some(date), None), window, cx);
                            } else {
                                view.set_date(Date::Range(Some(start), Some(date)), window, cx);
                            }
                        } else {
                            view.set_date(Date::Range(Some(date), None), window, cx);
                        }

                        if view.date.is_complete() {
                            cx.emit(CalendarEvent::Selected(view.date()));
                        }
                    }
                },
            ))
        })
    }

    fn render_header(&self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let current_year = state.current_year;
        let view_mode = state.view_mode;
        let disabled = view_mode.is_month();
        let multiple_months = self.number_of_months > 1;
        let icon_size = match self.size {
            Size::Small => Size::Small,
            Size::Large => Size::Medium,
            _ => Size::Medium,
        };

        h_flex()
            .gap_0p5()
            .justify_between()
            .items_center()
            .child(
                Button::new("prev")
                    .debug_selector(|| "gpfd-calendar-prev".to_string())
                    .icon(IconName::ArrowLeft)
                    .tab_stop(false)
                    .ghost()
                    .disabled(disabled)
                    .with_size(icon_size)
                    .when(view_mode.is_day(), |this| {
                        this.on_click(window.listener_for(&self.state, CalendarState::prev_month))
                    })
                    .when(view_mode.is_year(), |this| {
                        this.when(!state.has_prev_year_page(), |this| this.disabled(true))
                            .on_click(
                                window.listener_for(&self.state, CalendarState::prev_year_page),
                            )
                    }),
            )
            .when(!multiple_months, |this| {
                this.child(
                    h_flex()
                        .justify_center()
                        .gap_3()
                        .child(
                            Button::new("month")
                                .ghost()
                                .label(state.month_name(0, &self.display_locale))
                                .compact()
                                .tab_stop(false)
                                .with_size(self.size)
                                .selected(view_mode.is_month())
                                .on_click(window.listener_for(
                                    &self.state,
                                    move |view, _, window, cx| {
                                        if view_mode.is_month() {
                                            view.set_view_mode(ViewMode::Day, window, cx);
                                        } else {
                                            view.set_view_mode(ViewMode::Month, window, cx);
                                        }
                                        cx.notify();
                                    },
                                )),
                        )
                        .child(
                            Button::new("year")
                                .debug_selector(|| "gpfd-calendar-year-button".to_string())
                                .ghost()
                                .label(format_year_name(current_year, &self.display_locale))
                                .compact()
                                .tab_stop(false)
                                .with_size(self.size)
                                .selected(view_mode.is_year())
                                .on_click(window.listener_for(
                                    &self.state,
                                    |view, _, window, cx| {
                                        if view.view_mode.is_year() {
                                            view.set_view_mode(ViewMode::Day, window, cx);
                                        } else {
                                            view.set_view_mode(ViewMode::Year, window, cx);
                                        }
                                        cx.notify();
                                    },
                                )),
                        ),
                )
            })
            .when(multiple_months, |this| {
                this.child(h_flex().flex_1().justify_around().children(
                    (0..self.number_of_months).map(|n| {
                        h_flex()
                            .justify_center()
                            .map(|this| match self.size {
                                Size::Small => this.gap_2(),
                                Size::Large => this.gap_4(),
                                _ => this.gap_3(),
                            })
                            .child(state.month_name(n, &self.display_locale))
                            .child(state.year_name(n, &self.display_locale))
                    }),
                ))
            })
            .child(
                Button::new("next")
                    .debug_selector(|| "gpfd-calendar-next".to_string())
                    .icon(IconName::ArrowRight)
                    .ghost()
                    .tab_stop(false)
                    .disabled(disabled)
                    .with_size(icon_size)
                    .when(view_mode.is_day(), |this| {
                        this.on_click(window.listener_for(&self.state, CalendarState::next_month))
                    })
                    .when(view_mode.is_year(), |this| {
                        this.when(!state.has_next_year_page(), |this| this.disabled(true))
                            .on_click(
                                window.listener_for(&self.state, CalendarState::next_year_page),
                            )
                    }),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn item_button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        active: bool,
        secondary_active: bool,
        muted: bool,
        disabled: bool,
        _: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        h_flex()
            .id(id.into())
            .map(|this| match self.size {
                Size::Small => this.size_7().rounded(cx.theme().radius / 2.),
                Size::Large => this.size_10().rounded(cx.theme().radius * 2.),
                _ => this.size_9().rounded(cx.theme().radius),
            })
            .justify_center()
            .when(muted, |this| {
                this.text_color(if disabled {
                    cx.theme().muted_foreground.opacity(0.3)
                } else {
                    cx.theme().muted_foreground
                })
            })
            .when(secondary_active, |this| {
                this.bg(if muted {
                    cx.theme().accent.opacity(0.5)
                } else {
                    cx.theme().accent
                })
                .text_color(cx.theme().accent_foreground)
            })
            .when(!active && !disabled, |this| {
                this.hover(|this| {
                    this.bg(cx.theme().accent)
                        .text_color(cx.theme().accent_foreground)
                })
            })
            .when(active, |this| {
                this.bg(cx.theme().primary)
                    .text_color(cx.theme().primary_foreground)
            })
            .child(label.into())
    }

    fn render_days(&self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first_weekday = first_weekday(&self.display_locale);
        let weeks = weekday_names(&self.display_locale);
        let month_days = {
            let state = self.state.read(cx);
            (0..self.number_of_months)
                .map(|offset_month| {
                    let (year, month) = state.offset_year_month(offset_month);
                    (offset_month, days_in_month(year, month, first_weekday))
                })
                .collect::<Vec<_>>()
        };

        h_flex()
            .map(|this| match self.size {
                Size::Small => this.gap_3().text_sm(),
                Size::Large => this.gap_5().text_base(),
                _ => this.gap_4().text_sm(),
            })
            .justify_between()
            .children(month_days.iter().map(|(offset_month, days)| {
                v_flex()
                    .gap_0p5()
                    .child(
                        h_flex().gap_0p5().justify_between().children(
                            weeks
                                .iter()
                                .map(|week| self.render_week(week.clone(), window, cx)),
                        ),
                    )
                    .children(days.iter().map(|week| {
                        h_flex().gap_0p5().justify_between().children(
                            week.iter()
                                .map(|d| self.render_day(d, *offset_month, window, cx)),
                        )
                    }))
            }))
    }

    fn render_week(&self, week: impl Into<SharedString>, _: &mut Window, cx: &mut App) -> Div {
        h_flex()
            .map(|this| match self.size {
                Size::Small => this.size_7().rounded(cx.theme().radius / 2.0),
                Size::Large => this.size_10().rounded(cx.theme().radius),
                _ => this.size_9().rounded(cx.theme().radius),
            })
            .justify_center()
            .text_color(cx.theme().muted_foreground)
            .text_sm()
            .child(week.into())
    }

    fn render_months(&self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let months = month_names(&self.display_locale);
        let current_month = state.current_month;

        h_flex()
            .mt_3()
            .gap_0p5()
            .gap_y_3()
            .map(|this| match self.size {
                Size::Small => this.mt_2().gap_y_2().w(px(208.)),
                Size::Large => this.mt_4().gap_y_4().w(px(292.)),
                _ => this.mt_3().gap_y_3().w(px(264.)),
            })
            .justify_between()
            .flex_wrap()
            .children(
                months
                    .iter()
                    .enumerate()
                    .map(|(ix, month)| {
                        let active = (ix + 1) as u8 == current_month;

                        self.item_button(ix, month.clone(), active, false, false, false, window, cx)
                            .w(relative(0.3))
                            .text_sm()
                            .on_click(window.listener_for(
                                &self.state,
                                move |view, _, window, cx| {
                                    view.current_month = (ix + 1) as u8;
                                    view.set_view_mode(ViewMode::Day, window, cx);
                                    cx.notify();
                                },
                            ))
                    })
                    .collect::<Vec<_>>(),
            )
    }

    fn render_years(&self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let current_year = state.current_year;
        let current_page_years = current_year_page(&state.years, state.year_page).to_vec();

        h_flex()
            .id("years")
            .gap_0p5()
            .map(|this| match self.size {
                Size::Small => this.mt_2().gap_y_2().w(px(208.)),
                Size::Large => this.mt_4().gap_y_4().w(px(292.)),
                _ => this.mt_3().gap_y_3().w(px(264.)),
            })
            .justify_between()
            .flex_wrap()
            .children(
                current_page_years
                    .iter()
                    .enumerate()
                    .map(|(ix, year)| {
                        let year = *year;
                        let active = year == current_year;

                        self.item_button(
                            ix,
                            format_year_name(year, &self.display_locale),
                            active,
                            false,
                            false,
                            false,
                            window,
                            cx,
                        )
                        .debug_selector(move || format!("gpfd-year-{year}"))
                        .w(relative(0.2))
                        .on_click(window.listener_for(
                            &self.state,
                            move |view, _, window, cx| {
                                view.current_year = year;
                                view.set_view_mode(ViewMode::Day, window, cx);
                                cx.notify();
                            },
                        ))
                    })
                    .collect::<Vec<_>>(),
            )
    }
}

impl Sizable for Calendar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Calendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl EventEmitter<CalendarEvent> for CalendarState {}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view_mode = self.state.read(cx).view_mode;

        v_flex()
            .id(self.id.clone())
            .track_focus(&self.state.read(cx).focus_handle)
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius_lg)
            .p_3()
            .gap_0p5()
            .refine_style(&self.style)
            .child(self.render_header(window, cx))
            .child(
                v_flex()
                    .when(view_mode.is_day(), |this| {
                        this.child(self.render_days(window, cx))
                    })
                    .when(view_mode.is_month(), |this| {
                        this.child(self.render_months(window, cx))
                    })
                    .when(view_mode.is_year(), |this| {
                        this.child(self.render_years(window, cx))
                    }),
            )
    }
}

fn first_weekday(locale: &Locale) -> Weekday {
    WeekInformation::try_new(WeekPreferences::from(locale))
        .map(|info| info.first_weekday)
        .unwrap_or(Weekday::Sunday)
}

fn date_outside_bounds(
    date: &NaiveDate,
    min_date: Option<NaiveDate>,
    max_date: Option<NaiveDate>,
) -> bool {
    min_date.is_some_and(|min| *date < min) || max_date.is_some_and(|max| *date > max)
}

/// Expand a (start, end-exclusive) year range so it contains 'year'.
/// An empty or reversed range is treated as containing no years and is
/// replaced by the single year.
fn expand_year_range(range: (i32, i32), year: i32) -> (i32, i32) {
    if range.0 <= year && year < range.1 {
        return range;
    }
    if range.0 >= range.1 {
        return (year, year + 1);
    }
    (range.0.min(year), range.1.max(year + 1))
}

fn year_pages(range: (i32, i32)) -> Vec<Vec<i32>> {
    (range.0..range.1)
        .collect::<Vec<_>>()
        .chunks(20)
        .map(|chunk| chunk.to_vec())
        .collect()
}

fn year_page_for(pages: &[Vec<i32>], year: i32) -> i32 {
    pages
        .iter()
        .position(|years| years.contains(&year))
        .unwrap_or(0) as i32
}

fn current_year_page(years: &[Vec<i32>], year_page: i32) -> &[i32] {
    years
        .get(usize::try_from(year_page).unwrap_or(usize::MAX))
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn days_in_month(year: i32, month: u32, first_weekday: Weekday) -> Vec<Vec<NaiveDate>> {
    let first_day = NaiveDate::from_ymd_opt(year, month, 1).expect("valid calendar month");
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .expect("valid following calendar month");
    let days_in_month = next_month.signed_duration_since(first_day).num_days() as u32;
    let leading_days = (7 + first_day.weekday().num_days_from_sunday() as i32
        - days_since_sunday(first_weekday) as i32)
        % 7;
    let grid_start = first_day
        .checked_sub_signed(Duration::days(i64::from(leading_days)))
        .expect("valid calendar grid start");

    let row_count = ((leading_days as u32 + days_in_month).div_ceil(7)).max(6);
    (0..row_count)
        .map(|week| {
            (0..7)
                .map(|weekday| {
                    grid_start
                        .checked_add_signed(Duration::days(i64::from(week * 7 + weekday)))
                        .expect("valid calendar grid date")
                })
                .collect()
        })
        .collect()
}

fn weekday_names(locale: &Locale) -> Vec<SharedString> {
    let first_weekday = first_weekday(locale);

    (0..7)
        .map(|offset| {
            let weekday = add_weekdays(first_weekday, offset);
            date_format::format_weekday(locale, weekday)
                .map(SharedString::from)
                .unwrap_or_else(|| fallback_weekday_name(weekday))
        })
        .collect()
}

fn month_names(locale: &Locale) -> Vec<SharedString> {
    (1..=12)
        .map(|month| format_month_name(2025, month, locale))
        .collect()
}

fn format_month_name(year: i32, month: u32, locale: &Locale) -> SharedString {
    let formatted = u8::try_from(month)
        .ok()
        .and_then(|month| IcuDate::try_new_gregorian(year, month, 1).ok())
        .and_then(|icu_date| {
            date_format::format_date(DateFormatKind::MonthLong, locale, &icu_date)
        });

    formatted
        .unwrap_or_else(|| fallback_month_name(month).to_string())
        .into()
}

fn format_year_name(year: i32, locale: &Locale) -> SharedString {
    let formatted = IcuDate::try_new_gregorian(year, 1, 1)
        .ok()
        .and_then(|icu_date| {
            date_format::format_date(DateFormatKind::YearMedium, locale, &icu_date)
        });

    formatted.unwrap_or_else(|| year.to_string()).into()
}

fn format_day_name(date: &NaiveDate, locale: &Locale) -> SharedString {
    let formatted = u8::try_from(date.month())
        .ok()
        .zip(u8::try_from(date.day()).ok())
        .and_then(|(month, day)| IcuDate::try_new_gregorian(date.year(), month, day).ok())
        .and_then(|icu_date| date_format::format_date(DateFormatKind::DayShort, locale, &icu_date));

    formatted.unwrap_or_else(|| date.day().to_string()).into()
}

fn add_weekdays(weekday: Weekday, offset: u8) -> Weekday {
    Weekday::from_days_since_sunday(days_since_sunday(weekday) as isize + isize::from(offset))
}

fn days_since_sunday(weekday: Weekday) -> u8 {
    match weekday {
        Weekday::Sunday => 0,
        Weekday::Monday => 1,
        Weekday::Tuesday => 2,
        Weekday::Wednesday => 3,
        Weekday::Thursday => 4,
        Weekday::Friday => 5,
        Weekday::Saturday => 6,
    }
}

fn fallback_weekday_name(weekday: Weekday) -> SharedString {
    match weekday {
        Weekday::Sunday => "Sun",
        Weekday::Monday => "Mon",
        Weekday::Tuesday => "Tue",
        Weekday::Wednesday => "Wed",
        Weekday::Thursday => "Thu",
        Weekday::Friday => "Fri",
        Weekday::Saturday => "Sat",
    }
    .into()
}

fn fallback_month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use icu_calendar::types::Weekday;
    use icu_locale_core::{Locale, locale};

    use gpui::TestAppContext;

    use super::{
        CalendarState, current_year_page, days_in_month, expand_year_range, first_weekday,
        format_day_name, format_month_name, weekday_names, year_page_for, year_pages,
    };

    fn month_names_for(locale: &Locale) -> Vec<String> {
        (1..=12)
            .map(|month| format_month_name(2025, month, locale).to_string())
            .collect()
    }

    #[test]
    fn formats_month_names_with_icu4x() {
        assert_eq!(
            format_month_name(2025, 1, &locale!("fr-FR")).to_string(),
            "janvier"
        );
    }

    #[test]
    fn orders_weekdays_by_locale() {
        assert_eq!(first_weekday(&locale!("en-US")), Weekday::Sunday);
        assert_eq!(first_weekday(&locale!("fr-FR")), Weekday::Monday);

        let weeks = weekday_names(&locale!("fr-FR"))
            .into_iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>();

        assert_eq!(weeks.first().map(String::as_str), Some("lun."));
    }

    #[test]
    fn weekday_names_are_identical_after_locale_switch_and_cache_hit() {
        let fr_first = weekday_names(&locale!("fr-FR"));
        let en = weekday_names(&locale!("en-US"));
        let fr_again = weekday_names(&locale!("fr-FR"));

        assert_eq!(fr_first, fr_again);
        assert_ne!(fr_first, en);
    }

    #[test]
    fn month_and_day_names_are_identical_after_locale_switch_and_cache_hit() {
        let fr_months_first = month_names_for(&locale!("fr-FR"));
        let en_months = month_names_for(&locale!("en-US"));
        let fr_day_first = format_day_name(
            &NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(),
            &locale!("fr-FR"),
        );

        let fr_months_again = month_names_for(&locale!("fr-FR"));
        let fr_day_again = format_day_name(
            &NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(),
            &locale!("fr-FR"),
        );

        assert_eq!(fr_months_first, fr_months_again);
        assert_ne!(fr_months_first, en_months);
        assert_eq!(fr_day_first, fr_day_again);
    }

    #[test]
    fn lays_out_days_from_locale_first_weekday() {
        let us_days = days_in_month(2025, 9, Weekday::Sunday);
        assert_eq!(us_days[0][0], NaiveDate::from_ymd_opt(2025, 8, 31).unwrap());
        assert_eq!(us_days[0][1], NaiveDate::from_ymd_opt(2025, 9, 1).unwrap());

        let fr_days = days_in_month(2025, 9, Weekday::Monday);
        assert_eq!(fr_days[0][0], NaiveDate::from_ymd_opt(2025, 9, 1).unwrap());
        assert_eq!(fr_days[0][6], NaiveDate::from_ymd_opt(2025, 9, 7).unwrap());
    }

    #[test]
    fn bounds_disable_only_out_of_bounds_days() {
        use super::date_outside_bounds;

        let min = NaiveDate::from_ymd_opt(2025, 1, 5).unwrap();
        let max = NaiveDate::from_ymd_opt(2025, 1, 20).unwrap();
        let below = NaiveDate::from_ymd_opt(2025, 1, 4).unwrap();
        let above = NaiveDate::from_ymd_opt(2025, 1, 21).unwrap();
        let inside_low = NaiveDate::from_ymd_opt(2025, 1, 5).unwrap();
        let inside_high = NaiveDate::from_ymd_opt(2025, 1, 20).unwrap();
        let inside = NaiveDate::from_ymd_opt(2025, 1, 10).unwrap();

        assert!(date_outside_bounds(&below, Some(min), Some(max)));
        assert!(date_outside_bounds(&above, Some(min), Some(max)));
        assert!(!date_outside_bounds(&inside_low, Some(min), Some(max)));
        assert!(!date_outside_bounds(&inside_high, Some(min), Some(max)));
        assert!(!date_outside_bounds(&inside, Some(min), Some(max)));

        assert!(date_outside_bounds(&below, Some(min), None));
        assert!(!date_outside_bounds(&above, Some(min), None));
        assert!(date_outside_bounds(&above, None, Some(max)));
        assert!(!date_outside_bounds(&below, None, Some(max)));

        for day in [below, inside, above] {
            assert!(!date_outside_bounds(&day, None, None));
        }
    }

    #[test]
    fn empty_year_range_leaves_no_pages_and_renders_no_years() {
        let pages = year_pages((2026, 2026));
        assert!(pages.is_empty());
        assert_eq!(year_page_for(&pages, 2026), 0);
        assert!(current_year_page(&pages, 0).is_empty());

        assert!(year_pages((2100, 1900)).is_empty());
    }

    #[test]
    fn year_pages_chunk_by_twenty_and_locate_the_current_year() {
        let pages = year_pages((2000, 2060));
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[0].first(), Some(&2000));
        assert_eq!(pages[0].last(), Some(&2019));
        assert_eq!(pages[2].last(), Some(&2059));

        assert_eq!(year_page_for(&pages, 2000), 0);
        assert_eq!(year_page_for(&pages, 2026), 1);
        assert_eq!(year_page_for(&pages, 2059), 2);
        assert_eq!(year_page_for(&pages, 3000), 0);
    }

    #[test]
    fn expand_year_range_covers_bound_and_current_years() {
        // Already containing the year: unchanged.
        assert_eq!(expand_year_range((1976, 2076), 2025), (1976, 2076));
        assert_eq!(expand_year_range((1976, 2076), 1976), (1976, 2076));
        assert_eq!(expand_year_range((1976, 2076), 2075), (1976, 2076));
        // Bound years outside the default range expand it, keeping the end
        // exclusive so the bound year itself is included in the pages.
        assert_eq!(expand_year_range((1976, 2076), 1900), (1900, 2076));
        assert_eq!(expand_year_range((1976, 2076), 2076), (1976, 2077));
        assert_eq!(expand_year_range((1976, 2076), 2100), (1976, 2101));
        // Empty or reversed ranges contain no years; expansion starts from
        // the requested year alone.
        assert_eq!(expand_year_range((2026, 2026), 2026), (2026, 2027));
        assert_eq!(expand_year_range((2100, 1900), 2025), (2025, 2026));
        // The expanded range really yields a page containing the year.
        let pages = year_pages(expand_year_range((1976, 2076), 1900));
        assert_eq!(pages.first().and_then(|page| page.first()), Some(&1900));
    }

    #[gpui::test]
    async fn set_date_moves_year_page_to_the_page_containing_the_selected_year(
        cx: &mut TestAppContext,
    ) {
        let (state, cx) = cx
            .add_window_view(|window, cx| CalendarState::new(window, cx).year_range((2000, 2060)));

        // A year below the configured range expands the range and lands on
        // the first page, which now contains 1900.
        state.update_in(cx, |state, window, cx| {
            state.set_date(NaiveDate::from_ymd_opt(1900, 1, 15).unwrap(), window, cx);
        });
        cx.read(|app| {
            let state = state.read(app);
            assert_eq!(state.current_year, 1900);
            assert_eq!(state.year_page, year_page_for(&state.years, 1900));
            assert_eq!(state.year_page, 0, "1900 is on the first expanded page");
            assert!(
                current_year_page(&state.years, state.year_page).contains(&1900),
                "the current page must contain the selected year 1900: {:?}",
                state.years
            );
        });

        // A year at/above the exclusive end also expands the range and
        // moves the page to the (new) last page containing 2060.
        state.update_in(cx, |state, window, cx| {
            state.set_date(NaiveDate::from_ymd_opt(2060, 6, 15).unwrap(), window, cx);
        });
        cx.read(|app| {
            let state = state.read(app);
            assert_eq!(state.current_year, 2060);
            assert_eq!(state.year_page, year_page_for(&state.years, 2060));
            assert!(
                current_year_page(&state.years, state.year_page).contains(&2060),
                "the current page must contain the selected year 2060: {:?}",
                state.years
            );
            assert_ne!(state.year_page, 0, "2060 must not stay on the 1900 page");
        });
    }

    #[test]
    fn out_of_bounds_year_pages_render_nothing_instead_of_panicking() {
        let pages = year_pages((2000, 2060));
        assert_eq!(current_year_page(&pages, 0).first(), Some(&2000));
        assert_eq!(current_year_page(&pages, 1).first(), Some(&2020));
        assert!(current_year_page(&pages, 3).is_empty());
        assert!(current_year_page(&pages, -1).is_empty());
    }
}
