// A small JavaScript scanner for the rewrites compose.mjs makes to an agent's code: finds calls
// of a name and their argument ranges, skipping strings, template literals, comments and
// regex literals (roughly). No full parse: it only needs to match brackets reliably.

const ID = /[\w$]/;

/**
 * Mask of `code`: every char inside a string, template text, comment or regex literal becomes a
 * space (newlines kept), so bracket matching and name search see only code.
 */
export function maskCode(code) {
  const out = code.split("");
  const blank = (i) => {
    if (out[i] !== "\n") out[i] = " ";
  };
  const templateDepth = []; // brace depth at which each open `${` resumes its template
  let depth = 0;
  let i = 0;
  let lastSignificant = "";
  while (i < code.length) {
    const c = code[i];
    const n = code[i + 1];
    if (c === "/" && n === "/") {
      while (i < code.length && code[i] !== "\n") blank(i++);
      continue;
    }
    if (c === "/" && n === "*") {
      const end = code.indexOf("*/", i + 2);
      const stop = end < 0 ? code.length : end + 2;
      while (i < stop) blank(i++);
      continue;
    }
    if (c === '"' || c === "'") {
      i++;
      while (i < code.length && code[i] !== c && code[i] !== "\n") {
        if (code[i] === "\\") blank(i++);
        blank(i++);
      }
      i++;
      lastSignificant = c;
      continue;
    }
    if (c === "`" || (c === "}" && templateDepth.length && templateDepth[templateDepth.length - 1] === depth)) {
      if (c === "}") templateDepth.pop();
      i++;
      // template text until ` or ${
      while (i < code.length && code[i] !== "`") {
        if (code[i] === "\\") {
          blank(i++);
          blank(i++);
          continue;
        }
        if (code[i] === "$" && code[i + 1] === "{") {
          templateDepth.push(depth);
          i += 2;
          break;
        }
        blank(i++);
      }
      if (code[i] === "`") i++;
      lastSignificant = "`";
      continue;
    }
    if (c === "/" && !/[\w$)\]}]/.test(lastSignificant)) {
      // regex literal
      i++;
      let inClass = false;
      while (i < code.length && code[i] !== "\n") {
        if (code[i] === "\\") {
          blank(i++);
          blank(i++);
          continue;
        }
        if (code[i] === "[") inClass = true;
        else if (code[i] === "]") inClass = false;
        else if (code[i] === "/" && !inClass) break;
        blank(i++);
      }
      i++;
      while (i < code.length && /[a-z]/.test(code[i])) i++;
      lastSignificant = "/";
      continue;
    }
    if (c === "{") depth++;
    else if (c === "}") depth--;
    if (!/\s/.test(c)) lastSignificant = c;
    i++;
  }
  return out.join("");
}

/**
 * Calls of `name(` in `code` (not `x.name(`), with their argument ranges.
 * @returns {{ start: number, open: number, close: number, args: { start: number, end: number }[] }[]}
 */
export function findCalls(code, name, masked = maskCode(code)) {
  const calls = [];
  const re = new RegExp(`(?<![\\w$.])${name.replace(/\$/g, "\\$")}\\s*\\(`, "g");
  for (const m of masked.matchAll(re)) {
    const start = m.index;
    const open = start + m[0].length - 1;
    const args = [];
    let d = 0;
    let argStart = open + 1;
    let close = -1;
    for (let j = open; j < masked.length; j++) {
      const c = masked[j];
      if (c === "(" || c === "[" || c === "{") d++;
      else if (c === ")" || c === "]" || c === "}") {
        d--;
        if (d === 0) {
          close = j;
          if (masked.slice(argStart, j).trim()) args.push({ start: argStart, end: j });
          break;
        }
      } else if (c === "," && d === 1) {
        args.push({ start: argStart, end: j });
        argStart = j + 1;
      }
    }
    if (close < 0) continue;
    // trim whitespace around each argument
    for (const a of args) {
      while (a.start < a.end && /\s/.test(code[a.start])) a.start++;
      while (a.end > a.start && /\s/.test(code[a.end - 1])) a.end--;
    }
    calls.push({ start, open, close, args });
  }
  return calls;
}

export function isFunctionText(text) {
  return /^(async\s+)?(function\b|\([^]*?\)\s*=>|[A-Za-z_$][\w$]*\s*=>)/.test(text.trim());
}

export { ID };
