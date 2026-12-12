use gpui::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, Window,
};
use gpui_form_component::date_picker::{
    DatePicker, DatePickerState, DateRangePicker, DateRangePickerState, civil_date,
};
use gpui_kit::component::Disableable as _;
use jiff::civil::date;

struct DatePickerView {
    state: Entity<DatePickerState>,
}

impl Render for DatePickerView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DatePicker::new(&self.state)
    }
}

struct SingleMonthDatePickerView {
    state: Entity<DatePickerState>,
}

impl Render for SingleMonthDatePickerView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DatePicker::new(&self.state).number_of_months(1)
    }
}

struct ToggleableDatePickerView {
    state: Entity<DatePickerState>,
    disabled: bool,
}

impl Render for ToggleableDatePickerView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DatePicker::new(&self.state).disabled(self.disabled)
    }
}

struct DateRangePickerView {
    state: Entity<DateRangePickerState>,
}

impl Render for DateRangePickerView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DateRangePicker::new(&self.state)
    }
}

fn draw_frame(cx: &mut gpui::VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn day_bounds(cx: &mut gpui::VisualTestContext, day: &'static str) -> gpui::Point<gpui::Pixels> {
    cx.debug_bounds(day)
        .unwrap_or_else(|| panic!("day cell {day} is missing from the rendered frame"))
        .center()
}

fn picker_date(
    cx: &gpui::VisualTestContext,
    view: &Entity<DatePickerView>,
) -> Option<jiff::civil::Date> {
    cx.read(|app| view.read(app).state.read(app).date())
}

fn picker_range(
    cx: &gpui::VisualTestContext,
    view: &Entity<DateRangePickerView>,
) -> (Option<jiff::civil::Date>, Option<jiff::civil::Date>) {
    cx.read(|app| view.read(app).state.read(app).range())
}

fn seeded_date_picker(window: &mut Window, cx: &mut Context<DatePickerView>) -> DatePickerView {
    let state = cx.new(|cx| {
        DatePickerState::new(window, cx)
            .min_date(date(2025, 1, 5))
            .max_date(date(2025, 1, 20))
    });
    state.update(cx, |state, cx| {
        state.set_date(date(2025, 1, 10), window, cx);
    });

    DatePickerView { state }
}

fn seeded_date_range_picker(
    window: &mut Window,
    cx: &mut Context<DateRangePickerView>,
) -> DateRangePickerView {
    let state = cx.new(|cx| {
        DateRangePickerState::new(window, cx)
            .min_date(date(2025, 1, 5))
            .max_date(date(2025, 1, 20))
    });
    state.update(cx, |state, cx| {
        state.set_range(date(2025, 1, 10), None, window, cx);
    });

    DateRangePickerView { state }
}

#[gpui::test]
async fn out_of_bounds_days_reject_clicks_and_in_bounds_days_still_select(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);

    let (view, cx) = cx.add_window_view(seeded_date_picker);
    draw_frame(cx);

    let input = cx
        .debug_bounds("gpfd-date-picker-input")
        .expect("the date picker input must be in the frame")
        .center();
    cx.simulate_click(input, Modifiers::none());
    draw_frame(cx);
    day_bounds(cx, "gpfd-day-2025-01-25");

    let past_max = day_bounds(cx, "gpfd-day-2025-01-25");
    cx.simulate_click(past_max, Modifiers::none());
    assert_eq!(
        picker_date(cx, &view),
        Some(date(2025, 1, 10)),
        "a day past max_date must reject selection"
    );

    let before_min = day_bounds(cx, "gpfd-day-2025-01-01");
    cx.simulate_click(before_min, Modifiers::none());
    assert_eq!(
        picker_date(cx, &view),
        Some(date(2025, 1, 10)),
        "a day before min_date must reject selection"
    );

    let inside = day_bounds(cx, "gpfd-day-2025-01-15");
    cx.simulate_click(inside, Modifiers::none());
    assert_eq!(
        picker_date(cx, &view),
        Some(date(2025, 1, 15)),
        "an in-bounds day must keep selecting"
    );
    draw_frame(cx);
    assert!(
        cx.debug_bounds("gpfd-day-2025-01-20").is_none(),
        "the popup must close after a completed selection"
    );
}

#[gpui::test]
async fn range_picker_rejects_out_of_bounds_ends_and_completes_in_bounds_ranges(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);

    let (view, cx) = cx.add_window_view(seeded_date_range_picker);
    draw_frame(cx);

    let input = cx
        .debug_bounds("gpfd-date-range-picker-input")
        .expect("the date range picker input must be in the frame")
        .center();
    cx.simulate_click(input, Modifiers::none());
    draw_frame(cx);
    day_bounds(cx, "gpfd-day-2025-01-25");

    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 10)), None),
        "the seeded partial range is the picker's value"
    );

    let start = day_bounds(cx, "gpfd-day-2025-01-06");
    cx.simulate_click(start, Modifiers::none());
    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 10)), None),
        "the range stays uncommitted until complete"
    );

    let past_max = day_bounds(cx, "gpfd-day-2025-01-25");
    cx.simulate_click(past_max, Modifiers::none());
    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 10)), None),
        "an out-of-bounds day must not complete the range"
    );

    let end = day_bounds(cx, "gpfd-day-2025-01-18");
    cx.simulate_click(end, Modifiers::none());
    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 6)), Some(date(2025, 1, 18))),
        "in-bounds endpoints must complete and commit the range"
    );
}

