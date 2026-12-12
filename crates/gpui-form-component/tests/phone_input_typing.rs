use gpui::{
    AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, Window, div, px,
};
use gpui_form::GpuiForm;
use gpui_kit::component::input::{Input, InputState};

#[derive(Clone, Debug, Default, GpuiForm, PartialEq)]
struct PhoneTyping {
    #[gpui_form(component(phone_input(region = "US")))]
    phone: String,
}

struct PhoneView {
    phone: Entity<InputState>,
}

impl Render for PhoneView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(240.)).h(px(32.)).child(Input::new(&self.phone))
    }
}

#[gpui::test]
async fn generated_phone_input_accepts_char_by_char_typing_and_backspace_but_rejects_letters(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);

    let (view, cx) = cx.add_window_view(|window, cx| {
        let phone = cx.new(|cx| PhoneTypingFormComponents::phone_phone_input(window, cx));
        PhoneView { phone }
    });
    let phone = cx.read(|app| view.read(app).phone.clone());
    let value =
        |cx: &mut gpui::VisualTestContext| cx.read(|app| phone.read(app).value().to_string());

    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    phone.update_in(cx, |state, window, cx| {
        let handle = state.focus_handle(cx);
        window.focus(&handle, cx);
    });
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });

    const FULL: &str = "+1 (415) 555-2671";

    // Type the full number one character at a time: every accepted prefix
    // must land, proving the entity-layer draft gate is prefix-safe.
    let mut prefix = String::new();
    for ch in FULL.chars() {
        cx.simulate_input(&ch.to_string());
        prefix.push(ch);
        assert_eq!(
            value(cx),
            prefix,
            "typing {ch:?} must extend the value to {prefix:?}"
        );
    }
    assert_eq!(value(cx), FULL);

    // A letter is rejected by the draft gate without changing the value.
    cx.simulate_input("a");
    assert_eq!(
        value(cx),
        FULL,
        "letter input must be rejected by the phone draft gate"
    );

    // Backspace removes the last character and lands on the valid prefix.
    cx.simulate_keystrokes("backspace");
    assert_eq!(
        value(cx),
        "+1 (415) 555-267",
        "backspace must succeed through the draft gate"
    );

    // Typing continues from the backspaced prefix.
    cx.simulate_input("1");
    assert_eq!(value(cx), FULL);
}
