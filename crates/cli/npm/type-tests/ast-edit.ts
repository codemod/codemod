// `codemod/ast-edit`: templates and edit helpers make plain edits for
// `commitEdits`; nodes built with `root.builder` go wherever text does.
import { parse, type Edit } from "codemod/ast-grep";
import { code, ensureImport, insertAfter, remove, replace } from "codemod/ast-edit";

const sg = parse("javascript", "ReactDOM.render(<App />, el);");
const root = sg.root();
const call = root.find("ReactDOM.render($APP, $EL)")!;
const { name, edit } = ensureImport(root, { from: "react-dom/client", name: "createRoot" });
const edits: Edit[] = [replace(call, code(`${name}($EL).render($APP)`)), remove(call)];
if (edit) edits.push(edit);
root.commitEdits(edits);

const b = sg.builder;
const built = b.callExpression({ function: "f", arguments: b.arguments(["a"]) });
replace(call, built);
replace(call, code("await $X", { X: built }));
replace(call, [built, b.raw("g()")]);
insertAfter(call, built);
// @ts-expect-error: builders(lang) is gone; use root.builder.
import type { builders as gone } from "codemod/ast-edit";
export type Gone = typeof gone;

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
