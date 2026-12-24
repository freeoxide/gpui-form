import { isEmail } from "#src/lib/email.ts";

export const fieldNames = ["username", "email", "age", "newsletter", "code", "address"] as const;
export type FieldName = (typeof fieldNames)[number];

export interface Signup {
  readonly username: string | null;
  readonly email: string | null;
  readonly age: number | null;
  readonly newsletter: boolean;
  readonly code: string | null;
  readonly city: string | null;
  readonly zip: string | null;
}

export const rules = {
  "username.required": { field: "username", line: "pub username: String,", message: "required" },
  "email.required": { field: "email", line: "required_if = newsletter", message: "required" },
  "email.email": { field: "email", line: "EmailValidation::<_>::builder()", message: "email" },
  "age.range": { field: "age", line: "RangeValidation::<_>::builder().min(1).max(130)", message: "range" },
  "code.required": { field: "code", line: "pub code: RequestCode,", message: "required" },
  "code.len": { field: "code", line: "#[koruma(newtype)]", message: "len" },
  "address.required": { field: "address", line: "#[koruma(nested)]", message: "required" },
} as const satisfies Record<string, { field: FieldName; line: string; message: string }>;

export type RuleId = keyof typeof rules;
export type MessageKey = (typeof rules)[RuleId]["message"];

export const isRuleId = (id: string): id is RuleId => Object.hasOwn(rules, id);
export const ruleIds: readonly RuleId[] = Object.keys(rules).filter(isRuleId);

export const emptySignup: Signup = {
  username: null,
  email: null,
  age: null,
  newsletter: false,
  code: null,
  city: null,
  zip: null,
};

export const rejectedSignup: Signup = {
  ...emptySignup,
  username: "ada",
  age: 200,
  newsletter: true,
  code: "AB12",
  city: "Paris",
};

const length = (text: string): number => Array.from(text).length;
const outside = (value: number, min: number, max: number): boolean => value < min || value > max;

function emailRule({ email, newsletter }: Signup): RuleId | undefined {
  if (email === null) return newsletter ? "email.required" : undefined;
  return isEmail(email) ? undefined : "email.email";
}

function codeRule({ code }: Signup): RuleId | undefined {
  if (code === null) return "code.required";
  return outside(length(code), 2, 8) ? "code.len" : undefined;
}

export function failingRules(signup: Signup): RuleId[] {
  const failing: (RuleId | undefined)[] = [
    signup.username === null ? "username.required" : undefined,
    emailRule(signup),
    signup.age !== null && outside(signup.age, 1, 130) ? "age.range" : undefined,
    codeRule(signup),
    signup.city === null ? "address.required" : undefined,
  ];
  return failing.filter((rule) => rule !== undefined);
}

const same: Record<FieldName, (a: Signup, b: Signup) => boolean> = {
  username: (a, b) => a.username === b.username,
  email: (a, b) => a.email === b.email,
  age: (a, b) => a.age === b.age,
  newsletter: (a, b) => a.newsletter === b.newsletter,
  code: (a, b) => a.code === b.code,
  address: (a, b) => a.city === b.city && a.zip === b.zip,
};

export const changedFields = (baseline: Signup, current: Signup): FieldName[] =>
  fieldNames.filter((name) => !same[name](baseline, current));

export const inOrder = (fields: ReadonlySet<FieldName>): FieldName[] => fieldNames.filter((name) => fields.has(name));

export const textOrNone = (text: string): string | null => (text === "" ? null : text);

// why: the generated number input refuses keystrokes that do not parse as the field's own type, here u32.
export const acceptsAge = (text: string): boolean => /^\d*$/.test(text) && Number(text) <= 4_294_967_295;
