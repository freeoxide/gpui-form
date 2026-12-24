import { expect, test } from "bun:test";
import { diagnostics } from "#src/lib/diagnostics.ts";

const fixture = (name: string): Promise<string> =>
  Bun.file(new URL(`../../crates/gpui-form-derive/tests/ui/${name}.stderr`, import.meta.url)).text();

test("splits one compiler run into its errors and loses no text", async () => {
  const stderr = await fixture("form_path_types_do_not_mix");
  const found = diagnostics(stderr);
  expect(found.map(({ level }) => level)).toEqual(["error[E0308]", "error[E0308]"]);
  const text = found.map(({ level, message, lines }) =>
    [`${level}: ${message}`, ...lines.map((line) => line.map((span) => span.text).join(""))].join("\n"),
  );
  expect(text.join("\n\n")).toBe(stderr.trimEnd());
});

test("marks the carets as the fault", async () => {
  const [error] = diagnostics(await fixture("required_if_unknown_sibling"));
  expect(error?.lines.flat().filter(({ tone }) => tone === "fault")).toEqual([{ text: "^^^^^^^^^^", tone: "fault" }]);
});

test("refuses text that is not a compiler error", () => {
  expect(() => diagnostics("warning: unused")).toThrow("Not a compiler error");
});
