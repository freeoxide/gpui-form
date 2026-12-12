use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Signup {
    #[gpui_form(component(phone_input(country = typo)))]
    phone: String,
}

fn main() {}