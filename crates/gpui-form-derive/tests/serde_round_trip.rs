#![cfg(feature = "serde")]

use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct ContactForm {
    #[gpui_form(component(input))]
    name: String,

    #[gpui_form(component(input))]
    nickname: Option<String>,
}

#[derive(GpuiForm)]
struct NoteForm {
    #[gpui_form(component(input))]
    body: String,

    #[gpui_form(skip)]
    #[allow(dead_code)]
    internal_id: u32,
}

#[test]
fn holder_round_trips_plain_and_option_fields() {
    let original = ContactForm {
        name: "Ada".to_string(),
        nickname: Some("Countess".to_string()),
    };

    let holder = ContactFormFormValueHolder::from(original);

    let json = serde_json::to_string(&holder).expect("serialize holder");
    let restored: ContactFormFormValueHolder =
        serde_json::from_str(&json).expect("deserialize holder");

    assert_eq!(restored, holder, "round-tripped holder must equal original");

    let back: ContactForm = restored.into();
    assert_eq!(back.name, "Ada");
    assert_eq!(back.nickname.as_deref(), Some("Countess"));
}

#[test]
fn holder_with_none_option_round_trips() {
    let original = ContactForm {
        name: "Babbage".to_string(),
        nickname: None,
    };
    let holder = ContactFormFormValueHolder::from(original);

    let json = serde_json::to_string(&holder).expect("serialize holder");
    let restored: ContactFormFormValueHolder =
        serde_json::from_str(&json).expect("deserialize holder");

    assert_eq!(restored, holder);
    assert!(restored.nickname.is_none());
}

#[test]
fn skipped_field_holder_round_trips() {
    let original = NoteForm {
        body: "hello".to_string(),
        internal_id: 99,
    };
    let holder = NoteFormFormValueHolder::from(original);

    let json = serde_json::to_string(&holder).expect("serialize holder");
    assert!(
        !json.contains("internal_id"),
        "skipped field must not appear in serialized holder: {json}"
    );

    let restored: NoteFormFormValueHolder =
        serde_json::from_str(&json).expect("deserialize holder");
    assert_eq!(restored, holder);
    assert_eq!(restored.body.as_deref(), Some("hello"));
}

#[test]
fn holder_is_partial_eq_comparable() {
    let a = ContactFormFormValueHolder::from(ContactForm {
        name: "x".to_string(),
        nickname: None,
    });
    let b = ContactFormFormValueHolder::from(ContactForm {
        name: "x".to_string(),
        nickname: None,
    });
    assert_eq!(a, b);
}

fn default_label() -> Option<String> {
    Some("anon".to_string())
}

#[derive(GpuiForm)]
#[gpui_form(serde(rename_all = "camelCase"))]
struct WireForm {
    #[gpui_form(component(input), serde(rename = "user_name"))]
    name: String,

    #[gpui_form(
        component(input),
        serde(rename(serialize = "nick", deserialize = "nickname"), alias = "handle")
    )]
    nickname: Option<String>,

    #[gpui_form(component(input), serde(default = "default_label"))]
    label: String,

    #[gpui_form(component(input), serde(skip_serializing_if = "Option::is_none"))]
    note: Option<String>,
}

#[derive(GpuiForm)]
#[gpui_form(serde(deny_unknown_fields, rename_all = "camelCase"))]
struct StrictForm {
    #[gpui_form(component(input))]
    display_name: String,
}

#[derive(GpuiForm)]
struct SkipSerForm {
    #[gpui_form(component(input), serde(skip_serializing))]
    secret: String,

    #[gpui_form(component(input))]
    shown: String,
}

fn wire_holder() -> WireFormFormValueHolder {
    WireFormFormValueHolder::from(WireForm {
        name: "Ada".to_string(),
        nickname: Some("Countess".to_string()),
        label: "main".to_string(),
        note: None,
    })
}

#[test]
fn holder_rename_rename_all_and_skip_serializing_if_wire_keys() {
    let json = serde_json::to_string(&wire_holder()).expect("serialize holder");
    assert!(
        json.contains("\"user_name\":\"Ada\""),
        "rename wins: {json}"
    );
    assert!(
        json.contains("\"nick\":\"Countess\""),
        "serialize rename: {json}"
    );
    assert!(
        json.contains("\"label\":\"main\""),
        "rename_all leaves label: {json}"
    );
    assert!(
        !json.contains("note"),
        "skip_serializing_if drops None note: {json}"
    );
    assert!(
        !json.contains("userName"),
        "explicit rename beats rename_all: {json}"
    );
}

