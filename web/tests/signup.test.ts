import { describe, expect, test } from "bun:test";
import {
  acceptsAge,
  changedFields,
  emptySignup,
  failingRules,
  inOrder,
  rejectedSignup,
  rules,
  type Signup,
} from "#src/lib/signup.ts";

const complete: Signup = { ...emptySignup, username: "ada", code: "AB12", age: 30, city: "Paris" };

describe("the rules of the forms-demo Signup", () => {
  test("an empty form fails its three required fields", () => {
    expect(failingRules(emptySignup)).toEqual(["username.required", "code.required", "address.required"]);
  });

  test("a complete form passes, with email and age left out", () => {
    expect(failingRules(complete)).toEqual([]);
    expect(failingRules({ ...complete, age: null })).toEqual([]);
  });

  test("email is required only while subscribing", () => {
    expect(failingRules({ ...complete, newsletter: true })).toEqual(["email.required"]);
    expect(failingRules({ ...complete, newsletter: true, email: "ada@example.com" })).toEqual([]);
    expect(failingRules({ ...complete, email: "ada" })).toEqual(["email.email"]);
  });

  test("the age and invite code bounds are inclusive", () => {
    expect([0, 1, 130, 131].map((age) => failingRules({ ...complete, age }).length)).toEqual([1, 0, 0, 1]);
    expect(["A", "AB", "ABCDEFGH", "ABCDEFGHI"].map((code) => failingRules({ ...complete, code }).length)).toEqual([
      1, 0, 0, 1,
    ]);
  });

  test("the first paint shows the two errors a visitor can fix", () => {
    expect(failingRules(rejectedSignup).map((id) => rules[id].message)).toEqual(["required", "range"]);
  });
});

describe("field state", () => {
  test("changed fields keep declaration order and address counts once", () => {
    expect(changedFields(emptySignup, { ...emptySignup, zip: "75001", city: "Paris", username: "ada" })).toEqual([
      "username",
      "address",
    ]);
    expect(changedFields(complete, { ...complete })).toEqual([]);
  });

  test("touched fields are listed in declaration order", () => {
    expect(inOrder(new Set(["code", "username"] as const))).toEqual(["username", "code"]);
  });

  test("the age input takes only text that parses as u32", () => {
    expect(["", "42", "4294967295", "4294967296", "-1", "1.5", "abc"].map(acceptsAge)).toEqual([
      true,
      true,
      true,
      false,
      false,
      false,
      false,
    ]);
  });
});
