#[test]
fn malformed_koruma_attr_is_rejected() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/malformed_koruma_rejected.rs");
}

#[test]
fn koruma_nested_marker_conflicts_are_rejected() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/koruma_nested_with_validator_rejected.rs");
}

#[test]
fn gpui_form_reports_invalid_custom_component_arguments() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/custom_component_*.rs");
}

#[test]
fn feature_8_form_path_types_do_not_mix() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/form_path_types_do_not_mix.rs");
}

#[test]
fn gpui_form_compiles_koruma_builder_attrs_end_to_end() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/koruma_builder_attrs_pass.rs");
}

#[test]
fn gpui_form_compiles_field_level_state_end_to_end() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/error_for_koruma_pass.rs");
}

#[test]
fn gpui_form_compiles_submit_attr_end_to_end() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/submit_attr_pass.rs");
}

#[test]
fn submit_attr_takes_no_arguments() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/submit_attr_takes_no_args.rs");
}

#[test]
fn async_validate_attr_rejects_malformed_arguments() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/async_validate_bad_args.rs");
}

#[test]
fn gpui_form_compiles_nested_and_list_end_to_end() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/nested_list_pass.rs");
}

#[test]
fn list_component_requires_an_item_kind() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/list_requires_item.rs");
}

#[test]
fn list_item_rejects_unknown_kinds() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/list_item_unknown_kind.rs");
}

#[test]
fn list_item_accepts_custom_components_with_a_shape() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/list_item_custom_pass.rs");
}

#[test]
fn list_item_rejects_bare_custom_without_a_shape() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/list_item_custom_bare.rs");
}

#[test]
fn list_item_accepts_nested_item_forms() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/list_item_nested_pass.rs");
}

#[test]
fn serde_flatten_is_rejected_with_holder_scope_guidance() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/serde_flatten_rejected.rs");
}

#[test]
fn serde_on_a_skip_field_is_rejected() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/serde_on_skip_rejected.rs");
}

#[test]
fn list_nested_rejects_vec_option_items() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/list_nested_vec_option_rejected.rs");
}

#[test]
fn phone_input_rejects_unknown_region_uk() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/phone_input_region_uk.rs");
}

#[test]
fn phone_input_country_must_name_a_sibling_field() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/phone_country_unknown.rs");
}

#[test]
fn date_picker_rejects_malformed_and_inverted_bounds() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/date_picker_bad_date.rs");
    tests.compile_fail("tests/ui/date_picker_min_after_max.rs");
}

#[test]
fn gpui_form_compiles_field_dependencies_end_to_end() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/field_dependencies_pass.rs");
}

#[test]
fn required_if_rejects_unknown_sibling_fields() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/required_if_unknown_sibling.rs");
}

#[test]
fn flat_koruma_nested_cannot_combine_with_required_if_or_phone_input() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/koruma_nested_with_required_if_rejected.rs");
    tests.compile_fail("tests/ui/koruma_nested_with_phone_input_rejected.rs");
}

#[test]
fn depends_on_rejects_self_references() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/depends_on_self.rs");
}

#[test]
fn gpui_form_koruma_fluent_compiles_against_rust_i18n_locales() {
    seed_trybuild_locales();

    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/koruma_fluent_i18n_pass.rs");
}

fn seed_trybuild_locales() {
    use std::fs;
    use std::path::PathBuf;

    let target_dir = resolve_cargo_target_dir();
    let locales_dir = target_dir
        .join("tests")
        .join("trybuild")
        .join(env!("CARGO_PKG_NAME"))
        .join("locales");
    fs::create_dir_all(&locales_dir).expect("trybuild project locales dir");

    let en = locales_dir.join("en.yml");
    fs::write(
        &en,
        "validation:\n  range: \"Must be in the range %{left_delimiter}%{min}, %{max}%{right_delimiter}.\"\n  invalid: \"Invalid value.\"\nsignup_form:\n  seats_label: \"Seats\"\n  note_label: \"Additional notes\"\nplan_tier:\n  basic: \"Basic plan\"\n  professional: \"Professional plan\"\n",
    )
    .expect("write trybuild locales en.yml");

    let test_source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/ui/koruma_fluent_i18n_pass.rs");
    let file = fs::File::options()
        .append(true)
        .open(&test_source)
        .expect("open ui test source");
    file.set_modified(std::time::SystemTime::now())
        .expect("touch ui test source");
}

fn resolve_cargo_target_dir() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("CARGO_TARGET_DIR") {
        return std::path::PathBuf::from(dir);
    }

    let output =
        std::process::Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("run cargo metadata");
    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("parse cargo metadata");
    std::path::PathBuf::from(
        json["target_directory"]
            .as_str()
            .expect("target_directory in cargo metadata"),
    )
}
