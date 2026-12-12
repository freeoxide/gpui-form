use gpui_form_derive::GpuiForm;

#[allow(dead_code)]
struct Inner;

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct Form {
    #[gpui_form(component(switch))]
    flag: bool,

    #[gpui_form(component(input), required_if = flag)]
    #[koruma(nested)]
    legacy: Option<Inner>,
}

fn main() {}
