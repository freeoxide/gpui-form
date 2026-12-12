use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, IntoStaticStr};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Display,
    EnumString,
    Eq,
    IntoStaticStr,
    PartialEq,
    Serialize,
    Deserialize,
)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    #[default]
    Input,
    NumberInput,
    PhoneInput,
    Checkbox,
    Switch,
    Select,
    InfiniteSelect,
    Custom,
    DatePicker,
    FilePicker,
    /// A multi-line text field (`Entity<TextareaState>` in gpui-kit 0.13).
    Textarea,
    /// A value-only radio group (no state entity; like Checkbox/Switch).
    Radio,
    /// A slider (`Entity<SliderState>` in gpui-kit 0.13).
    Slider,
    /// A field whose type is itself a `#[derive(GpuiForm)]` struct, composed
    /// through the nested form's own generated holder. Value-only: renders no
    /// leaf control.
    Nested,
    /// An editable `Vec<T>` field. Value-only: the derive emits holder
    /// add/remove/items operations, not per-item entities.
    List,
}

impl ComponentKind {
    pub fn component_name(self) -> &'static str {
        self.into()
    }

    pub const fn is_value_only_field(self) -> bool {
        matches!(
            self,
            Self::Checkbox | Self::Switch | Self::Radio | Self::Nested | Self::List
        )
    }

    pub const fn needs_value_field(self) -> bool {
        matches!(self, Self::NumberInput)
    }

    pub const fn subscribable(self) -> bool {
        matches!(
            self,
            Self::Input
                | Self::NumberInput
                | Self::PhoneInput
                | Self::Select
                | Self::InfiniteSelect
                | Self::DatePicker
                | Self::FilePicker
                | Self::Textarea
                | Self::Slider
        )
    }

    /// `SliderState` is not `Focusable` in gpui-kit 0.13 (the styled widget
    /// owns its focus handle) and `Radio` is value-only with no entity, so
    /// neither joins this set; `TextareaState` is focusable like `InputState`.
    pub const fn focusable(self) -> bool {
        matches!(
            self,
            Self::Input
                | Self::NumberInput
                | Self::PhoneInput
                | Self::Select
                | Self::InfiniteSelect
                | Self::FilePicker
                | Self::Textarea
        )
    }

    pub const fn default_wraps_in_option(self) -> bool {
        matches!(
            self,
            Self::Input | Self::NumberInput | Self::PhoneInput | Self::FilePicker | Self::Textarea
        )
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SelectBehaviour {
    pub partial: bool,
    pub searchable: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InfiniteSelectBehaviour {
    pub searchable: bool,
    pub max_depth: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberInputKind {
    #[default]
    Float,
    SignedInteger,
    UnsignedInteger,
    Custom,
}

impl NumberInputKind {
    pub const fn is_unsigned(self) -> bool {
        matches!(self, Self::UnsignedInteger)
    }

    /// `type_str` is the caller's type string: the `as = ...` override, else raw.
    /// Only exact Rust primitive names classify as primitives, optionally
    /// after trimming whitespace and stripping a leading
    /// ::core::primitive::, core::primitive::, ::std::primitive:: or
    /// std::primitive:: prefix. Whitespace is collapsed first so token
    /// stream strings such as core :: primitive :: u32 also classify.
    /// Module-qualified custom types that merely start with f/u/i are Custom.
    pub fn classify(type_str: &str) -> Self {
        let compact: String = type_str.chars().filter(|c| !c.is_whitespace()).collect();
        let stripped = [
            "::core::primitive::",
            "core::primitive::",
            "::std::primitive::",
            "std::primitive::",
        ]
        .iter()
        .find_map(|prefix| compact.strip_prefix(*prefix))
        .unwrap_or(compact.as_str());
        match stripped {
            "f32" | "f64" => Self::Float,
            "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => Self::UnsignedInteger,
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => Self::SignedInteger,
            _ => Self::Custom,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NumberInputBehaviour {
    /// Optional `as = ...` override used for numeric validation semantics.
    pub validation_type: Option<&'static str>,
    /// The numeric family this field validates as, produced by
    /// [`NumberInputKind::classify`] and carried through the schema export to
    /// tooling and prototyping.
    pub kind: NumberInputKind,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PhoneInputBehaviour {
    /// When set, the phone number must match the country selected by this
    /// sibling field (`phone_input(country = <field>)`); `None` accepts any
    /// globally valid number. Cross-field enforcement is app/render-layer.
    pub country_field: Option<&'static str>,
    /// ISO region (`phone_input(region = "US")`) used as the default country
    /// for entity-layer validation when set. Mutually exclusive with
    /// `country_field` at parse time in codegen.
    pub region: Option<&'static str>,
}

/// Behaviour payload for `component(textarea(...))`: optional row bounds
/// forwarded to `TextareaState::auto_grow(min, max)` in generated code.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TextareaBehaviour {
    pub min_rows: Option<usize>,
    pub max_rows: Option<usize>,
}

/// Behaviour payload for `component(radio(...))`: layout direction hint for
/// the value-only radio group.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RadioBehaviour {
    pub horizontal: bool,
}

/// Behaviour payload for `component(slider(...))`. Bounds are stored as
/// canonical `&'static str` token strings (the inventory `const` contract);
/// parse them with the `*_f32` helpers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SliderBehaviour {
    pub min: Option<&'static str>,
    pub max: Option<&'static str>,
    pub step: Option<&'static str>,
}

impl SliderBehaviour {
    pub fn min_f32(&self) -> Option<f32> {
        self.min
            .and_then(|value| value.parse::<f32>().ok())
            .filter(|v| v.is_finite())
    }

    pub fn max_f32(&self) -> Option<f32> {
        self.max
            .and_then(|value| value.parse::<f32>().ok())
            .filter(|v| v.is_finite())
    }

    pub fn step_f32(&self) -> Option<f32> {
        self.step
            .and_then(|value| value.parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
    }
}

/// Behaviour payload for `component(date_picker(...))`: optional bounds as
/// canonical token strings (ISO literals or arbitrary expressions).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DatePickerBehaviour {
    pub min: Option<&'static str>,
    pub max: Option<&'static str>,
}

/// How prototyping should render a custom component.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomRenderHint {
    #[default]
    Default,
    ComponentNew,
    Placeholder,
    Wrapper,
}

impl CustomRenderHint {
    pub const fn is_default(&self) -> bool {
        matches!(self, Self::Default)
    }
}

/// Behaviour payload for `component(custom(...))` introspection metadata.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CustomComponentBehaviour {
    /// Human-readable component name for placeholders/docs.
    pub display_name: Option<&'static str>,
    /// Whether a clear action may be offered for this component.
    pub clearable: bool,
    /// Extra `use` paths the generated scaffold may need.
    pub suggested_imports: &'static [&'static str],
    /// How prototyping should render the component.
    pub render_hint: CustomRenderHint,
    /// App-owned wrapper type path when `render_hint` is `Wrapper`.
    pub wrapper: Option<&'static str>,
}

/// Behaviour payload for `component(nested)`: `form_struct` names the nested
/// form struct so generators can resolve its generated types by naming
/// convention. Stays `Copy` — behaviours box nothing (the inventory `const` contract).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NestedBehaviour {
    /// The nested form struct name (e.g. `"Address"`), not a type path.
    pub form_struct: &'static str,
}

