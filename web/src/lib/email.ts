const atom = /[A-Za-z0-9!#$%&'*+\-/=?^_`{|}~\u{80}-\u{10FFFF}]+/u.source;
const dotAtom = new RegExp(`^${atom}(?:\\.${atom})*$`, "u");
const label = /^[A-Za-z0-9\-\u{80}-\u{10FFFF}]+$/u;
const labelEdge = /^[\p{Alphabetic}\p{N}](?:.*[\p{Alphabetic}\p{N}])?$/su;
const quoted = /^(?:\\[!-~]|[ \t!#-[\]-~\u{80}-\u{10FFFF}])+$/u;
const octet = /(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)/.source;
const ipv4 = new RegExp(`^${octet}(?:\\.${octet}){3}$`);
const quotedOrName = /"(?:\\.|[^"\\])*(?:"|$)| </gsu;
const bytes = (text: string): number => new TextEncoder().encode(text).length;

function splitAt(text: string, at: number, length: number): [string, string] | undefined {
  return at < 0 ? undefined : [text.slice(0, at), text.slice(at + length)];
}

function isLocalPart(part: string): boolean {
  if (part === "" || bytes(part) > 64) return false;
  if (part.startsWith('"') && part.endsWith('"')) return part.length > 2 && quoted.test(part.slice(1, -1));
  return dotAtom.test(part);
}

function isIpv6(text: string): boolean {
  if (!/^[\da-f:.]+$/i.test(text) || !URL.canParse(`http://[${text}]/`)) return false;
  const groups = text.split(":").filter((group) => group !== "");
  const count = groups.length + (text.includes(".") ? 1 : 0);
  return !text.includes("::") || count < 8;
}

function isAddressLiteral(text: string): boolean {
  return /^ipv6:/i.test(text) ? isIpv6(text.slice(5)) : ipv4.test(text) || isIpv6(text);
}

function isDomain(part: string): boolean {
  if (part === "" || bytes(part) > 254) return false;
  if (part.startsWith("[") && part.endsWith("]")) return isAddressLiteral(part.slice(1, -1));
  return part.split(".").every((name) => bytes(name) <= 63 && labelEdge.test(name) && label.test(name));
}

function addressOf(text: string): string | undefined {
  const separator = [...text.matchAll(quotedOrName)].findLast(([match]) => match === " <");
  const named = splitAt(text, separator?.index ?? -1, 2);
  if (!named) return text.startsWith("<") ? undefined : text;
  const [name, rest] = named;
  const closed = rest.trim();
  if (!closed.endsWith(">")) return undefined;
  const address = closed.slice(0, -1);
  return name.trim() === "" && address.startsWith("<") ? undefined : address;
}

// why: EmailValidation in koruma-collection 0.16 calls EmailAddress::is_valid from the email_address 0.3.1 crate.
export function isEmail(text: string): boolean {
  const address = addressOf(text) ?? "";
  const parts = splitAt(address, address.lastIndexOf("@"), 1);
  return parts !== undefined && isLocalPart(parts[0]) && isDomain(parts[1]);
}
