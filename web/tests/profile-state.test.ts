import { describe, expect, test } from "bun:test";
import { changedFields, defaultProfile, parseAge, patchText, pathList } from "../src/lib/profile-state.ts";

describe("profile state preview", () => {
  test("an untouched form has no changes", () => {
    expect(changedFields(defaultProfile, { ...defaultProfile })).toEqual([]);
  });

  test("changed fields and touched paths keep declaration order", () => {
    const current = { ...defaultProfile, subscribe: true, username: "ada" };
    expect(changedFields(defaultProfile, current)).toEqual(["username", "subscribe"]);
    expect(pathList(["subscribe", "username"])).toBe("[username, subscribe]");
  });

  test("a cleared option field is Some(None), an unchanged one is None", () => {
    const patch = patchText({ ...defaultProfile, username: "ada" }, defaultProfile);
    expect(patch).toContain("username: Some(None),");
    expect(patch).toContain("age: None,");
  });

  test("age accepts only values that fit u32", () => {
    expect(parseAge("42")).toBe(42);
    expect(parseAge("4294967295")).toBe(4_294_967_295);
    expect(parseAge("4294967296")).toBeNull();
    expect(parseAge("-1")).toBeNull();
    expect(parseAge("")).toBeNull();
  });
});
