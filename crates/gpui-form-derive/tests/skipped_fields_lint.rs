#![deny(warnings)]

use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct SixSkipped {
    #[gpui_form(component(input))]
    name: String,

    #[gpui_form(skip)]
    a: u32,
    #[gpui_form(skip)]
    b: u32,
    #[gpui_form(skip)]
    c: u32,
    #[gpui_form(skip)]
    d: u32,
    #[gpui_form(skip)]
    e: u32,
    #[gpui_form(skip)]
    f: u32,
}

#[derive(GpuiForm)]
struct SevenSkipped {
    #[gpui_form(component(input))]
    name: String,

    #[gpui_form(skip)]
    a: u32,
    #[gpui_form(skip)]
    b: u32,
    #[gpui_form(skip)]
    c: u32,
    #[gpui_form(skip)]
    d: u32,
    #[gpui_form(skip)]
    e: u32,
    #[gpui_form(skip)]
    f: u32,
    #[gpui_form(skip)]
    g: u32,
}

#[test]
fn into_original_reconstructs_with_six_skipped_fields_without_clippy_warnings() {
    let holder = SixSkippedFormValueHolder::from(SixSkipped {
        name: "ada".to_string(),
        a: 1,
        b: 2,
        c: 3,
        d: 4,
        e: 5,
        f: 6,
    });
    let back = holder
        .into_original(10, 20, 30, 40, 50, 60)
        .expect("six skipped fields reconstruct");
    assert_eq!(back.name, "ada");
    assert_eq!(
        (back.a, back.b, back.c, back.d, back.e, back.f),
        (10, 20, 30, 40, 50, 60)
    );
}

#[test]
fn into_original_reconstructs_with_seven_skipped_fields_without_clippy_warnings() {
    let holder = SevenSkippedFormValueHolder::from(SevenSkipped {
        name: "grace".to_string(),
        a: 1,
        b: 2,
        c: 3,
        d: 4,
        e: 5,
        f: 6,
        g: 7,
    });
    let back = holder
        .into_original(10, 20, 30, 40, 50, 60, 70)
        .expect("seven skipped fields reconstruct");
    assert_eq!(back.name, "grace");
    assert_eq!(
        (back.a, back.b, back.c, back.d, back.e, back.f, back.g),
        (10, 20, 30, 40, 50, 60, 70)
    );
}
