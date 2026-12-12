use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct GenericForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), default = T::default())]
    value: T,
}

#[derive(GpuiForm)]
struct GenericWhereForm<T>
where
    T: Clone + Default + PartialEq + std::fmt::Debug,
{
    #[gpui_form(component(input), default = T::default())]
    value: T,
}

#[derive(GpuiForm)]
struct GenericCheckboxForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(checkbox))]
    enabled: bool,

    #[gpui_form(component(input), default = T::default())]
    value: T,
}

#[test]
fn generic_form_holder_default_from_and_into() {
    let holder = GenericFormFormValueHolder::<String>::default();
    assert_eq!(holder.value.as_deref(), Some(""));

    let holder = GenericFormFormValueHolder::from(GenericForm {
        value: "ada".to_string(),
    });
    assert_eq!(holder.value.as_deref(), Some("ada"));
    let back: GenericForm<String> = holder.into();
    assert_eq!(back.value, "ada");

    // A source value equal to the default encodes as None and restores.
    let holder = GenericFormFormValueHolder::from(GenericForm {
        value: String::new(),
    });
    assert!(holder.value.is_none());
    let back: GenericForm<String> = holder.into();
    assert_eq!(back.value, "");
}

#[test]
fn generic_where_clause_form_holder_default_from_and_into() {
    let holder = GenericWhereFormFormValueHolder::<u32>::default();
    assert_eq!(holder.value, Some(0));

    let holder = GenericWhereFormFormValueHolder::from(GenericWhereForm { value: 7 });
    assert_eq!(holder.value, Some(7));
    let back: GenericWhereForm<u32> = holder.into();
    assert_eq!(back.value, 7);
}

#[test]
fn generic_form_state_patch_and_path_work() {
    let mut state = GenericFormFormState::<String>::new(GenericFormFormValueHolder::default());
    state.touch(&GenericFormFormPath::value());
    assert!(state.is_touched(&GenericFormFormPath::value()));
    assert_eq!(GenericFormFormPath::value().to_string(), "value");

    state.current_mut().value = Some("grace".to_string());
    let patch = state.patch();
    assert_eq!(patch.value, Some(Some("grace".to_string())));
    assert_eq!(state.changed_fields(), vec![GenericFormFormPath::value()]);

    // The component-fields holder type exists without generic parameters
    // (the input entity does not reference T).
    let _ = std::mem::size_of::<GenericFormFormFields>();
}

#[test]
fn generic_checkbox_form_compiles_with_form_fields() {
    let holder = GenericCheckboxFormFormValueHolder::<String>::default();
    assert!(!holder.enabled);
    assert_eq!(holder.value.as_deref(), Some(""));

    let holder = GenericCheckboxFormFormValueHolder::from(GenericCheckboxForm {
        enabled: true,
        value: "x".to_string(),
    });
    assert!(holder.enabled);
    assert_eq!(holder.value.as_deref(), Some("x"));
    let back: GenericCheckboxForm<String> = holder.into();
    assert!(back.enabled);
    assert_eq!(back.value, "x");

    let _ = std::mem::size_of::<GenericCheckboxFormFormFields>();
    let mut state =
        GenericCheckboxFormFormState::<String>::new(GenericCheckboxFormFormValueHolder::default());
    state.touch(&GenericCheckboxFormFormPath::enabled());
    assert!(state.is_touched(&GenericCheckboxFormFormPath::enabled()));
}

