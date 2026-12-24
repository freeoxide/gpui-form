import { expect, test } from "bun:test";
import { isEmail } from "#src/lib/email.ts";

test.each([
  "ada@example.com",
  "user.name+tag@example.co.uk",
  "ada@localhost",
  "ada@[127.0.0.1]",
  '"quoted name"@example.com',
  "Ada <ada@example.com>",
  "用户@例子.广告",
])("%s is an address the crate accepts", (address) => {
  expect(isEmail(address)).toBe(true);
});

test.each([
  "ada",
  "ada@",
  "@example.com",
  "ada example@example.com",
  "ada..lovelace@example.com",
  "ada@example..com",
  "ada@-example.com",
  "ada@example.com.",
  '""@example.com',
  "<ada@example.com>",
  "Ada <ada@example.com",
  `${"a".repeat(65)}@example.com`,
])("%s is an address the crate rejects", (address) => {
  expect(isEmail(address)).toBe(false);
});