#[test]
fn holder_deserialize_accepts_rename_alias_and_default() {
    let restored: WireFormFormValueHolder =
        serde_json::from_str(r#"{"user_name":"Ada","handle":"Countess"}"#)
            .expect("alias + default deserialize");
    assert_eq!(restored.name.as_deref(), Some("Ada"));
    assert_eq!(restored.nickname.as_deref(), Some("Countess"));
    assert_eq!(
        restored.label.as_deref(),
        Some("anon"),
        "missing label uses default fn"
    );

    let by_deserialize_name: WireFormFormValueHolder =
        serde_json::from_str(r#"{"user_name":"Ada","nickname":"Countess","label":"main"}"#)
            .expect("deserialize rename accepted");
    assert_eq!(by_deserialize_name.nickname.as_deref(), Some("Countess"));
}

#[test]
fn holder_serialize_and_deserialize_names_are_independent() {
    let json = serde_json::to_string(&wire_holder()).expect("serialize holder");
    assert!(
        json.contains("\"nick\":\"Countess\""),
        "serialize side uses the serialize rename: {json}"
    );

    let restored: WireFormFormValueHolder =
        serde_json::from_str(r#"{"user_name":"Ada","nickname":"Countess","label":"main"}"#)
            .expect("deserialize side uses the deserialize rename");
    assert_eq!(restored.name.as_deref(), Some("Ada"));
    assert_eq!(restored.nickname.as_deref(), Some("Countess"));
    assert_eq!(restored.label.as_deref(), Some("main"));
    assert!(restored.note.is_none());
}

#[test]
fn patch_mirrors_only_wire_key_segments() {
    let from = WireFormFormValueHolder::default();
    let to = wire_holder();
    let patch = WireFormFormPatch::between(&from, &to);
    let json = serde_json::to_string(&patch).expect("serialize patch");
    assert!(
        json.contains("\"user_name\":\"Ada\""),
        "patch rename mirrors: {json}"
    );
    assert!(
        json.contains("\"nick\":\"Countess\""),
        "patch serialize rename mirrors: {json}"
    );
    assert!(
        json.contains("\"label\":\"main\""),
        "patch rename_all mirrors camelCase: {json}"
    );
    assert!(
        !json.contains("note"),
        "unchanged patch slots stay absent: {json}"
    );

    let restored: WireFormFormPatch =
        serde_json::from_str(r#"{"user_name":"Grace","handle":"Amazing"}"#)
            .expect("patch alias deserialize");
    assert_eq!(restored.name, Some(Some("Grace".to_string())));
    assert_eq!(restored.nickname, Some(Some("Amazing".to_string())));
}

#[test]
fn struct_deny_unknown_fields_rejects_unknown_keys_on_holder() {
    let ok: StrictFormFormValueHolder =
        serde_json::from_str(r#"{"displayName":"Ada"}"#).expect("known keys pass");
    assert_eq!(ok.display_name.as_deref(), Some("Ada"));

    let err =
        serde_json::from_str::<StrictFormFormValueHolder>(r#"{"displayName":"Ada","bogus":1}"#);
    assert!(err.is_err(), "unknown keys are rejected");

    let json = serde_json::to_string(&ok).expect("serialize strict holder");
    assert!(
        json.contains("\"displayName\""),
        "rename_all camelCase: {json}"
    );
}

#[derive(GpuiForm)]
#[gpui_form(serde(rename_all(serialize = "camelCase", deserialize = "snake_case")))]
struct SplitRenameForm {
    #[gpui_form(component(input))]
    display_name: String,
    #[gpui_form(component(input))]
    email_address: String,
}

#[test]
fn struct_split_rename_all_serialize_and_deserialize() {
    let holder = SplitRenameFormFormValueHolder::from(SplitRenameForm {
        display_name: "Ada".to_string(),
        email_address: "a@b.c".to_string(),
    });
    let json = serde_json::to_string(&holder).expect("serialize holder");
    assert!(
        json.contains("\"displayName\""),
        "serialize camelCase: {json}"
    );
    assert!(json.contains("\"emailAddress\""), "{json}");
    let restored: SplitRenameFormFormValueHolder =
        serde_json::from_str(r#"{"display_name":"Grace","email_address":"g@b.c"}"#)
            .expect("deserialize snake_case");
    assert_eq!(restored.display_name.as_deref(), Some("Grace"));
    assert_eq!(restored.email_address.as_deref(), Some("g@b.c"));
    // Patch mirrors the split rename_all
    let empty = SplitRenameFormFormValueHolder::default();
    let patch = SplitRenameFormFormPatch::between(&empty, &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize patch");
    assert!(
        patch_json.contains("\"displayName\""),
        "patch serialize rename mirrors: {patch_json}"
    );
    let restored_patch: SplitRenameFormFormPatch =
        serde_json::from_str(r#"{"display_name":"Lin"}"#).expect("patch deserialize snake");
    assert_eq!(restored_patch.display_name, Some(Some("Lin".to_string())));
}

#[test]
fn field_skip_serializing_omits_the_key_but_deserialize_still_reads_it() {
    let holder = SkipSerFormFormValueHolder::from(SkipSerForm {
        secret: "s3cret".to_string(),
        shown: "visible".to_string(),
    });
    let json = serde_json::to_string(&holder).expect("serialize holder");
    assert!(
        !json.contains("secret"),
        "skip_serializing omits the key: {json}"
    );
    assert!(json.contains("\"shown\":\"visible\""), "{json}");

    let restored: SkipSerFormFormValueHolder =
        serde_json::from_str(r#"{"secret":"s3cret","shown":"visible"}"#)
            .expect("deserialize reads the skipped-serialize key");
    assert_eq!(restored.secret.as_deref(), Some("s3cret"));
}
