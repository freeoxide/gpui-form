use gpui_form::core::FormFieldErrors as _;
use gpui_form_derive::GpuiForm;
use koruma_collection::collection::NonEmptyValidation;

#[derive(Clone, Debug, Default, GpuiForm, Eq, PartialEq, koruma::Koruma)]
pub struct Contact {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub email: String,
}

#[derive(GpuiForm)]
struct PostEditor {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    contacts: Vec<Contact>,
}

fn main() {
    let mut holder = PostEditorFormValueHolder::default();
    holder.add_contacts(ContactFormValueHolder::default());
    holder.insert_contacts(0, ContactFormValueHolder::default());
    holder.move_contacts(0, 1);
    holder.swap_contacts(0, 1);
    let _: &[ContactFormValueHolder] = holder.contacts_items();
    let errors = holder.validate_fields();
    let _ = errors.contacts_item_errors(0);
    let _: Vec<String> = errors.failing_paths().iter().map(ToString::to_string).collect();
}