#[test]
fn civil_date_constructs_jiff_dates_in_const_context() {
    const BOUND: jiff::civil::Date = civil_date(2025, 1, 5);
    assert_eq!(BOUND, date(2025, 1, 5));
    assert_eq!(civil_date(2024, 2, 29), date(2024, 2, 29));
}

#[gpui::test]
async fn set_min_and_max_date_update_date_picker_bounds(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);

    let (state, cx) = cx.add_window_view(DatePickerState::new);
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), None);
        assert_eq!(state.max_date_bound(), None);
    });

    state.update_in(cx, |state, _window, cx| {
        state.set_min_date(date(2025, 1, 5), cx);
        state.set_max_date(date(2025, 1, 20), cx);
    });
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), Some(date(2025, 1, 5)));
        assert_eq!(state.max_date_bound(), Some(date(2025, 1, 20)));
    });

    state.update_in(cx, |state, _window, cx| {
        state.set_min_date(date(2025, 1, 3), cx);
    });
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), Some(date(2025, 1, 3)));
        assert_eq!(state.max_date_bound(), Some(date(2025, 1, 20)));
    });

    state.update_in(cx, |state, _window, cx| {
        state.set_min_date(None::<jiff::civil::Date>, cx);
        state.set_max_date(None::<jiff::civil::Date>, cx);
    });
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), None);
        assert_eq!(state.max_date_bound(), None);
    });
}

#[gpui::test]
async fn set_min_and_max_date_update_range_picker_bounds(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);

    let (state, cx) = cx.add_window_view(DateRangePickerState::new);
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), None);
        assert_eq!(state.max_date_bound(), None);
    });

    state.update_in(cx, |state, _window, cx| {
        state.set_min_date(date(2025, 1, 5), cx);
        state.set_max_date(date(2025, 1, 20), cx);
    });
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), Some(date(2025, 1, 5)));
        assert_eq!(state.max_date_bound(), Some(date(2025, 1, 20)));
    });

    state.update_in(cx, |state, _window, cx| {
        state.set_max_date(date(2025, 1, 31), cx);
        state.set_min_date(None::<jiff::civil::Date>, cx);
    });
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), None);
        assert_eq!(state.max_date_bound(), Some(date(2025, 1, 31)));
    });

    state.update_in(cx, |state, _window, cx| {
        state.set_max_date(None::<jiff::civil::Date>, cx);
    });
    cx.read(|app| {
        let state = state.read(app);
        assert_eq!(state.min_date_bound(), None);
        assert_eq!(state.max_date_bound(), None);
    });
}

#[gpui::test]
async fn runtime_set_min_max_while_open_disables_previously_enabled_days(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    // Start unbounded, seeded 2025-01-10, open calendar, then tighten bounds at runtime.
    fn unbounded(window: &mut Window, cx: &mut Context<DatePickerView>) -> DatePickerView {
        let state = cx.new(|cx| DatePickerState::new(window, cx));
        state.update(cx, |state, cx| {
            state.set_date(date(2025, 1, 10), window, cx)
        });
        DatePickerView { state }
    }
    let (view, cx) = cx.add_window_view(unbounded);
    draw_frame(cx);
    let input = cx
        .debug_bounds("gpfd-date-picker-input")
        .expect("input")
        .center();
    cx.simulate_click(input, Modifiers::none());
    draw_frame(cx);
    // Day 2025-01-25 is enabled before bounds are set.
    let past_max_before = day_bounds(cx, "gpfd-day-2025-01-25");
    let _ = past_max_before;
    // Tighten bounds while picker is open.
    let picker_state = cx.read(|app| view.read(app).state.clone());
    picker_state.update_in(cx, |state, _window, cx| {
        state.set_min_date(date(2025, 1, 5), cx);
        state.set_max_date(date(2025, 1, 20), cx);
    });
    draw_frame(cx);
    // Previously-enabled 25th must now reject clicks.
    let past_max = day_bounds(cx, "gpfd-day-2025-01-25");
    cx.simulate_click(past_max, Modifiers::none());
    assert_eq!(
        picker_date(cx, &view),
        Some(date(2025, 1, 10)),
        "runtime max bound must reject previously-enabled day"
    );
    let before_min = day_bounds(cx, "gpfd-day-2025-01-01");
    cx.simulate_click(before_min, Modifiers::none());
    assert_eq!(
        picker_date(cx, &view),
        Some(date(2025, 1, 10)),
        "runtime min bound must reject previously-enabled day"
    );
    let inside = day_bounds(cx, "gpfd-day-2025-01-15");
    cx.simulate_click(inside, Modifiers::none());
    assert_eq!(
        picker_date(cx, &view),
        Some(date(2025, 1, 15)),
        "in-bounds day still selects after runtime bounds"
    );
}

