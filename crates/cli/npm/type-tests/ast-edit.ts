// `codemod/ast-edit`: builders are typed from each grammar, and everything
// makes plain edits for `commitEdits`.
import { parse, type Edit } from "codemod/ast-grep";
import { builders, code, ensureImport, remove, replace } from "codemod/ast-edit";

const root = parse("javascript", "ReactDOM.render(<App />, el);").root();
const call = root.find("ReactDOM.render($APP, $EL)")!;
const { name, edit } = ensureImport(root, { from: "react-dom/client", name: "createRoot" });
const edits: Edit[] = [replace(call, code(`${name}($EL).render($APP)`)), remove(call)];
if (edit) edits.push(edit);
root.commitEdits(edits);

const b = builders("javascript");
replace(
  call,
  b.call_expression({ function: "f", arguments: b.arguments({ children: ["a", call] }) }),
);
// @ts-expect-error: a call needs its function.
b.call_expression({ arguments: "()" });
// @ts-expect-error: JavaScript has no such node.
b.match_arm({});
// A language loaded at runtime gets untyped builders.
builders("my-dsl").anything?.({ x: "y" });

// `commitChanges()` takes edits in any file and whole-file changes.
import { commitChanges } from "codemod/workflow";
import { createFile, deleteFile, moveFile } from "codemod/files";
commitChanges([edits[0]!, createFile("a.ts", "x"), moveFile("b.ts", "c.ts"), deleteFile("d.ts")]);
// The file changes moved to `codemod/files`; `codemod/ast-edit` only edits.
// @ts-expect-error: createFile is in codemod/files.
import type { createFile as fromAstEdit } from "codemod/ast-edit";
// @ts-expect-error: the void createFile(path, text) was removed from codemod/workflow.
import type { createFile as fromWorkflow } from "codemod/workflow";
export type Moved = [typeof fromAstEdit, typeof fromWorkflow];
commitChanges(edits, { overlaps: "first-wins", check: false });
// @ts-expect-error: overlaps is "error" or "first-wins".
commitChanges(edits, { overlaps: "last-wins" });
// @ts-expect-error: commit takes edits and file changes, not text.
commitChanges(["const a = 1;"]);
