// Checks that every docs page appears in docs.json navigation exactly once.
// Run from the repo root: node docs/ia/c/check-nav.mjs
import fs from "node:fs";
import path from "node:path";

const root = "docs";
// url-only stub, already out of the nav on the base branch
const ALLOW_ORPHAN = new Set(["guides/external-links/pnpm-catalog"]);

const nav = JSON.parse(fs.readFileSync(path.join(root, "docs.json"), "utf8")).navigation;
const seen = new Map();
const add = (p) => seen.set(p, (seen.get(p) ?? 0) + 1);
const walk = (n) => {
  if (typeof n === "string") return add(n);
  if (Array.isArray(n)) return n.forEach(walk);
  if (n && typeof n === "object") {
    if (n.root) add(n.root);
    for (const k of ["tabs", "dropdowns", "groups", "pages"]) if (n[k]) walk(n[k]);
  }
};
walk(nav);

const files = [];
const scan = (d) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const f = path.join(d, e.name);
    if (e.isDirectory()) {
      if (e.name !== "snippets") scan(f);
    } else if (f.endsWith(".mdx")) files.push(path.relative(root, f).slice(0, -4));
  }
};
scan(root);

const orphans = files.filter((f) => !seen.has(f) && !ALLOW_ORPHAN.has(f));
const dupes = [...seen].filter(([, c]) => c > 1).map(([p]) => p);
const missing = [...seen.keys()].filter((p) => !files.includes(p));
console.log({ files: files.length, navPages: seen.size, orphans, dupes, missing });
process.exit(orphans.length || dupes.length || missing.length ? 1 : 0);