#[cfg(feature = "serde")]
#[test]
fn generic_holder_and_patch_serde_round_trip() {
    let holder = GenericFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize generic holder");
    let restored: GenericFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize generic holder");
    assert_eq!(restored, holder);

    let patch = GenericFormFormPatch::between(&GenericFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize generic patch");
    assert!(patch_json.contains("\"value\":\"ada\""), "{patch_json}");
    let restored_patch: GenericFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize generic patch");
    assert_eq!(restored_patch, patch);
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct G<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), default = T::default())]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn generic_form_patch_tri_state_null_round_trip() {
    let absent: GFormPatch<String> =
        serde_json::from_str("{}").expect("absent patch field deserializes");
    assert_eq!(absent.value, None);

    let cleared: GFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("explicit null patch deserializes");
    assert_eq!(cleared.value, Some(None));

    let present: GFormPatch<String> =
        serde_json::from_str(r#"{"value":"x"}"#).expect("present patch deserializes");
    assert_eq!(present.value, Some(Some("x".to_string())));

    assert_eq!(
        serde_json::to_string(&absent).expect("serialize absent patch"),
        "{}"
    );
    assert_eq!(
        serde_json::to_string(&cleared).expect("serialize cleared patch"),
        r#"{"value":null}"#
    );
    assert_eq!(
        serde_json::to_string(&present).expect("serialize present patch"),
        r#"{"value":"x"}"#
    );
}

#[cfg(feature = "serde")]
mod wire {
    pub fn serialize<T, S>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: serde::Serialize,
        S: serde::Serializer,
    {
        match value {
            Some(value) => value.serialize(serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
    where
        D: serde::Deserializer<'de>,
        T: serde::Deserialize<'de>,
    {
        <Option<T> as serde::Deserialize>::deserialize(deserializer)
    }
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct GenericWireForm<
    T: Clone + Default + PartialEq + std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned,
> {
    #[gpui_form(component(input), default = T::default(), serde(with = "wire"))]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn generic_form_with_custom_serde_adapter_round_trips_holder_and_patch() {
    let holder = GenericWireFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize generic wire holder");
    assert!(json.contains("\"value\":\"ada\""), "{json}");
    let restored: GenericWireFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize generic wire holder");
    assert_eq!(restored, holder);

    let cleared_holder: GenericWireFormFormValueHolder<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("deserialize cleared holder");
    assert_eq!(cleared_holder.value, None);

    let patch =
        GenericWireFormFormPatch::between(&GenericWireFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize generic wire patch");
    assert!(patch_json.contains("\"value\":\"ada\""), "{patch_json}");
    let restored_patch: GenericWireFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize generic wire patch");
    assert_eq!(restored_patch, patch);

    let cleared_patch: GenericWireFormFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("deserialize cleared patch");
    assert_eq!(cleared_patch.value, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct MixedForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input))]
    name: String,

    payload: T,
}

#[cfg(feature = "serde")]
#[test]
fn mixed_form_wrapped_concrete_and_plain_generic_round_trip() {
    let holder = MixedFormFormValueHolder {
        name: Some("ada".to_string()),
        payload: 7_u32,
    };
    let json = serde_json::to_string(&holder).expect("serialize mixed holder");
    let restored: MixedFormFormValueHolder<u32> =
        serde_json::from_str(&json).expect("deserialize mixed holder");
    assert_eq!(restored, holder);

    let baseline = MixedFormFormValueHolder {
        name: None,
        payload: 0,
    };
    let patch = MixedFormFormPatch::between(&baseline, &holder);
    assert_eq!(patch.name, Some(Some("ada".to_string())));
    assert_eq!(patch.payload, Some(7));
    let patch_json = serde_json::to_string(&patch).expect("serialize mixed patch");
    let restored_patch: MixedFormFormPatch<u32> =
        serde_json::from_str(&patch_json).expect("deserialize mixed patch");
    assert_eq!(restored_patch, patch);

    let absent: MixedFormFormPatch<u32> =
        serde_json::from_str("{}").expect("absent mixed patch fields deserialize");
    assert_eq!(absent.name, None);
    assert_eq!(absent.payload, None);
    let cleared: MixedFormFormPatch<u32> = serde_json::from_str(r#"{"name":null,"payload":9}"#)
        .expect("cleared mixed patch deserializes");
    assert_eq!(cleared.name, Some(None));
    assert_eq!(cleared.payload, Some(9));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
#[gpui_form(serde(bound = "T: serde::Serialize + serde::de::DeserializeOwned"))]
struct BoundPlainForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), default = T::default())]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn bound_plain_form_struct_bound_round_trips_holder_and_patch() {
    let holder = BoundPlainFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize bound plain holder");
    let restored: BoundPlainFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize bound plain holder");
    assert_eq!(restored, holder);

    let patch =
        BoundPlainFormFormPatch::between(&BoundPlainFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize bound plain patch");
    let restored_patch: BoundPlainFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize bound plain patch");
    assert_eq!(restored_patch, patch);

    let cleared: BoundPlainFormFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("deserialize cleared bound plain patch");
    assert_eq!(cleared.value, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
#[gpui_form(serde(bound = "T: serde::Serialize + serde::de::DeserializeOwned"))]
struct BoundGenericForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), default = T::default(), serde(with = "wire"))]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn bound_generic_form_struct_bound_propagates_to_adapters() {
    let holder = BoundGenericFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize bound generic holder");
    let restored: BoundGenericFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize bound generic holder");
    assert_eq!(restored, holder);

    let patch =
        BoundGenericFormFormPatch::between(&BoundGenericFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize bound generic patch");
    let restored_patch: BoundGenericFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize bound generic patch");
    assert_eq!(restored_patch, patch);

    let cleared: BoundGenericFormFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("deserialize cleared bound generic patch");
    assert_eq!(cleared.value, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct TwoParamsForm<T, U>
where
    T: Clone
        + Default
        + PartialEq
        + std::fmt::Debug
        + serde::Serialize
        + serde::de::DeserializeOwned,
    U: Clone + Default + PartialEq + std::fmt::Debug,
{
    #[gpui_form(component(input), default = T::default(), serde(with = "wire"))]
    value: T,

    #[gpui_form(component(input), default = U::default())]
    other: U,
}

#[cfg(feature = "serde")]
#[test]
fn two_params_form_adapter_keeps_only_field_params() {
    let holder = TwoParamsFormFormValueHolder {
        value: Some("ada".to_string()),
        other: Some(7_u32),
    };
    let json = serde_json::to_string(&holder).expect("serialize two params holder");
    let restored: TwoParamsFormFormValueHolder<String, u32> =
        serde_json::from_str(&json).expect("deserialize two params holder");
    assert_eq!(restored, holder);

    let patch = TwoParamsFormFormPatch::between(&TwoParamsFormFormValueHolder::default(), &holder);
    assert_eq!(patch.value, Some(Some("ada".to_string())));
    assert_eq!(patch.other, Some(Some(7)));
    let patch_json = serde_json::to_string(&patch).expect("serialize two params patch");
    let restored_patch: TwoParamsFormFormPatch<String, u32> =
        serde_json::from_str(&patch_json).expect("deserialize two params patch");
    assert_eq!(restored_patch, patch);

    let cleared: TwoParamsFormFormPatch<String, u32> =
        serde_json::from_str(r#"{"value":null,"other":null}"#)
            .expect("deserialize cleared two params patch");
    assert_eq!(cleared.value, Some(None));
    assert_eq!(cleared.other, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct ConcreteAdapterForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), serde(with = "wire"))]
    name: String,

    #[gpui_form(component(input), default = T::default())]
    payload: T,
}

#[cfg(feature = "serde")]
#[test]
fn concrete_adapter_form_adapter_on_concrete_field_round_trips() {
    let holder = ConcreteAdapterFormFormValueHolder {
        name: Some("ada".to_string()),
        payload: Some(7_u32),
    };
    let json = serde_json::to_string(&holder).expect("serialize concrete adapter holder");
    let restored: ConcreteAdapterFormFormValueHolder<u32> =
        serde_json::from_str(&json).expect("deserialize concrete adapter holder");
    assert_eq!(restored, holder);

    let baseline = ConcreteAdapterFormFormValueHolder {
        name: None,
        payload: None,
    };
    let patch = ConcreteAdapterFormFormPatch::between(&baseline, &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize concrete adapter patch");
    let restored_patch: ConcreteAdapterFormFormPatch<u32> =
        serde_json::from_str(&patch_json).expect("deserialize concrete adapter patch");
    assert_eq!(restored_patch, patch);

    let cleared: ConcreteAdapterFormFormPatch<u32> =
        serde_json::from_str(r#"{"name":null,"payload":null}"#)
            .expect("deserialize cleared concrete adapter patch");
    assert_eq!(cleared.name, Some(None));
    assert_eq!(cleared.payload, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct ConstAdapterForm<
    const N: usize,
    T: Clone + Default + PartialEq + std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned,
> {
    #[gpui_form(component(input), default = T::default(), serde(with = "wire"))]
    value: T,

    marker: ::core::marker::PhantomData<[u8; N]>,
}

#[cfg(feature = "serde")]
#[test]
fn const_adapter_form_adapter_drops_const_param() {
    let holder = ConstAdapterFormFormValueHolder::<3, String> {
        value: Some("ada".to_string()),
        marker: ::core::marker::PhantomData,
    };
    let json = serde_json::to_string(&holder).expect("serialize const adapter holder");
    let restored: ConstAdapterFormFormValueHolder<3, String> =
        serde_json::from_str(&json).expect("deserialize const adapter holder");
    assert_eq!(restored, holder);

    let baseline = ConstAdapterFormFormValueHolder::<3, String> {
        value: Some(String::new()),
        marker: ::core::marker::PhantomData,
    };
    let patch = ConstAdapterFormFormPatch::between(&baseline, &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize const adapter patch");
    let restored_patch: ConstAdapterFormFormPatch<3, String> =
        serde_json::from_str(&patch_json).expect("deserialize const adapter patch");
    assert_eq!(restored_patch, patch);

    let cleared: ConstAdapterFormFormPatch<3, String> =
        serde_json::from_str(r#"{"value":null}"#).expect("deserialize cleared const adapter patch");
    assert_eq!(cleared.value, Some(None));
    assert_eq!(cleared.marker, None);
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct CollisionForm<
    S: Clone + Default + PartialEq + std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned,
    D: Clone + Default + PartialEq + std::fmt::Debug,
> {
    #[gpui_form(component(input), default = S::default(), serde(with = "wire"))]
    value: S,

    #[gpui_form(component(input), default = D::default())]
    other: D,
}

#[cfg(feature = "serde")]
#[test]
fn collision_form_s_d_params_round_trip() {
    let holder = CollisionFormFormValueHolder {
        value: Some("ada".to_string()),
        other: Some(7_u32),
    };
    let json = serde_json::to_string(&holder).expect("serialize collision holder");
    let restored: CollisionFormFormValueHolder<String, u32> =
        serde_json::from_str(&json).expect("deserialize collision holder");
    assert_eq!(restored, holder);

    let patch = CollisionFormFormPatch::between(&CollisionFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize collision patch");
    let restored_patch: CollisionFormFormPatch<String, u32> =
        serde_json::from_str(&patch_json).expect("deserialize collision patch");
    assert_eq!(restored_patch, patch);

    let cleared: CollisionFormFormPatch<String, u32> =
        serde_json::from_str(r#"{"value":null,"other":null}"#)
            .expect("deserialize cleared collision patch");
    assert_eq!(cleared.value, Some(None));
    assert_eq!(cleared.other, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct LifetimeAdapterForm<
    'a,
    T: Clone + Default + PartialEq + std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned,
> {
    #[gpui_form(component(input), default = T::default(), serde(with = "wire"))]
    value: T,

    label: ::std::borrow::Cow<'a, str>,
}

#[cfg(feature = "serde")]
#[test]
fn lifetime_adapter_form_adapter_drops_lifetime_param() {
    let holder = LifetimeAdapterFormFormValueHolder {
        value: Some("ada".to_string()),
        label: ::std::borrow::Cow::Borrowed("lbl"),
    };
    let json = serde_json::to_string(&holder).expect("serialize lifetime adapter holder");
    let restored: LifetimeAdapterFormFormValueHolder<'static, String> =
        serde_json::from_str(&json).expect("deserialize lifetime adapter holder");
    assert_eq!(restored, holder);

    let baseline = LifetimeAdapterFormFormValueHolder {
        value: Some(String::new()),
        label: ::std::borrow::Cow::Borrowed(""),
    };
    let patch = LifetimeAdapterFormFormPatch::between(&baseline, &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize lifetime adapter patch");
    let restored_patch: LifetimeAdapterFormFormPatch<'static, String> =
        serde_json::from_str(&patch_json).expect("deserialize lifetime adapter patch");
    assert_eq!(restored_patch, patch);

    let cleared: LifetimeAdapterFormFormPatch<'static, String> =
        serde_json::from_str(r#"{"value":null,"label":null}"#)
            .expect("deserialize lifetime adapter patch with nulls");
    assert_eq!(cleared.value, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
#[gpui_form(serde(bound(
    serialize = "T: serde::Serialize",
    deserialize = "T: serde::de::DeserializeOwned"
)))]
struct BoundSplitForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), default = T::default(), serde(with = "wire"))]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn bound_split_form_split_bounds_propagate_to_adapters() {
    let holder = BoundSplitFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize bound split holder");
    let restored: BoundSplitFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize bound split holder");
    assert_eq!(restored, holder);

    let patch =
        BoundSplitFormFormPatch::between(&BoundSplitFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize bound split patch");
    let restored_patch: BoundSplitFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize bound split patch");
    assert_eq!(restored_patch, patch);
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct BoundFieldForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(
        component(input),
        default = T::default(),
        serde(with = "wire", bound = "T: serde::Serialize + serde::de::DeserializeOwned")
    )]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn bound_field_form_field_bound_propagates_to_adapter_and_patch() {
    let holder = BoundFieldFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize bound field holder");
    let restored: BoundFieldFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize bound field holder");
    assert_eq!(restored, holder);

    let patch =
        BoundFieldFormFormPatch::between(&BoundFieldFormFormValueHolder::default(), &holder);
    let patch_json = serde_json::to_string(&patch).expect("serialize bound field patch");
    let restored_patch: BoundFieldFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize bound field patch");
    assert_eq!(restored_patch, patch);

    let cleared: BoundFieldFormFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("deserialize cleared bound field patch");
    assert_eq!(cleared.value, Some(None));
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
#[gpui_form(serde(bound(serialize = "T: serde::Serialize")))]
struct SerializeBoundForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(component(input), default = T::default())]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn serialize_bound_form_struct_serialize_only_bound_round_trips_holder_and_patch() {
    let holder = SerializeBoundFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize serialize-bound holder");
    let restored: SerializeBoundFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize serialize-bound holder");
    assert_eq!(restored, holder);

    let patch = SerializeBoundFormFormPatch::between(
        &SerializeBoundFormFormValueHolder::default(),
        &holder,
    );
    let patch_json = serde_json::to_string(&patch).expect("serialize serialize-bound patch");
    let restored_patch: SerializeBoundFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize serialize-bound patch");
    assert_eq!(restored_patch, patch);

    let absent: SerializeBoundFormFormPatch<String> =
        serde_json::from_str("{}").expect("absent serialize-bound patch deserializes");
    assert_eq!(absent.value, None);
    let cleared: SerializeBoundFormFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#).expect("explicit null serialize-bound patch");
    assert_eq!(cleared.value, Some(None));
    let present: SerializeBoundFormFormPatch<String> =
        serde_json::from_str(r#"{"value":"x"}"#).expect("present serialize-bound patch");
    assert_eq!(present.value, Some(Some("x".to_string())));

    assert_eq!(
        serde_json::to_string(&absent).expect("serialize absent serialize-bound patch"),
        "{}"
    );
    assert_eq!(
        serde_json::to_string(&cleared).expect("serialize cleared serialize-bound patch"),
        r#"{"value":null}"#
    );
    assert_eq!(
        serde_json::to_string(&present).expect("serialize present serialize-bound patch"),
        r#"{"value":"x"}"#
    );
}

#[cfg(feature = "serde")]
#[derive(GpuiForm)]
struct FieldSerializeBoundForm<T: Clone + Default + PartialEq + std::fmt::Debug> {
    #[gpui_form(
        component(input),
        default = T::default(),
        serde(bound(serialize = "T: serde::Serialize"))
    )]
    value: T,
}

#[cfg(feature = "serde")]
#[test]
fn field_serialize_bound_form_field_serialize_only_bound_round_trips_holder_and_patch() {
    let holder = FieldSerializeBoundFormFormValueHolder {
        value: Some("ada".to_string()),
    };
    let json = serde_json::to_string(&holder).expect("serialize field serialize-bound holder");
    let restored: FieldSerializeBoundFormFormValueHolder<String> =
        serde_json::from_str(&json).expect("deserialize field serialize-bound holder");
    assert_eq!(restored, holder);

    let patch = FieldSerializeBoundFormFormPatch::between(
        &FieldSerializeBoundFormFormValueHolder::default(),
        &holder,
    );
    let patch_json = serde_json::to_string(&patch).expect("serialize field serialize-bound patch");
    let restored_patch: FieldSerializeBoundFormFormPatch<String> =
        serde_json::from_str(&patch_json).expect("deserialize field serialize-bound patch");
    assert_eq!(restored_patch, patch);

    let absent: FieldSerializeBoundFormFormPatch<String> =
        serde_json::from_str("{}").expect("absent field serialize-bound patch deserializes");
    assert_eq!(absent.value, None);
    let cleared: FieldSerializeBoundFormFormPatch<String> =
        serde_json::from_str(r#"{"value":null}"#)
            .expect("explicit null field serialize-bound patch");
    assert_eq!(cleared.value, Some(None));
    let present: FieldSerializeBoundFormFormPatch<String> =
        serde_json::from_str(r#"{"value":"x"}"#).expect("present field serialize-bound patch");
    assert_eq!(present.value, Some(Some("x".to_string())));

    assert_eq!(
        serde_json::to_string(&absent).expect("serialize absent field serialize-bound patch"),
        "{}"
    );
    assert_eq!(
        serde_json::to_string(&cleared).expect("serialize cleared field serialize-bound patch"),
        r#"{"value":null}"#
    );
    assert_eq!(
        serde_json::to_string(&present).expect("serialize present field serialize-bound patch"),
        r#"{"value":"x"}"#
    );
}
