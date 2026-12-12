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

#[test]
fn patch_round_trips_cleared_vs_unchanged_vs_changed() {
    // Cleared: Some(None) survives JSON as an explicit null.
    let cleared: ContactFormFormPatch =
        serde_json::from_str(r#"{"name":null,"nickname":null}"#).expect("cleared patch");
    assert_eq!(cleared.name, Some(None));
    assert_eq!(cleared.nickname, Some(None));
    let json = serde_json::to_string(&cleared).expect("serialize cleared patch");
    assert!(json.contains("\"name\":null"), "{json}");
    let restored: ContactFormFormPatch =
        serde_json::from_str(&json).expect("cleared patch round-trips");
    assert_eq!(restored, cleared);

    // Unchanged: absent keys stay None (outer).
    let unchanged: ContactFormFormPatch = serde_json::from_str("{}").expect("empty patch");
    assert_eq!(unchanged.name, None);
    assert_eq!(unchanged.nickname, None);

    // Changed: a present value is Some(Some(value)).
    let changed: ContactFormFormPatch =
        serde_json::from_str(r#"{"name":"Grace","nickname":"Amazing"}"#).expect("changed patch");
    assert_eq!(changed.name, Some(Some("Grace".to_string())));
    assert_eq!(changed.nickname, Some(Some("Amazing".to_string())));
}

#[test]
fn patch_skip_serializing_omits_secret_from_patch_json() {
    let from = SkipSerFormFormValueHolder::default();
    let to = SkipSerFormFormValueHolder::from(SkipSerForm {
        secret: "s3cret".to_string(),
        shown: "visible".to_string(),
    });
    let patch = SkipSerFormFormPatch::between(&from, &to);
    let json = serde_json::to_string(&patch).expect("serialize patch");
    assert!(
        !json.contains("secret"),
        "skip_serializing must omit the secret from patch JSON: {json}"
    );
    assert!(json.contains("\"shown\":\"visible\""), "{json}");

    // Deserialization still reads the secret slot on the patch.
    let restored: SkipSerFormFormPatch =
        serde_json::from_str(r#"{"secret":"s3cret","shown":"visible"}"#)
            .expect("patch deserialize reads secret");
    assert_eq!(restored.secret, Some(Some("s3cret".to_string())));
    assert_eq!(restored.shown, Some(Some("visible".to_string())));
}

#[derive(Clone, Debug, Default, PartialEq)]
struct NotSerdePayload {
    text: String,
}

impl std::str::FromStr for NotSerdePayload {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            text: value.to_string(),
        })
    }
}

#[derive(GpuiForm)]
struct SkipNonSerdeForm {
    #[gpui_form(component(input), serde(skip))]
    payload: NotSerdePayload,

    #[gpui_form(component(input))]
    name: String,
}

#[test]
fn serde_skip_on_non_serde_type_compiles_and_round_trips_both_shapes() {
    let holder = SkipNonSerdeFormFormValueHolder {
        payload: None,
        name: Some("Ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize holder");
    assert!(!json.contains("payload"), "{json}");
    let restored: SkipNonSerdeFormFormValueHolder =
        serde_json::from_str(&json).expect("deserialize holder");
    assert_eq!(restored, holder);

    let patch =
        SkipNonSerdeFormFormPatch::between(&SkipNonSerdeFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize patch");
    assert!(!patch_json.contains("payload"), "{patch_json}");
    assert!(patch_json.contains("\"name\":\"Ada\""), "{patch_json}");
    let restored_patch: SkipNonSerdeFormFormPatch =
        serde_json::from_str(&patch_json).expect("deserialize patch");
    assert_eq!(restored_patch, patch);
    assert!(restored_patch.payload.is_none());
}

#[derive(Clone, Debug, Default, PartialEq)]
struct WirePayload {
    text: String,
}

impl std::str::FromStr for WirePayload {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            text: value.to_string(),
        })
    }
}

mod wire_payload_ser {
    use serde::Deserialize as _;

    use super::WirePayload;

    pub fn serialize<S>(value: &Option<WirePayload>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match value {
            Some(payload) => serializer.serialize_str(&payload.text),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<WirePayload>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer)
            .map(|text| text.map(|text| WirePayload { text }))
    }
}

#[derive(GpuiForm)]
struct WithNonSerdeForm {
    #[gpui_form(component(input), serde(with = "wire_payload_ser"))]
    payload: WirePayload,

    #[gpui_form(component(input))]
    name: String,
}

fn serialize_wire_payload<S>(value: &Option<WirePayload>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    wire_payload_ser::serialize(value, serializer)
}

