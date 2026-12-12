use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Picnic {
    #[gpui_form(component(date_picker(min = "bad-date")))]
    day: Option<String>,
}

fn main() {}