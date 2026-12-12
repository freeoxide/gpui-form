use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Labelled {
    #[gpui_form(component(list(item = custom)))]
    tags: Vec<String>,
}

fn main() {}