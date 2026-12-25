export interface FormComponent {
  readonly name: string;
  readonly attribute: string;
  readonly type: string;
  readonly unreleased?: boolean;
}

export const components = [
  { name: "input", attribute: "component(input)", type: "String" },
  { name: "number_input", attribute: "component(number_input)", type: "Option<u32>" },
  { name: "phone_input", attribute: "component(phone_input)", type: "Option<String>" },
  { name: "date_picker", attribute: "component(date_picker)", type: "Option<chrono::NaiveDate>" },
  { name: "checkbox", attribute: "component(checkbox)", type: "bool" },
  { name: "switch", attribute: "component(switch)", type: "bool" },
  { name: "slider", attribute: "component(slider(min = 0, max = 100, step = 5))", type: "u32", unreleased: true },
  { name: "select", attribute: "component(select(searchable))", type: "Option<Country>" },
  { name: "infinite_select", attribute: "component(infinite_select)", type: "Country" },
  { name: "radio", attribute: "component(radio)", type: "Language", unreleased: true },
  { name: "textarea", attribute: "component(textarea(min_rows = 2, max_rows = 6))", type: "String", unreleased: true },
  { name: "file_picker", attribute: "component(file_picker)", type: "PathBuf" },
] as const satisfies readonly FormComponent[];
