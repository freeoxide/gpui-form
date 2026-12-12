use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Contact {
    #[gpui_form(component(input))]
    name: String,
}

#[derive(GpuiForm)]
struct Team {
    #[gpui_form(component(list(item = nested)))]
    contacts: Vec<Option<Contact>>,
}

fn main() {}
