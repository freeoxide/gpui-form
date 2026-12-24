import en from "../../../examples/forms-demo/locales/en.yml?raw";
import fr from "../../../examples/forms-demo/locales/fr-FR.yml?raw";
import zh from "../../../examples/forms-demo/locales/zh-CN.yml?raw";
import main from "../../../examples/forms-demo/src/main.rs?raw";
import { excerpt } from "#src/lib/excerpts.ts";
import type { SignupLocales } from "#src/lib/signup-form.ts";
import { signupStrings, signupStruct } from "#src/lib/signup-source.ts";
import { repository } from "#src/site.ts";

export const demoPath = "examples/forms-demo/src/main.rs";
export const demoCommand = "cargo run -p forms-demo";
export const demoSource = `${repository}/blob/master/${demoPath}`;
export const struct = signupStruct(main);
export const locales: SignupLocales = { en: signupStrings(en), fr: signupStrings(fr), zh: signupStrings(zh) };

export const viewCode = [
  {
    value: "create",
    label: "Create",
    code: excerpt(
      main,
      "let mut form = SignupFormState::new(",
      "let address_zip_input = cx.new(|cx| InputState::new(window, cx));",
    ),
  },
  {
    value: "change",
    label: "Read a change",
    code: excerpt(main, "fn on_age_change(", "_ => {},\n        }\n    }"),
  },
  {
    value: "draw",
    label: "Draw the field",
    code: excerpt(
      main,
      "field()\n                            .label(t!(SignupFormValueHolder::AGE_LABEL_KEY)",
      ".child(NumberInput::new(&self.fields.age_number_input)),\n                            ),",
    ),
  },
  {
    value: "submit",
    label: "Submit",
    code: [
      excerpt(main, "impl SubmitAction<SignupFormValueHolder> for SignupSubmit {", "\n}"),
      excerpt(main, "fn submit(&mut self, cx: &mut Context<Self>) {", ".detach();\n        cx.notify();\n    }"),
    ].join("\n\n"),
  },
] as const;