/// Behaviour payload for `component(list(item = ...))`: the item kind, with
/// `item_struct` naming the item form/shape struct for nested and custom
/// items (`None` for scalar items).
/// Stays `Copy` — behaviours box nothing (the inventory `const` contract).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ListBehaviour {
    /// The component kind rendered per item: scalar kinds
    /// (`item = input`, ...), `nested` (item form struct), or `custom`
    /// (item custom shape).
    pub item: ComponentKind,
    /// The nested/custom item struct name (e.g. `"Contact"` for nested
    /// items, the custom shape name for custom items, taken from the
    /// `Vec` inner type or `custom(shape = ...)`); `None` for scalar items.
    pub item_struct: Option<&'static str>,
    /// Optional add-button label override from `list(add_label = "...")`;
    /// generators fall back to the `{form}.{field}_add` i18n key.
    pub add_label: Option<&'static str>,
}

#[derive(Clone, Debug, Display, EnumString, Eq, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "snake_case")]
pub enum ComponentsBehaviour {
    Input,
    NumberInput(NumberInputBehaviour),
    PhoneInput(PhoneInputBehaviour),
    Checkbox,
    Switch,
    Select(SelectBehaviour),
    InfiniteSelect(InfiniteSelectBehaviour),
    Custom(CustomComponentBehaviour),
    DatePicker(DatePickerBehaviour),
    FilePicker,
    Textarea(TextareaBehaviour),
    Radio(RadioBehaviour),
    Slider(SliderBehaviour),
    Nested(NestedBehaviour),
    List(ListBehaviour),
}

