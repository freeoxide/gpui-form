use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct Inner {
    #[gpui_form(component(input))]
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>)]
    name: String,
}

#[derive(GpuiForm)]
struct Outer {
    #[gpui_form(component(nested))]
    #[koruma(nested, koruma_collection::collection::NonEmptyValidation::<_>)]
    inner: Inner,
}

#[derive(GpuiForm)]
struct Repeated {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested, nested, koruma_collection::collection::NonEmptyValidation::<_>)]
    inner: Vec<Inner>,
}

fn main() {}
