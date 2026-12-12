use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Signup {
    #[gpui_form(component(phone_input(region = "UK")))]
    phone: String,
}

fn main() {}
