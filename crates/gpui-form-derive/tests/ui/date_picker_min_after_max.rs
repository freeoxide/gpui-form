use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Picnic {
    #[gpui_form(component(date_picker(min = "2030-01-01", max = "2020-01-01")))]
    day: Option<String>,
}

fn main() {}