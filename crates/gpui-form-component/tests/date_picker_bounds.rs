use gpui::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, Window,
};
use gpui_form_component::date_picker::{
    DatePicker, DatePickerState, DateRangePicker, DateRangePickerState, civil_date,
};
use jiff::civil::date;

struct DatePickerView {
    state: Entity<DatePickerState>,
}

impl Render for DatePickerView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DatePicker::new(&self.state)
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
