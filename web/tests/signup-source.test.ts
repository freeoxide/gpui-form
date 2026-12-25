import { expect, test } from "bun:test";
import { signupStrings, signupStruct, sourceRows } from "#src/lib/signup-source.ts";
import { ruleIds } from "#src/lib/signup.ts";

const demo = new URL("../../examples/forms-demo/", import.meta.url);
const read = (path: string): Promise<string> => Bun.file(new URL(path, demo)).text();
const main = await read("src/main.rs");

test("every line of the struct lands in a row or a fold", () => {
  const rows = sourceRows(signupStruct(main));
  expect(rows.map(({ field, folded }) => [field ?? "", ...folded].join(" "))).toEqual([
    "",
    "username",
    "email",
    "age",
    "newsletter country state language",
    "code notifications",
    "address birth_date",
    " tags session_id",
  ]);
  expect(rows[0]?.lines.at(-1)?.text).toBe("pub struct Signup {");
  expect(rows.at(-1)?.lines.map(({ text }) => text)).toEqual(["}"]);
});

test("every rule points at one line", () => {
  const marked = sourceRows(signupStruct(main)).flatMap(({ lines }) => lines.flatMap(({ rule }) => rule ?? []));
  expect(marked).toEqual([
    "username.required",
    "email.required",
    "email.email",
    "age.range",
    "code.len",
    "code.required",
    "address.required",
  ]);
  expect(new Set(marked)).toEqual(new Set(ruleIds));
});

test("the invite code keeps the bounds the page checks", () => {
  expect(main).toContain("#[koruma(LenValidation::<_>::builder().min(2).max(8))]\n    pub value: String,");
});

test("the strings come from all three locale files", async () => {
  const [en, fr, zh] = await Promise.all(["en", "fr-FR", "zh-CN"].map((locale) => read(`locales/${locale}.yml`)));
  expect(signupStrings(en ?? "").errors.required).toBe("This field is required.");
  expect(signupStrings(fr ?? "").errors.required).toBe("Ce champ est obligatoire.");
  expect(signupStrings(zh ?? "").labels.username).toBe("用户名");
});
