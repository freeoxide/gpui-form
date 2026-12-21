import { expect, test } from "bun:test";
import { withTrailingSlashes } from "../src/lib/links.ts";

test("page links gain a trailing slash, with or without a fragment", () => {
  expect(withTrailingSlashes('<a href="/docs/submit">')).toBe('<a href="/docs/submit/">');
  expect(withTrailingSlashes('<a href="/docs/submit#live">')).toBe('<a href="/docs/submit/#live">');
});

test("home, files, fragments, and external links stay as they are", () => {
  const html = '<a href="/"><a href="/docs/"><a href="/feed.xml"><a href="#top"><a href="https://docs.rs/x">';
  expect(withTrailingSlashes(html)).toBe(html);
});
