const atom = /[\p{Alphabetic}\p{N}!#$%&'*+\-/=?^_`{|}~]+/u.source;
const dotAtom = new RegExp(`^${atom}(?:\\.${atom})*$`, "u");
const label = new RegExp(`^${atom}$`, "u");
const labelEdge = /^[\p{Alphabetic}\p{N}](?:.*[\p{Alphabetic}\p{N}])?$/su;
const quoted = /^(?:\\[!-~]|[ \t!#-[\]-~])+$/;
const literal = /^[!-Z^-~]*$/;
const bytes = (text: string): number => new TextEncoder().encode(text).length;

function splitLast(text: string, separator: string): [string, string] | undefined {
  const at = text.lastIndexOf(separator);
  return at < 0 ? undefined : [text.slice(0, at), text.slice(at + separator.length)];
}

function isLocalPart(part: string): boolean {
  if (part === "" || bytes(part) > 64) return false;
  if (part.startsWith('"') && part.endsWith('"')) return part.length > 2 && quoted.test(part.slice(1, -1));
  return dotAtom.test(part);
}

function isDomain(part: string): boolean {
  if (part === "" || bytes(part) > 254) return false;
  if (part.startsWith("[") && part.endsWith("]")) return literal.test(part.slice(1, -1));
  return part.split(".").every((name) => bytes(name) <= 63 && labelEdge.test(name) && label.test(name));
}

function addressOf(text: string): string | undefined {
  const named = splitLast(text, " <");
  if (!named) return text.startsWith("<") ? undefined : text;
  const [name, rest] = named;
  const closed = rest.trim();
  if (!closed.endsWith(">")) return undefined;
  const address = closed.slice(0, -1);
  return name.trim() === "" && address.startsWith("<") ? undefined : address;
}

// why: EmailValidation in koruma-collection 0.9 calls EmailAddress::is_valid from the email_address 0.2.9 crate.
export function isEmail(text: string): boolean {
  const parts = splitLast(addressOf(text) ?? "", "@");
  return parts !== undefined && isLocalPart(parts[0]) && isDomain(parts[1]);
}
