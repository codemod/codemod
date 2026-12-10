// Marks the codemod packages of the target that need the 2.1 engine once
// Codemod 2.3 runs unmarked packages on the latest one: each such package
// gets `engine: "2.1"` in its codemod.yaml, with a comment naming why.
// Packages that already name an engine are left as they are.
//
// Params:
//   lean: "pin" (default) | "latest". How findings that can't be decided
//         from source count: "pin" keeps the package on 2.1, which costs
//         only the newer engine's behavior if wrong; "latest" leaves it
//         unmarked, which fails its runs if wrong.
import { forEachFile, step } from "codemod/workflow";
import { files } from "codemod/files";
import {
  analyzePackage,
  dirname,
  withEngine21,
  type Lean,
  type Target,
  type Verdict,
} from "./detect.ts";

interface Params {
  lean?: Lean;
}

const SKIPPED = ["**/node_modules/**", "**/target/**", "**/dist/**", "**/.*/**"];

export default async function main({ params }: { params: Params }) {
  const lean: Lean = params.lean === "latest" ? "latest" : "pin";
  const { outputs } = await step(
    "Decide each package's engine",
    forEachFile({ include: ["codemod.yaml", "**/codemod.yaml"], exclude: SKIPPED }, (file) => {
      const target: Target = {
        read: (path) => {
          try {
            return files.read(path);
          } catch {
            return undefined;
          }
        },
        list: (glob) => files.list(glob),
      };
      const verdict = analyzePackage(dirname(file.path), file.text, target, lean);
      if (verdict.declared === null && verdict.needsEngine21) {
        file.write(withEngine21(file.text, verdict));
      }
      return verdict;
    }),
  );
  return { lean, packages: outputs as Verdict[] };
}