fn deserialize_wire_payload<'de, D>(deserializer: D) -> Result<Option<WirePayload>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    wire_payload_ser::deserialize(deserializer)
}

#[derive(GpuiForm)]
struct SerDeWithNonSerdeForm {
    #[gpui_form(
        component(input),
        serde(
            serialize_with = "serialize_wire_payload",
            deserialize_with = "deserialize_wire_payload"
        )
    )]
    payload: WirePayload,

    #[gpui_form(component(input))]
    name: String,
}

#[test]
fn serde_with_on_non_serde_type_uses_same_wire_format_on_both_shapes() {
    let holder = WithNonSerdeFormFormValueHolder {
        payload: Some(WirePayload {
            text: "hello".to_string(),
        }),
        name: Some("Ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize holder");
    assert!(json.contains("\"payload\":\"hello\""), "{json}");
    let restored: WithNonSerdeFormFormValueHolder =
        serde_json::from_str(&json).expect("deserialize holder");
    assert_eq!(restored, holder);

    let cleared: WithNonSerdeFormFormValueHolder =
        serde_json::from_str(r#"{"payload":null,"name":"Ada"}"#)
            .expect("deserialize cleared holder");
    assert!(cleared.payload.is_none());

    let patch =
        WithNonSerdeFormFormPatch::between(&WithNonSerdeFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize patch");
    assert!(patch_json.contains("\"payload\":\"hello\""), "{patch_json}");
    let restored_patch: WithNonSerdeFormFormPatch =
        serde_json::from_str(&patch_json).expect("deserialize patch");
    assert_eq!(restored_patch, patch);

    let cleared_patch: WithNonSerdeFormFormPatch =
        serde_json::from_str(r#"{"payload":null}"#).expect("deserialize cleared patch");
    assert_eq!(cleared_patch.payload, Some(None));

    // serialize_with / deserialize_with follow the same adapter path.
    let holder2 = SerDeWithNonSerdeFormFormValueHolder {
        payload: Some(WirePayload {
            text: "world".to_string(),
        }),
        name: Some("Grace".to_string()),
    };
    let json2 = serde_json::to_string(&holder2).expect("serialize holder2");
    assert!(json2.contains("\"payload\":\"world\""), "{json2}");
    let restored2: SerDeWithNonSerdeFormFormValueHolder =
        serde_json::from_str(&json2).expect("deserialize holder2");
    assert_eq!(restored2, holder2);

    let patch2 = SerDeWithNonSerdeFormFormPatch::between(
        &SerDeWithNonSerdeFormFormValueHolder::default(),
        &holder2,
    );
    let patch2_json = serde_json::to_string(&patch2).expect("serialize patch2");
    assert!(
        patch2_json.contains("\"payload\":\"world\""),
        "{patch2_json}"
    );
    let restored_patch2: SerDeWithNonSerdeFormFormPatch =
        serde_json::from_str(&patch2_json).expect("deserialize patch2");
    assert_eq!(restored_patch2, patch2);
}

#[derive(GpuiForm)]
struct SkipDeForm {
    #[gpui_form(component(input), serde(skip_deserializing))]
    secret: String,

    #[gpui_form(component(input))]
    shown: String,
}

#[test]
fn serde_skip_deserializing_compiles_on_holder_and_patch() {
    let holder: SkipDeFormFormValueHolder =
        serde_json::from_str(r#"{"secret":"ignored","shown":"visible"}"#)
            .expect("deserialize holder");
    assert!(holder.secret.is_none());
    assert_eq!(holder.shown.as_deref(), Some("visible"));

    let patch: SkipDeFormFormPatch =
        serde_json::from_str(r#"{"secret":"ignored","shown":"visible"}"#)
            .expect("deserialize patch");
    assert!(patch.secret.is_none());
    assert_eq!(patch.shown, Some(Some("visible".to_string())));
}

#[derive(GpuiForm)]
struct HTTPForm {
    #[gpui_form(component(input))]
    name: String,
}

#[derive(GpuiForm)]
struct HttpForm {
    #[gpui_form(component(input))]
    title: String,
}

#[test]
fn patch_helpers_do_not_collide_for_same_snake_case_struct_names() {
    // HTTPForm and HttpForm snake-case identically; their generated patch
    // helpers must use the exact type names so both compile in one module.
    let http_upper: HTTPFormFormPatch =
        serde_json::from_str(r#"{"name":null}"#).expect("HTTPForm cleared patch");
    assert_eq!(http_upper.name, Some(None));

    let http_title: HttpFormFormPatch =
        serde_json::from_str(r#"{"title":"hello"}"#).expect("HttpForm present patch");
    assert_eq!(http_title.title, Some(Some("hello".to_string())));
}
