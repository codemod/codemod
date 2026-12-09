import fs from "node:fs";
import path from "node:path";
const root = "docs";
const j = JSON.parse(fs.readFileSync(path.join(root, "docs.json"), "utf8"));
const seen = new Map();
const add = (p) => seen.set(p, (seen.get(p) ?? 0) + 1);
const walk = (n) => {
  if (typeof n === "string") return add(n);
  if (Array.isArray(n)) return n.forEach(walk);
  if (n && typeof n === "object") {
    if (n.root) add(n.root);
    for (const k of ["tabs", "dropdowns", "groups", "pages", "anchors"]) if (n[k]) walk(n[k]);
  }
};
walk(j.navigation);
const files = [];
const scan = (d) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const f = path.join(d, e.name);
    if (e.isDirectory()) {
      if (e.name !== "snippets" && e.name !== "images") scan(f);
    } else if (f.endsWith(".mdx")) files.push(path.relative(root, f).replace(/\.mdx$/, ""));
  }
};
scan(root);
// External-link stub already left out of the nav on the base branch (duplicate of guides/migrations/pnpm-catalog).
const allowOrphan = new Set(["guides/external-links/pnpm-catalog"]);
const orphans = files.filter((f) => !seen.has(f) && !allowOrphan.has(f));
const dups = [...seen].filter(([, c]) => c > 1).map(([p]) => p);
const missing = [...seen.keys()].filter((p) => !files.includes(p));
console.log(
  JSON.stringify({ pages: files.length, inNav: seen.size, orphans, dups, missing }, null, 2),
);
process.exit(orphans.length || dups.length || missing.length ? 1 : 0);
