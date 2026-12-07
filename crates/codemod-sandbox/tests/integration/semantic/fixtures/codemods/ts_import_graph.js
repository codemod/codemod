// The imports lookup across a Next.js app: CSS modules, route directories
// with brackets ([id], [...rest], [[...slug]]) and type-position import().
import { crawl, symbols } from "codemod:semantic";
import { equal, test } from "./spec.js";
export { run as default } from "./spec.js";

const rel = (node) => node.getRoot().filename().replace(/\\/g, "/").split("/app/").pop();

// Each edge as "target kind specifier | the site's text", sorted.
const edges = (lookup, root) =>
  (lookup.get(root) ?? [])
    .map(
      (e) => rel(e.node) + " " + e.kind + " " + e.specifier + " | " + e.site.text().split("\n")[0],
    )
    .sort();

test("imports of a page: a CSS module, a [id] route and a type import()", (root) => {
  const { imports } = symbols("typescript");
  equal(edges(imports, root.root()), [
    '[[...slug]]/page.tsx import ./[[...slug]]/page | import Page from "./[[...slug]]/page";',
    'globals.css import ./globals.css | import "./globals.css";',
    'types.ts type ./types | import("./types").Meta',
  ]);
});

test("a crawl of imports walks through CSS modules, bracket dirs and type imports", async (root) => {
  const { imports } = symbols("typescript");
  const reached = await crawl(imports, root.root());
  equal([...reached.keys()].map(rel).sort(), [
    "[...rest]/all.ts",
    "[[...slug]]/page.module.css",
    "[[...slug]]/page.tsx",
    "[id]/view.tsx",
    "config.ts",
    "globals.css",
    "layout.tsx",
    "types.ts",
  ]);
  const css = [...reached.keys()].find((n) => rel(n) === "globals.css");
  equal(imports.get(css), undefined, "a CSS module imports nothing");
});
