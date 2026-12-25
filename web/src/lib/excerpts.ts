export function excerpt(source: string, first: string, last: string): string {
  const found = source.indexOf(first);
  const end = source.indexOf(last, found);
  if (found < 0 || end < 0) throw new Error(`The source no longer contains "${found < 0 ? first : last}".`);
  const lineEnd = source.indexOf("\n", end + last.length - 1);
  const lines = source.slice(source.lastIndexOf("\n", found) + 1, lineEnd < 0 ? undefined : lineEnd).split("\n");
  const indent = lines[0]?.search(/\S/) ?? 0;
  return lines.map((line) => line.slice(indent)).join("\n");
}

export function localeString(yaml: string, key: string): string {
  const [section = "", name = ""] = key.split(".");
  const body = yaml.split(new RegExp(`^${section}:\\n`, "m"))[1]?.split(/^\S/m)[0] ?? "";
  const value = body.match(new RegExp(`^  ${name}: "(.*)"$`, "m"))?.[1];
  if (value === undefined) throw new Error(`The locale file no longer contains "${key}".`);
  return value;
}