#[gpui::test]
async fn runtime_tightened_min_date_invalidates_pending_range_start(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);

    let (view, cx) = cx.add_window_view(seeded_date_range_picker);
    draw_frame(cx);

    let input = cx
        .debug_bounds("gpfd-date-range-picker-input")
        .expect("the date range picker input must be in the frame")
        .center();
    cx.simulate_click(input, Modifiers::none());
    draw_frame(cx);

    // Click an in-bounds start: pending only, picker value unchanged.
    let start = day_bounds(cx, "gpfd-day-2025-01-06");
    cx.simulate_click(start, Modifiers::none());
    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 10)), None),
        "the range stays uncommitted until complete"
    );

    // Tighten the minimum past the pending start at runtime.
    let picker_state = cx.read(|app| view.read(app).state.clone());
    picker_state.update_in(cx, |state, _window, cx| {
        state.set_min_date(date(2025, 1, 10), cx);
    });
    draw_frame(cx);

    // Completing against the stale pending start must not commit
    // (2025-01-06, 2025-01-15); the click starts a fresh pending range.
    let end = day_bounds(cx, "gpfd-day-2025-01-15");
    cx.simulate_click(end, Modifiers::none());
    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 10)), None),
        "a pending start outside tightened bounds must not complete a range"
    );

    // The next click completes the fresh range cleanly.
    let end = day_bounds(cx, "gpfd-day-2025-01-18");
    cx.simulate_click(end, Modifiers::none());
    assert_eq!(
        picker_range(cx, &view),
        (Some(date(2025, 1, 15)), Some(date(2025, 1, 18))),
        "the fresh pending start must complete and commit the range"
    );
}

#[gpui::test]
async fn min_date_year_is_reachable_in_year_picker(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);

    fn seeded_1900(
        window: &mut Window,
        cx: &mut Context<SingleMonthDatePickerView>,
    ) -> SingleMonthDatePickerView {
        let state = cx.new(|cx| DatePickerState::new(window, cx).min_date(date(1900, 1, 1)));
        state.update(cx, |state, cx| {
            state.set_date(date(2025, 1, 10), window, cx);
        });
        SingleMonthDatePickerView { state }
    }
    let (view, cx) = cx.add_window_view(seeded_1900);
    draw_frame(cx);

    let input = cx
        .debug_bounds("gpfd-date-picker-input")
        .expect("the date picker input must be in the frame")
        .center();
    cx.simulate_click(input, Modifiers::none());
    draw_frame(cx);

    let year_button = cx
        .debug_bounds("gpfd-calendar-year-button")
        .expect("the year picker button must be in the frame")
        .center();
    cx.simulate_click(year_button, Modifiers::none());
    draw_frame(cx);

    // Page backwards until 1900 appears; it is reachable only because the
    // min bound expanded the calendar year range.
    let mut found = false;
    for _ in 0..30 {
        if cx.debug_bounds("gpfd-year-1900").is_some() {
            found = true;
            break;
        }
        let prev = cx
            .debug_bounds("gpfd-calendar-prev")
            .expect("the previous-page button must be in the frame")
            .center();
        cx.simulate_click(prev, Modifiers::none());
        draw_frame(cx);
    }
    assert!(found, "year 1900 must be reachable in the year picker");

    let year_1900 = cx
        .debug_bounds("gpfd-year-1900")
        .expect("year 1900 cell")
        .center();
    cx.simulate_click(year_1900, Modifiers::none());
    draw_frame(cx);
    day_bounds(cx, "gpfd-day-1900-01-15");
    assert_eq!(
        cx.read(|app| view.read(app).state.read(app).date()),
        Some(date(2025, 1, 10)),
        "navigating years must not change the selected date"
    );
}

#[gpui::test]
async fn disabled_picker_does_not_render_open_popup(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);

    fn seeded_enabled(
        window: &mut Window,
        cx: &mut Context<ToggleableDatePickerView>,
    ) -> ToggleableDatePickerView {
        let state = cx.new(|cx| {
            DatePickerState::new(window, cx)
                .min_date(date(2025, 1, 5))
                .max_date(date(2025, 1, 20))
        });
        state.update(cx, |state, cx| {
            state.set_date(date(2025, 1, 10), window, cx);
        });
        ToggleableDatePickerView {
            state,
            disabled: false,
        }
    }
    let (view, cx) = cx.add_window_view(seeded_enabled);
    draw_frame(cx);

    let input = cx
        .debug_bounds("gpfd-date-picker-input")
        .expect("the date picker input must be in the frame")
        .center();
    cx.simulate_click(input, Modifiers::none());
    draw_frame(cx);
    day_bounds(cx, "gpfd-day-2025-01-15");

    view.update_in(cx, |view, _window, _cx| {
        view.disabled = true;
    });
    draw_frame(cx);
    assert!(
        cx.debug_bounds("gpfd-day-2025-01-15").is_none(),
        "a disabled picker must not render an interactive open popup"
    );

    view.update_in(cx, |view, _window, _cx| {
        view.disabled = false;
    });
    draw_frame(cx);
    day_bounds(cx, "gpfd-day-2025-01-15");
}
