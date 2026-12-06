// The cookbook (docs/cookbook/*.md) is one source for three places: the human docs, the server's
// instructions (a few recipes, compact) and api_docs (every recipe, plus apis.md's worked examples).
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** Recipes the instructions include, in order. */
export const INSTRUCTION_RECIPES = [1, 5, 8, 11, 19, 22, 23];

function frontmatter(text) {
  const m = text.match(/^---\n([\s\S]*?)\n---\n/);
  const out = {};
  if (!m) return { meta: out, body: text };
  for (const line of m[1].split("\n")) {
    const kv = line.match(/^(\w+):\s*(.*)$/);
    if (!kv) continue;
    let v = kv[2].trim();
    if (/^\[.*\]$/.test(v)) v = v.slice(1, -1).split(",").map((s) => s.trim()).filter(Boolean);
    out[kv[1]] = v;
  }
  return { meta: out, body: text.slice(m[0].length) };
}

/** `**Label:** text` sections of a recipe body, with the code blocks under them. */
function sections(body) {
  const out = {};
  const parts = body.split(/^\*\*([A-Za-z ]+):\*\*/m);
  out.heading = parts[0].match(/^# (.+)$/m)?.[1] ?? "";
  for (let i = 1; i < parts.length; i += 2) out[parts[i].trim().toLowerCase()] = parts[i + 1].trim();
  return out;
}

export function loadRecipes(dir) {
  let names = [];
  try {
    names = readdirSync(dir).filter((n) => /^\d\d-.*\.md$/.test(n)).sort();
  } catch {
    return [];
  }
  return names.map((name) => {
    const text = readFileSync(join(dir, name), "utf8");
    const { meta, body } = frontmatter(text);
    const s = sections(body);
    return {
      id: Number(meta.id ?? name.slice(0, 2)),
      file: name,
      title: meta.title ?? s.heading,
      heading: s.heading,
      language: meta.language ?? "",
      task: meta.task ?? "",
      apis: Array.isArray(meta.apis) ? meta.apis : meta.apis ? [meta.apis] : [],
      proposed: Boolean(meta.proposed),
      problem: s.problem ?? "",
      without: s.without ?? "",
      with: s.with ?? "",
      output: s.output ?? "",
      why: s.why ?? "",
      seeAlso: s["see also"] ?? "",
      text: body.trim(),
    };
  });
}

const firstSentence = (text) => (text.match(/^[\s\S]*?[.!?](\s|$)/)?.[0] ?? text).trim();

/** A recipe as the instructions show it: problem, what grep gets wrong, the code, why. */
export function compactRecipe(r) {
  return [
    `### ${r.id}. ${r.heading}`,
    `${r.problem} Without: ${firstSentence(r.without)}`,
    r.with,
    `Why: ${firstSentence(r.why)}`,
  ].join("\n");
}

/** apis.md: `## API` sections, each with `### example` subsections. */
export function loadApiExamples(file) {
  let text = "";
  try {
    text = readFileSync(file, "utf8");
  } catch {
    return [];
  }
  const out = [];
  for (const part of text.split(/^(?=## )/m).slice(1)) {
    const api = part.match(/^## (.+)$/m)[1].trim();
    const intro = part.split(/^### /m)[0].replace(/^## .+$/m, "").trim();
    for (const ex of part.split(/^### /m).slice(1)) {
      const title = ex.split("\n")[0].trim();
      out.push({ api, intro, title, text: ex.slice(title.length).trim() });
    }
  }
  return out;
}
