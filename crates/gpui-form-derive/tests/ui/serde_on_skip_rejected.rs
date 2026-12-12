use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct WithSkip {
    #[gpui_form(component(input))]
    name: String,

    #[gpui_form(component(input), skip, serde(rename = "internal"))]
    internal_id: u32,
}

fn main() {}