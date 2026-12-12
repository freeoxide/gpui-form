use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct Bad {
    #[gpui_form(component(input))]
    #[koruma(TotallyBogus 12345 @@@)]
    name: String,
}

fn main() {}
