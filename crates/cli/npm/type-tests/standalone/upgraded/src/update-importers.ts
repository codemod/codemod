// A codemod 1.x transform that changes another file with `jssgTransform`:
// `codemod/compat` declares it, so the transform type-checks unchanged.
import { jssgTransform } from "codemod:ast-grep";
import type { SgRoot } from "codemod/ast-grep";

export default async function transform(root: SgRoot): Promise<string | null> {
  const updated: string | null = await jssgTransform(
    async (other) => other.root().text().replace("styles.less", "styles.css"),
    "src/index.ts",
    "typescript",
  );
  return updated === null ? null : root.root().text();
}
