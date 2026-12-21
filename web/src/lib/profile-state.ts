export const fieldNames = ["username", "age", "country", "subscribe"] as const;

export type FieldName = (typeof fieldNames)[number];

export type Profile = {
  username: string | null;
  age: number | null;
  country: string;
  subscribe: boolean;
};

export const defaultProfile: Profile = { username: null, age: null, country: "France", subscribe: false };

const U32_MAX = 4_294_967_295;

export function textOrNone(text: string | undefined): string | null {
  return text === undefined || text === "" ? null : text;
}

export function parseAge(text: string): number | null {
  if (!/^\d+$/.test(text)) return null;
  const value = Number(text);
  return value <= U32_MAX ? value : null;
}

export function changedFields(baseline: Profile, current: Profile): FieldName[] {
  return fieldNames.filter((name) => baseline[name] !== current[name]);
}

export function pathList(names: Iterable<FieldName>): string {
  const touched = new Set(names);
  return `[${fieldNames.filter((name) => touched.has(name)).join(", ")}]`;
}

const option = (value: string | null) => (value === null ? "None" : `Some(${value})`);

const patchSlots: Record<FieldName, (profile: Profile) => string> = {
  username: ({ username }) => option(username === null ? null : JSON.stringify(username)),
  age: ({ age }) => option(age === null ? null : String(age)),
  country: ({ country }) => country,
  subscribe: ({ subscribe }) => String(subscribe),
};

export function patchText(baseline: Profile, current: Profile): string {
  const changed = new Set(changedFields(baseline, current));
  const slots = fieldNames.map(
    (name) => `    ${name}: ${option(changed.has(name) ? patchSlots[name](current) : null)},`,
  );
  return ["UserProfileFormPatch {", ...slots, "}"].join("\n");
}
