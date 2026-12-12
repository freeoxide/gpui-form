use gpui_form_derive::GpuiForm;

pub struct TagShape;

impl gpui_form::custom::CustomComponentShape for TagShape {
    type State = String;

    fn new(_window: &mut gpui::Window, _cx: &mut gpui::Context<'_, Self::State>) -> Self::State {
        String::new()
    }
}

#[derive(GpuiForm)]
struct Labelled {
    #[gpui_form(component(list(item = custom(shape = TagShape))))]
    tags: Vec<String>,
}

fn main() {
    let mut holder = LabelledFormValueHolder::default();
    holder.add_tags("rust".to_string());
    holder.insert_tags(0, "gpui".to_string());
    holder.move_tags(0, 1);
    assert_eq!(holder.tags_items(), &["rust", "gpui"]);
}