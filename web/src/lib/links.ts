const internalPageHref = /(\shref=")(\/(?:[\w-]+\/)*[\w-]+)(?=["#])/g;

export function withTrailingSlashes(html: string): string {
  return html.replace(internalPageHref, "$1$2/");
}
