import { excerpt, localeString } from "#src/lib/excerpts.ts";
import { fieldNames, ruleIds, rules, type FieldName, type RuleId } from "#src/lib/signup.ts";

interface SourceLine {
  readonly at: number;
  readonly text: string;
  readonly rule?: RuleId;
}

export interface SourceRow {
  readonly field?: FieldName;
  readonly folded: readonly string[];
  readonly lines: readonly SourceLine[];
}

const messageKeys = ["required", "email", "range", "len"] as const;
const appKeys = ["title", "locale_hint", "submit", "submitting", "reset", "invalid", "saved"] as const;
const stateKeys = ["dirty", "valid", "submit_count", "changed", "touched"] as const;
const labelKeys = ["username", "email", "age", "newsletter", "code", "address_city", "address_zip"] as const;

type Strings<Key extends string> = Readonly<Record<Key, string>>;
export type StateKey = (typeof stateKeys)[number];

export interface SignupStrings {
  readonly app: Strings<(typeof appKeys)[number] | StateKey>;
  readonly labels: Strings<(typeof labelKeys)[number]>;
  readonly errors: Strings<(typeof messageKeys)[number]>;
}

export const signupStruct = (source: string): string =>
  excerpt(source, "#[derive(Clone, Debug, Default, GpuiForm, Koruma, KorumaAllDisplay)]", "pub session_id: u32,\n}");

const nameOf = (lines: readonly SourceLine[]): string =>
  lines.map(({ text }) => text.match(/^ {4}pub (\w+):/)?.[1]).find((name) => name !== undefined) ?? "";

function withRules(field: FieldName, lines: readonly SourceLine[]): SourceLine[] {
  const own = ruleIds.filter((id) => rules[id].field === field);
  for (const id of own) {
    if (!lines.some(({ text }) => text.includes(rules[id].line))) {
      throw new Error(`The Signup struct no longer contains "${rules[id].line}".`);
    }
  }
  return lines.map((line) => ({ ...line, rule: own.find((id) => line.text.includes(rules[id].line)) }));
}

function blocks(lines: readonly SourceLine[]): SourceLine[][] {
  const groups: SourceLine[][] = [[]];
  for (const line of lines) {
    if (line.text === "") groups.push([]);
    else groups.at(-1)?.push(line);
  }
  return groups;
}

export function sourceRows(struct: string): SourceRow[] {
  const all = struct.split("\n").map((text, at) => ({ at, text }));
  const open = all.findIndex(({ text }) => text.endsWith("{"));
  const rows: SourceRow[] = [{ folded: [], lines: all.slice(0, open + 1) }];
  let folded: string[] = [];
  for (const block of blocks(all.slice(open + 1, -1))) {
    const name = nameOf(block);
    const field = fieldNames.find((known) => known === name);
    if (field) {
      rows.push({ field, folded, lines: withRules(field, block) });
      folded = [];
    } else folded.push(name);
  }
  return [...rows, { folded, lines: all.slice(-1) }];
}

function pick<Key extends string>(yaml: string, keys: readonly Key[], path: (key: Key) => string): Strings<Key> {
  return Object.fromEntries(keys.map((key) => [key, localeString(yaml, path(key))])) as Record<Key, string>;
}

export const signupStrings = (yaml: string): SignupStrings => ({
  app: pick(yaml, [...appKeys, ...stateKeys], (key) => `app.${key}`),
  labels: pick(yaml, labelKeys, (key) => `signup.${key}_label`),
  errors: pick(yaml, messageKeys, (key) => `validation.${key}`),
});