impl ComponentsBehaviour {
    pub const fn kind(&self) -> ComponentKind {
        match self {
            Self::Input => ComponentKind::Input,
            Self::NumberInput(_) => ComponentKind::NumberInput,
            Self::PhoneInput(_) => ComponentKind::PhoneInput,
            Self::Checkbox => ComponentKind::Checkbox,
            Self::Switch => ComponentKind::Switch,
            Self::Select(_) => ComponentKind::Select,
            Self::InfiniteSelect(_) => ComponentKind::InfiniteSelect,
            Self::Custom(_) => ComponentKind::Custom,
            Self::DatePicker(_) => ComponentKind::DatePicker,
            Self::FilePicker => ComponentKind::FilePicker,
            Self::Textarea(_) => ComponentKind::Textarea,
            Self::Radio(_) => ComponentKind::Radio,
            Self::Slider(_) => ComponentKind::Slider,
            Self::Nested(_) => ComponentKind::Nested,
            Self::List(_) => ComponentKind::List,
        }
    }

    pub fn component_name(&self) -> &'static str {
        self.kind().component_name()
    }

    pub fn is_value_only_field(&self) -> bool {
        self.kind().is_value_only_field()
    }

    pub fn needs_value_field(&self) -> bool {
        self.kind().needs_value_field()
    }

    pub fn partial(&self) -> bool {
        match self {
            Self::Select(options) => options.partial,
            _ => false,
        }
    }

    pub fn subscribable(&self) -> bool {
        self.kind().subscribable()
    }

    pub fn focusable(&self) -> bool {
        self.kind().focusable()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ComponentKind, ComponentsBehaviour, CustomComponentBehaviour, CustomRenderHint,
        DatePickerBehaviour, ListBehaviour, NestedBehaviour, NumberInputKind, PhoneInputBehaviour,
        RadioBehaviour, SelectBehaviour, SliderBehaviour, TextareaBehaviour,
    };

    #[test]
    fn number_input_kind_classifies_the_shared_numeric_families() {
        assert_eq!(NumberInputKind::classify("f32"), NumberInputKind::Float);
        assert_eq!(NumberInputKind::classify("f64"), NumberInputKind::Float);
        assert!(!NumberInputKind::classify("f64").is_unsigned());

        for ty in ["u8", "u16", "u32", "u64", "u128", "usize"] {
            assert_eq!(
                NumberInputKind::classify(ty),
                NumberInputKind::UnsignedInteger,
                "{ty} must classify as the unsigned family"
            );
            assert!(NumberInputKind::classify(ty).is_unsigned());
        }

        for ty in ["i8", "i16", "i32", "i64", "i128", "isize"] {
            assert_eq!(
                NumberInputKind::classify(ty),
                NumberInputKind::SignedInteger,
                "{ty} must classify as the signed family"
            );
            assert!(!NumberInputKind::classify(ty).is_unsigned());
        }

        assert_eq!(
            NumberInputKind::classify("::rust_decimal::Decimal"),
            NumberInputKind::Custom
        );
        assert!(!NumberInputKind::classify("::rust_decimal::Decimal").is_unsigned());
    }

    #[test]
    fn number_input_kind_custom_module_qualified_types_are_custom() {
        for ty in [
            "units::Quantity",
            "user::Price",
            "finance::Money",
            "internal::Decimal",
            "rust_decimal::Decimal",
            "::rust_decimal::Decimal",
            "units :: Quantity",
            "firestore::Document",
            "ultra::Wide",
            "io::Something",
            "flag::Count",
            "Option<u32>",
            "Vec<f64>",
            "f32x",
            "u",
            "i",
            "f",
            "",
        ] {
            assert_eq!(
                NumberInputKind::classify(ty),
                NumberInputKind::Custom,
                "{ty} must classify as Custom, not by first letter"
            );
            assert!(!NumberInputKind::classify(ty).is_unsigned(), "{ty}");
        }
        // Whitespace / primitive-prefix forms still classify accurately.
        for (ty, expected) in [
            ("core::primitive::u32", NumberInputKind::UnsignedInteger),
            ("::core::primitive::f64", NumberInputKind::Float),
            ("core::primitive::i64", NumberInputKind::SignedInteger),
            ("std::primitive::usize", NumberInputKind::UnsignedInteger),
            ("::std::primitive::f32", NumberInputKind::Float),
            ("::std::primitive::isize", NumberInputKind::SignedInteger),
            ("  f64  ", NumberInputKind::Float),
            (" u8", NumberInputKind::UnsignedInteger),
            ("core :: primitive :: u32", NumberInputKind::UnsignedInteger),
        ] {
            assert_eq!(NumberInputKind::classify(ty), expected, "{ty}");
        }
    }

    #[test]
    fn nested_and_list_kinds_are_value_only_non_focusable_non_subscribable() {
        for kind in [ComponentKind::Nested, ComponentKind::List] {
            assert!(kind.is_value_only_field(), "{kind:?} must be value-only");
            assert!(
                !kind.subscribable(),
                "{kind:?} must not be subscribable in v1"
            );
            assert!(!kind.focusable(), "{kind:?} must not be focusable in v1");
            assert!(
                !kind.default_wraps_in_option(),
                "{kind:?} must not wrap in Option"
            );
            assert!(!kind.needs_value_field());
        }
    }

    #[test]
    fn component_names_are_snake_case_for_the_new_kinds() {
        assert_eq!(ComponentKind::Nested.component_name(), "nested");
        assert_eq!(ComponentKind::List.component_name(), "list");
    }

    #[test]
    fn behaviour_variants_round_trip_to_their_kinds() {
        let nested = ComponentsBehaviour::Nested(NestedBehaviour {
            form_struct: "Address",
        });
        assert_eq!(nested.kind(), ComponentKind::Nested);
        assert!(nested.is_value_only_field());

        let list = ComponentsBehaviour::List(ListBehaviour {
            item: ComponentKind::Input,
            item_struct: None,
            add_label: None,
        });
        assert_eq!(list.kind(), ComponentKind::List);
        assert_eq!(list.component_name(), "list");
        assert!(list.is_value_only_field());

        assert_eq!(
            ComponentsBehaviour::Select(SelectBehaviour::default()).kind(),
            ComponentKind::Select
        );
    }

    #[test]
    fn behaviour_payloads_stay_const_constructible_and_copy() {
        const NESTED: ComponentsBehaviour =
            ComponentsBehaviour::Nested(NestedBehaviour { form_struct: "A" });
        const LIST: ComponentsBehaviour = ComponentsBehaviour::List(ListBehaviour {
            item: ComponentKind::Input,
            item_struct: None,
            add_label: None,
        });
        assert_eq!(
            ListBehaviour::default(),
            ListBehaviour {
                item: ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }
        );
        assert!(matches!(NESTED, ComponentsBehaviour::Nested(_)));
        assert!(matches!(LIST, ComponentsBehaviour::List(_)));
        fn assert_copy(_: impl Copy) {}
        assert_copy(NESTED.kind());
        assert_copy(ListBehaviour::default());
    }

    #[test]
    fn textarea_kind_predicates() {
        let kind = ComponentKind::Textarea;
        assert!(!kind.is_value_only_field());
        assert!(!kind.needs_value_field());
        assert!(kind.subscribable());
        assert!(kind.focusable());
        assert!(kind.default_wraps_in_option());
        assert_eq!(kind.component_name(), "textarea");
        assert_eq!(
            ComponentsBehaviour::Textarea(TextareaBehaviour::default()).kind(),
            ComponentKind::Textarea
        );
        assert!(ComponentsBehaviour::Textarea(TextareaBehaviour::default()).subscribable());
        assert!(ComponentsBehaviour::Textarea(TextareaBehaviour::default()).focusable());
    }

    #[test]
    fn radio_kind_predicates() {
        let kind = ComponentKind::Radio;
        assert!(kind.is_value_only_field());
        assert!(!kind.needs_value_field());
        assert!(!kind.subscribable());
        assert!(!kind.focusable());
        assert!(!kind.default_wraps_in_option());
        assert_eq!(kind.component_name(), "radio");
        const BEHAVIOUR: RadioBehaviour = RadioBehaviour { horizontal: true };
        let behaviour = BEHAVIOUR;
        assert!(behaviour.horizontal);
        assert_eq!(
            RadioBehaviour::default(),
            RadioBehaviour { horizontal: false }
        );
        assert_eq!(
            ComponentsBehaviour::Radio(BEHAVIOUR).kind(),
            ComponentKind::Radio
        );
    }

    #[test]
    fn slider_kind_predicates_and_f32_helpers() {
        let kind = ComponentKind::Slider;
        assert!(!kind.is_value_only_field());
        assert!(!kind.needs_value_field());
        assert!(kind.subscribable());
        assert!(
            !kind.focusable(),
            "SliderState is not Focusable in gpui-kit 0.13"
        );
        assert!(!kind.default_wraps_in_option());
        assert_eq!(kind.component_name(), "slider");

        const BEHAVIOUR: SliderBehaviour = SliderBehaviour {
            min: Some("-10.5"),
            max: Some("10.5"),
            step: Some("0.5"),
        };
        assert_eq!(BEHAVIOUR.min_f32(), Some(-10.5));
        assert_eq!(BEHAVIOUR.max_f32(), Some(10.5));
        assert_eq!(BEHAVIOUR.step_f32(), Some(0.5));
        assert_eq!(SliderBehaviour::default().min_f32(), None);
        assert_eq!(
            SliderBehaviour {
                min: Some("not-a-number"),
                max: None,
                step: Some(""),
            }
            .min_f32(),
            None
        );
        assert_eq!(
            SliderBehaviour {
                min: None,
                max: None,
                step: Some(""),
            }
            .step_f32(),
            None
        );
        assert_eq!(BEHAVIOUR.max_f32(), Some(10.5));
        assert_eq!(
            ComponentsBehaviour::Slider(BEHAVIOUR).kind(),
            ComponentKind::Slider
        );
        assert!(ComponentsBehaviour::Slider(BEHAVIOUR).subscribable());
        assert!(!ComponentsBehaviour::Slider(BEHAVIOUR).focusable());
    }

    #[test]
    fn slider_f32_helpers_filter_non_finite_and_non_positive_step() {
        for bad in ["NaN", "inf", "-inf", "infinity"] {
            assert_eq!(
                SliderBehaviour {
                    min: Some(bad),
                    max: None,
                    step: None
                }
                .min_f32(),
                None,
                "{bad}"
            );
            assert_eq!(
                SliderBehaviour {
                    min: None,
                    max: Some(bad),
                    step: None
                }
                .max_f32(),
                None,
                "{bad}"
            );
            assert_eq!(
                SliderBehaviour {
                    min: None,
                    max: None,
                    step: Some(bad)
                }
                .step_f32(),
                None,
                "{bad}"
            );
        }
        assert_eq!(
            SliderBehaviour {
                min: None,
                max: None,
                step: Some("0")
            }
            .step_f32(),
            None
        );
        assert_eq!(
            SliderBehaviour {
                min: None,
                max: None,
                step: Some("-1")
            }
            .step_f32(),
            None
        );
        assert_eq!(
            SliderBehaviour {
                min: Some("-5"),
                max: Some("5"),
                step: Some("0.5")
            }
            .step_f32(),
            Some(0.5)
        );
    }

    #[test]
    fn new_behaviour_payloads_are_const_copy_and_default() {
        const TEXTAREA: TextareaBehaviour = TextareaBehaviour {
            min_rows: Some(2),
            max_rows: Some(6),
        };
        const DATE: DatePickerBehaviour = DatePickerBehaviour {
            min: Some("2024-01-01"),
            max: None,
        };
        const PHONE: PhoneInputBehaviour = PhoneInputBehaviour {
            country_field: None,
            region: Some("US"),
        };
        assert_eq!(TEXTAREA.min_rows, Some(2));
        assert_eq!(DATE.min, Some("2024-01-01"));
        assert_eq!(PHONE.region, Some("US"));
        assert_eq!(PhoneInputBehaviour::default().region, None);
        assert_eq!(PhoneInputBehaviour::default().country_field, None);
        assert_eq!(TextareaBehaviour::default().max_rows, None);
        assert_eq!(DatePickerBehaviour::default().max, None);
        fn assert_copy<T: Copy>(value: T) -> T {
            value
        }
        assert_eq!(assert_copy(TEXTAREA), TEXTAREA);
        assert_eq!(assert_copy(DATE), DATE);
        assert_eq!(assert_copy(PHONE), PHONE);
        assert_eq!(
            ComponentsBehaviour::DatePicker(DATE).kind(),
            ComponentKind::DatePicker
        );
        assert_eq!(
            ComponentsBehaviour::Custom(CustomComponentBehaviour::default()).kind(),
            ComponentKind::Custom
        );
    }

    #[test]
    fn custom_render_hint_defaults_and_predicate() {
        assert_eq!(CustomRenderHint::default(), CustomRenderHint::Default);
        assert!(CustomRenderHint::Default.is_default());
        assert!(!CustomRenderHint::ComponentNew.is_default());
        assert!(!CustomRenderHint::Placeholder.is_default());
        assert!(!CustomRenderHint::Wrapper.is_default());
        assert_eq!(
            CustomComponentBehaviour::default().render_hint,
            CustomRenderHint::Default
        );
        assert!(
            CustomComponentBehaviour::default()
                .suggested_imports
                .is_empty()
        );
        assert!(!CustomComponentBehaviour::default().clearable);
        assert_eq!(CustomComponentBehaviour::default().display_name, None);
        assert_eq!(CustomComponentBehaviour::default().wrapper, None);
    }

    #[test]
    fn custom_component_behaviour_is_const_copy() {
        const BEHAVIOUR: CustomComponentBehaviour = CustomComponentBehaviour {
            display_name: Some("Tags"),
            clearable: true,
            suggested_imports: &["crate::TagsInput"],
            render_hint: CustomRenderHint::Wrapper,
            wrapper: Some("crate::Wrap"),
        };
        let behaviour_copy = BEHAVIOUR;
        assert_eq!(behaviour_copy.display_name, Some("Tags"));
        assert!(behaviour_copy.clearable);
        assert_eq!(behaviour_copy.suggested_imports, &["crate::TagsInput"]);
        assert_eq!(behaviour_copy.wrapper, Some("crate::Wrap"));
        let copied = BEHAVIOUR;
        assert_eq!(copied, BEHAVIOUR);
    }
}
