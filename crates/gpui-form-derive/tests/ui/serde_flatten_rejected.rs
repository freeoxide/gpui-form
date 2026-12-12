use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Flat {
    #[gpui_form(component(input), serde(flatten))]
    name: String,
}

fn main() {}