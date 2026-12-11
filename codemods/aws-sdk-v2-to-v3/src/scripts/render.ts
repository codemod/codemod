/** A span of the source and the text that replaces it. */
export interface Rewrite {
  start: number;
  end: number;
  /** Builds the new text. `sub` renders a span inside this one with the rewrites inside it applied. */
  build: (sub: Sub) => string;
}

export type Sub = (span: { start: number; end: number }) => string;

/**
 * Applies rewrites that may nest: a rewritten call whose receiver is a rewritten `new` expression
 * gets the new receiver. A rewrite that only partly overlaps one already applied is dropped.
 */
export function render(source: string, rewrites: Rewrite[]): string {
  const sorted = [...rewrites].sort((a, b) => a.start - b.start || b.end - a.end);
  const span = (outer: Rewrite | null, start: number, end: number): string => {
    let out = "";
    let at = start;
    for (const r of sorted) {
      if (r === outer || r.start < at || r.end > end) continue;
      out += source.slice(at, r.start) + r.build((s) => span(r, s.start, s.end));
      at = r.end;
    }
    return out + source.slice(at, end);
  };
  return span(null, 0, source.length);
}
