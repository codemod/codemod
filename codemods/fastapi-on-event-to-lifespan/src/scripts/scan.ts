import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback } from "codemod/workflow";
import { bindings, imports, registrationAttributes, type Import, type Node } from "./names.ts";
import type { ForeignRegistration, ScannedFile } from "./project.ts";

const joinModule = (module: string, name: string) =>
  module.endsWith(".") ? module + name : `${module}.${name}`;

/** The module and name an imported receiver comes from: `app` after `from m import app`, or `m.app`. */
export function importedReceiver(
  object: Node,
  imported: readonly Import[],
): { module: string; name: string } | undefined {
  if (object.kind() === "identifier") {
    const b = imported.find((i) => i.local === object.text() && i.name !== null);
    return b ? { module: b.module, name: b.name! } : undefined;
  }
  if (object.kind() !== "attribute") return undefined;
  const name = object.field("attribute")?.text();
  const base = object.field("object")?.text() ?? "";
  const head = base.split(".")[0]!;
  const b = imported.find((i) => i.local === head);
  if (!name || !b) return undefined;
  const tail = base.slice(head.length);
  if (b.name !== null) return { module: joinModule(b.module, b.name) + tail, name };
  const target = b.local === b.module.split(".")[0] ? b.local : b.module;
  return { module: target + tail, name };
}

/** Module-level apps, and handlers registered on objects imported from other modules. */
const scan: FileCallback<ScannedFile> = (file) => {
  if (!/\bFastAPI\b|\bStarlette\b|on_event|add_event_handler/.test(file.text)) return;
  const root = parse<Python>(file).root();
  const imported = imports(root);
  const local = bindings(root, imported);
  const apps = local.filter((b) => b.kind === "app" && b.scope === null).map((b) => b.name);
  const foreign: ForeignRegistration[] = [];
  for (const { object } of registrationAttributes(root)) {
    if (local.some((b) => b.name === object.text())) continue;
    const source = importedReceiver(object, imported);
    if (source) foreign.push({ ...source, line: object.range().start.line + 1 });
  }
  if (!apps.length && !foreign.length) return;
  return { path: file.path, apps, foreign };
};

export default scan;
