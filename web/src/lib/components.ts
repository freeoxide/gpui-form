type FormComponentName =
  | "input"
  | "number_input"
  | "phone_input"
  | "checkbox"
  | "switch"
  | "select"
  | "infinite_select"
  | "date_picker"
  | "file_picker"
  | "textarea"
  | "radio"
  | "slider";

export interface FormComponent {
  readonly name: FormComponentName;
  readonly attribute: string;
  readonly type: string;
  readonly note: string;
  readonly release: "0.11" | "master";
}

export const components: readonly FormComponent[] = [
  {
    name: "input",
    attribute: "component(input)",
    type: "String",
    note: "Other FromStr types work with type, from, and into.",
    release: "0.11",
  },
  {
    name: "number_input",
    attribute: "component(number_input)",
    type: "Option<u32>",
    note: "Add as = f64 for Decimal fields.",
    release: "0.11",
  },
  {
    name: "phone_input",
    attribute: "component(phone_input)",
    type: "Option<String>",
    note: "Needs the phone feature. Set country = <field> to bind it to a country select.",
    release: "0.11",
  },
  {
    name: "checkbox",
    attribute: "component(checkbox)",
    type: "bool",
    note: "A single on/off box for a boolean field.",
    release: "0.11",
  },
  {
    name: "switch",
    attribute: "component(switch)",
    type: "bool",
    note: "An on/off toggle, usually paired with label and description.",
    release: "0.11",
  },
  {
    name: "select",
    attribute: "component(select(searchable))",
    type: "Option<Country>",
    note: "Enum deriving EnumIter, PartialEq, and SelectItem. Drop searchable for a plain list.",
    release: "0.11",
  },
  {
    name: "infinite_select",
    attribute: "component(infinite_select)",
    type: "Country",
    note: "Enum deriving EnumIter and InfiniteSelect for a nested picker. Add max_depth to cap levels.",
    release: "0.11",
  },
  {
    name: "date_picker",
    attribute: "component(date_picker)",
    type: "Option<chrono::NaiveDate>",
    note: "A calendar popover. The min and max bounds are on master only.",
    release: "0.11",
  },
  {
    name: "file_picker",
    attribute: "component(file_picker)",
    type: "PathBuf",
    note: "Opens a native path picker and stores the chosen path.",
    release: "0.11",
  },
  {
    name: "textarea",
    attribute: "component(textarea(min_rows = 2, max_rows = 6))",
    type: "String",
    note: "Optional min_rows and max_rows set the height range.",
    release: "master",
  },
  {
    name: "radio",
    attribute: "component(radio)",
    type: "Choice",
    note: "Enum deriving EnumIter, PartialEq, SelectItem, and Display. Add horizontal to lay the options out in a row.",
    release: "master",
  },
  {
    name: "slider",
    attribute: "component(slider(min = 0, max = 100, step = 5))",
    type: "u32",
    note: "Primitive numeric types only. Newtype and decimal wrappers are not supported.",
    release: "master",
  },
];
