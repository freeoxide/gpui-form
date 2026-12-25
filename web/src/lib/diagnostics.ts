type Tone = "gutter" | "fault" | "reason" | "text";

export interface Span {
  readonly text: string;
  readonly tone: Tone;
}

export interface Diagnostic {
  readonly level: string;
  readonly message: string;
  readonly lines: readonly (readonly Span[])[];
}

function underline(text: string): Span[] {
  const at = text.indexOf("^");
  if (at < 0) return [{ text, tone: "reason" }];
  return [
    { text: text.slice(0, at), tone: "reason" },
    { text: text.slice(at), tone: "fault" },
  ];
}

function spans(line: string): Span[] {
  const [, gutter = "", rest = ""] = line.match(/^(\s*(?:\d+ )?\||\s*-->)(.*)$/) ?? [];
  if (gutter === "") return [{ text: line, tone: "text" }];
  const source = /\d/.test(gutter) || gutter.includes("-->");
  return [{ text: gutter, tone: "gutter" }, ...(source ? [{ text: rest, tone: "text" } as const] : underline(rest))];
}

export function diagnostics(stderr: string): Diagnostic[] {
  return stderr
    .trimEnd()
    .split("\n\n")
    .map((block) => {
      const [head = "", ...lines] = block.split("\n");
      const [level = "", message = ""] = head.split(/: (.*)/s);
      if (!level.startsWith("error") || message === "") throw new Error(`Not a compiler error: "${head}".`);
      return { level, message, lines: lines.map(spans) };
    });
}
