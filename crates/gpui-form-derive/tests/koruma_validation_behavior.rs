use gpui_form_derive::GpuiForm;

#[derive(GpuiForm, koruma::Koruma)]
struct SeatsForm {
    #[gpui_form(component(number_input))]
    #[koruma(koruma_collection::numeric::RangeValidation::<_>::builder().min(1).max(12))]
    seats: u32,
}

#[derive(GpuiForm, koruma::Koruma)]
struct QuantityForm {
    #[gpui_form(component(number_input))]
    #[koruma(koruma_collection::numeric::PositiveValidation::<_>::builder())]
    quantity: u32,
}

#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(koruma)]
struct NameForm {
    #[gpui_form(component(input))]
    name: String,
}

#[derive(GpuiForm, koruma::Koruma)]
struct CfgAttrForm {
    #[cfg_attr(all(), gpui_form(component(number_input)))]
    #[cfg_attr(all(), koruma(koruma_collection::numeric::PositiveValidation::<_>::builder()))]
    amount: u32,
}

#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(koruma)]
struct OptionalOnlyForm {
    note: Option<String>,
    kind: Option<u8>,
}

#[test]
fn range_validation_bounds_survive_codegen() {
    assert!(
        SeatsFormFormValueHolder::default().validate().is_err(),
        "absent default must fail the synthetic required validation"
    );

    let bounded = |seats| SeatsFormFormValueHolder { seats: Some(seats) };
    assert!(bounded(1).validate().is_ok(), "min bound is inclusive");
    assert!(bounded(12).validate().is_ok(), "max bound is inclusive");
    assert!(bounded(5).validate().is_ok());
    assert!(
        bounded(13).validate().is_err(),
        "value above max must fail range validation"
    );
    assert!(
        bounded(0).validate().is_err(),
        "value below min must fail range validation"
    );
}

#[test]
fn zero_setter_builder_chain_is_honored() {
    let at_zero = QuantityFormFormValueHolder { quantity: Some(0) };
    assert!(
        at_zero.validate().is_err(),
        "zero must fail positive validation"
    );

    let at_five = QuantityFormFormValueHolder { quantity: Some(5) };
    assert!(at_five.validate().is_ok());
}

#[test]
fn non_optional_fields_get_synthetic_required_validation() {
    let absent = NameFormFormValueHolder::default();
    assert!(
        absent.validate().is_err(),
        "None must fail the synthetic required validation"
    );

    let present = NameFormFormValueHolder {
        name: Some("ada".to_string()),
    };
    assert!(present.validate().is_ok());
}

#[test]
fn cfg_attr_wrapped_attributes_reach_the_holder() {
    let at_zero = CfgAttrFormFormValueHolder { amount: Some(0) };
    assert!(
        at_zero.validate().is_err(),
        "validator inside cfg_attr must be re-emitted onto the holder"
    );

    let at_three = CfgAttrFormFormValueHolder { amount: Some(3) };
    assert!(at_three.validate().is_ok());
}

#[test]
fn koruma_without_validators_still_validates() {
    let holder = OptionalOnlyFormFormValueHolder::default();
    assert!(
        holder.validate().is_ok(),
        "koruma-enabled forms must expose validate() even with no validators"
    );
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct PlainDefault {
    #[gpui_form(component(input), default = "guest".to_string())]
    name: String,
}

#[test]
fn wrapped_default_at_default_value_passes_required_validation() {
    // `From<Source>` encodes `value == default` as `None`; with a declared
    // default, `None` means "equals default", not missing.
    let holder = PlainDefaultFormValueHolder::from(PlainDefault {
        name: "guest".to_string(),
    });
    assert!(holder.name.is_none(), "default-equal value encodes as None");
    assert!(holder.validate().is_ok());
    assert!(holder.validate_fields().is_empty());
    assert!(PlainDefaultFormValueHolder::default().validate().is_ok());
}

#[derive(GpuiForm, koruma::Koruma)]
struct CfgAttrAnyFalseForm {
    #[cfg_attr(any(), gpui_form(component(number_input)))]
    amount: u32,
}

#[derive(GpuiForm, koruma::Koruma)]
struct CfgAttrNotAllFalseForm {
    #[cfg_attr(not(all()), gpui_form(component(number_input)))]
    amount: u32,
}

#[allow(unexpected_cfgs)]
#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(koruma)]
struct CfgAttrAllAnyFeatureForm {
    #[allow(unexpected_cfgs)]
    #[cfg_attr(all(any(), feature = "serde"), gpui_form(component(input)))]
    name: String,
}

#[derive(GpuiForm, koruma::Koruma)]
struct CfgAttrNotAnyTrueForm {
    #[cfg_attr(not(any()), gpui_form(component(number_input)))]
    amount: u32,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct CfgAttrSkipFalseForm {
    #[cfg_attr(any(), gpui_form(skip))]
    #[gpui_form(component(input))]
    name: String,
}

#[test]
fn statically_false_cfg_attrs_do_not_take_effect() {
    // `any()` is statically false: no number_input wrapping, plain storage.
    let plain = CfgAttrAnyFalseFormFormValueHolder { amount: 3 };
    assert_eq!(plain.amount, 3);

    let plain_not_all = CfgAttrNotAllFalseFormFormValueHolder { amount: 3 };
    assert_eq!(plain_not_all.amount, 3);

    // `not(any())` is statically true: number_input wrapping applies.
    let wrapped = CfgAttrNotAnyTrueFormFormValueHolder { amount: Some(3) };
    assert_eq!(wrapped.amount, Some(3));

    // `all(any(), feature = "serde")` is statically false regardless of the
    // unevaluable feature predicate: the input component must not apply,
    // so the field keeps plain storage (no Option wrapping).
    let no_component = CfgAttrAllAnyFeatureFormFormValueHolder {
        name: "ada".to_string(),
    };
    assert_eq!(no_component.name, "ada");
    // `cfg_attr(any(), gpui_form(skip))` must not drop the field.
    let not_skipped = CfgAttrSkipFalseFormFormValueHolder {
        name: Some("ada".to_string()),
    };
    assert_eq!(not_skipped.name.as_deref(), Some("ada"));
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct OptionalDefaultKind {
    #[gpui_form(component(input), default = Some(7u8))]
    kind: Option<u8>,

    #[gpui_form(component(input), required_if = kind)]
    name: Option<String>,
}

#[test]
fn required_if_does_not_substitute_default_for_absent_optional_controller() {
    let absent = OptionalDefaultKindFormValueHolder::from(OptionalDefaultKind {
        kind: None,
        name: None,
    });
    assert!(absent.kind.is_none());
    assert!(
        absent.validate().is_ok(),
        "genuinely absent optional controller must not require name; errors={:?}",
        absent.validate_fields()
    );
}
