use gpui_form_derive::GpuiForm;

#[allow(dead_code)]
struct Inner;

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct Form {
    #[gpui_form(component(input))]
    country: Option<String>,

    #[gpui_form(component(phone_input(country = country)))]
    #[koruma(nested)]
    phone: Option<Inner>,
}

fn main() {}
