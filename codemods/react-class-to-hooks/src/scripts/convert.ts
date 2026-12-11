import { type Edit, parse } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { type Analysis, type Bases, Skip, analyze, baseOf, updaterEntries } from "./analyze.ts";
import {
  type Change,
  type Node,
  dedent,
  deferred,
  identifiers,
  indent,
  indentOf,
  isPrimitive,
  leadingComments,
  line,
  named,
  thisMember,
} from "./ast.ts";
import {
  declaredNames,
  reactImports,
  removeStatement,
  updateImports,
  usesOutside,
} from "./imports.ts";

export type { Change };

/** Edits made so far; an outer edit takes in the edits inside it. */
class Edits {
  list: Edit[] = [];
  add(edit: Edit) {
    this.list.push(edit);
  }
  replace(node: Node, text: string) {
    this.add(node.replace(text));
  }
  inside(node: Node): Edit[] {
    const { start, end } = node.range();
    return this.list.filter((e) => e.startPos >= start.index && e.endPos <= end.index);
  }
  /** The node's text with the edits inside it. */
  text(node: Node, extra: Edit[] = []): string {
    return node.commitEdits([...this.inside(node), ...extra]);
  }
  /** Replace `node` with text built from its inner edits, which it takes in. */
  consume(node: Node, text: string) {
    const inner = new Set(this.inside(node));
    this.list = this.list.filter((e) => !inner.has(e));
    this.replace(node, text);
  }
}

const HOOKS = ["useState", "useRef", "useEffect", "useContext", "memo"] as const;
type Hook = (typeof HOOKS)[number];

/** `{ ... }` → its lines, without the braces, at the indentation they had. */
function blockInner(text: string, at: string): string {
  const inner = text.slice(1, -1);
  if (!inner.includes("\n")) return inner.trim() ? at + inner.trim() : "";
  return inner.replace(/^(?:[ \t]*\n)+/, "").replace(/(?:\n[ \t]*)+$/, "");
}

const wrapObject = (text: string) => (text.trimStart().startsWith("{") ? `(${text})` : text);

function commentText(comment: Node, unit: string): string {
  return unit + comment.text();
}

function trailingComment(member: Node): Node | null {
  let next = member.next();
  if (next && !next.isNamed() && next.text() === ";") next = next.next();
  return next?.kind() === "comment" && next.range().start.line === member.range().end.line
    ? next
    : null;
}

function generate(
  a: Analysis,
  edits: Edits,
  hooks: Record<string, string>,
  isTs: boolean,
): { text: string; hoisted: string | null } {
  const body = a.node.field("body")!;
  const members = named(body).filter((m) => m.kind() !== "comment");
  const unit = members[0] ? indentOf(members[0]) || "  " : "  ";
  const used = new Set<number>();
  const commentsOf = (member: Node | null): string[] => {
    if (!member) return [];
    const out: string[] = [];
    for (const c of leadingComments(member)) {
      if (used.has(c.id())) continue;
      used.add(c.id());
      out.push(commentText(c, unit));
    }
    return out;
  };
  const withTrailing = (member: Node, text: string): string => {
    const t = trailingComment(member);
    if (!t || used.has(t.id())) return text;
    used.add(t.id());
    return `${text} ${t.text()}`;
  };
  for (const s of a.statics) for (const c of s.comments) used.add(c.id());

  const sections: string[][] = [];
  // Comments in the constructor and next to members that have no place of their own.
  const top: string[] = [];
  sections.push(top);

  if (a.context)
    sections.push([`${unit}const context = ${hooks.useContext}(${edits.text(a.context)});`]);

  const stateLines: string[] = [];
  const stateField = members.find(
    (m) =>
      m.kind() !== "method_definition" &&
      (m.field("name") ?? m.field("property"))?.text() === "state",
  );
  stateLines.push(...commentsOf(stateField ?? null));
  for (const key of a.state) {
    const typeArg = isTs && key.type ? `<${key.type}>` : "";
    let init = "";
    if (key.init) {
      const text = edits.text(key.init);
      const lazy =
        ["call_expression", "new_expression"].includes(key.init.kind()) ||
        key.init
          .findAll({ rule: { any: [{ kind: "call_expression" }, { kind: "new_expression" }] } })
          .some((c) => !deferred(c, key.init!));
      init = lazy ? `() => ${wrapObject(text)}` : text;
    }
    const names = key.set ? `${key.key}, ${key.setter}` : key.key;
    stateLines.push(`${unit}const [${names}] = ${hooks.useState}${typeArg}(${init});`);
  }
  sections.push(stateLines);

  const refLines: string[] = [];
  for (const field of a.fields) {
    if (field.node) refLines.push(...commentsOf(field.node));
    let line: string;
    if (field.ref) {
      const typeArg = isTs && field.type ? field.type : "";
      line = `${unit}const ${field.name} = ${hooks.useRef}${typeArg}(null);`;
    } else {
      const init = field.init ? edits.text(field.init) : "";
      const typeArg =
        isTs && field.type
          ? `<${field.init || /\bundefined\b/.test(field.type) ? field.type : `${field.type} | undefined`}>`
          : "";
      line = `${unit}const ${field.name} = ${hooks.useRef}${typeArg}(${init || (typeArg ? "undefined" : "")});`;
    }
    refLines.push(field.node ? withTrailing(field.node, line) : line);
  }
  sections.push(refLines);

  for (const method of a.methods) {
    const lines = commentsOf(method.node);
    const nameNode = method.node.field("name") ?? method.node.field("property");
    const header: Edit = {
      startPos: method.node.range().start.index,
      endPos: nameNode!.range().end.index,
      insertedText: method.arrow
        ? `const ${method.name}`
        : `${method.node.children().some((c) => !c.isNamed() && c.text() === "async") ? "async " : ""}function ${method.name}`,
    };
    let text = edits.text(method.node, [header]);
    // Return types and parameter types stay; `public` and `private` go with the header.
    if (method.arrow) text += ";";
    lines.push(withTrailing(method.node, unit + text));
    sections.push(lines);
  }

  const effects: string[] = [];
  const mountInner = a.mount ? blockInner(edits.text(a.mount.field("body")!), unit + unit) : "";
  const unmountInner = a.unmount
    ? indent(blockInner(edits.text(a.unmount.field("body")!), unit + unit), unit)
    : "";
  const deps = a.updateDeps
    ? a.updateDeps
        .map((d) =>
          d.kind === "state" || a.propsMode === "pattern" ? d.key : `${a.propsName}.${d.key}`,
        )
        .join(", ")
    : "";
  const cleanup = !a.unmount
    ? ""
    : unmountInner
      ? `${unit}${unit}return () => {\n${unmountInner}\n${unit}${unit}};`
      : `${unit}${unit}return () => {};`;
  if (a.mount) effects.push(...commentsOf(a.mount));
  if (a.unmount) effects.push(...commentsOf(a.unmount));
  if (a.mount) {
    const together = a.unmount && !a.updateDeps;
    effects.push(
      `${unit}${hooks.useEffect}(() => {\n${mountInner}${together ? `\n${cleanup}` : ""}\n${unit}}, [${deps}]);`,
    );
  }
  if (a.unmount && (!a.mount || a.updateDeps))
    effects.push(`${unit}${hooks.useEffect}(() => {\n${cleanup}\n${unit}}, []);`);
  sections.push(effects);

  const renderLines = commentsOf(a.render);
  const renderInner = blockInner(edits.text(a.render.field("body")!), unit + unit);
  renderLines.push(dedent(renderInner, unit));
  sections.push(renderLines);

  // Whatever comments are left go first.
  for (const c of [
    ...a.constructorComments,
    ...named(body).filter((m) => m.kind() === "comment"),
  ]) {
    if (used.has(c.id())) continue;
    used.add(c.id());
    top.push(c.parent()?.id() === body.id() ? commentText(c, unit) : unit + c.text());
  }

  let param = "";
  if (a.propsMode === "pattern") {
    const seen = new Set<string>();
    const parts: string[] = [];
    for (const entry of a.pattern.entries) {
      const id = `${entry.key}:${entry.target}`;
      if (seen.has(id)) continue;
      seen.add(id);
      const fallbackNode = a.defaultEntries.get(entry.key);
      const fallback = fallbackNode
        ? isPrimitive(fallbackNode) && (a.defaults!.hoist || !a.defaults!.constName)
          ? fallbackNode.text()
          : `${a.defaults!.constName}.${entry.key}`
        : entry.fallback;
      const target = entry.target === entry.key ? entry.key : `${entry.key}: ${entry.target}`;
      parts.push(fallback ? `${target} = ${fallback}` : target);
    }
    if (a.pattern.rest) parts.push(a.pattern.rest);
    const oneLine = `{ ${parts.join(", ")} }`;
    // Keep the header near a typical print width; a formatter would break it the same way.
    param = !parts.length
      ? ""
      : `function ${a.name}${a.typeParameters}(${oneLine}) {`.length > 80
        ? `{\n${parts.map((p) => `${unit}${p}${p.startsWith("...") ? "" : ","}`).join("\n")}\n}`
        : oneLine;
  } else if (a.propsUsed)
    param = a.propsType && isTs ? `${a.propsName}: ${a.propsType}` : a.propsName;

  const bodyText = sections
    .filter((s) => s.some((l) => l.trim()))
    .map((s) => s.join("\n"))
    .join("\n\n");
  const fn = `function ${a.name}${a.typeParameters}(${param}) {\n${bodyText}\n}`;
  const statics = a.statics
    .map((s) =>
      [
        ...s.comments.map((c) => dedent(c.text(), unit)),
        `${a.name}.${s.key} = ${dedent(edits.text(s.value), unit)};`,
      ].join("\n"),
    )
    .join("\n");
  let text: string;
  if (a.pure) {
    const declaration = `const ${a.name} = ${hooks.memo}(${fn});`;
    if (a.exportPrefix === "export default ")
      text = [declaration, statics, `export default ${a.name};`].filter(Boolean).join("\n\n");
    else text = [a.exportPrefix + declaration, statics].filter(Boolean).join("\n\n");
  } else text = [a.exportPrefix + fn, statics].filter(Boolean).join("\n\n");
  const hoisted = a.defaults?.hoist
    ? `const ${a.defaults.constName} = ${dedent(a.defaults.node.text(), indentOf(a.defaults.node))};`
    : null;
  return { text, hoisted };
}

/** Rewrites `this.x` uses, `setState` calls and destructures inside the class. */
function rewriteInside(a: Analysis, edits: Edits) {
  const removedDeclarators = new Set(
    a.removedDestructures.flatMap((d) => named(d.declaration).map((c) => c.id())),
  );
  const fields = new Map(a.fields.map((f) => [f.name, f]));
  const methods = new Set(a.methods.map((m) => m.name));
  const stateNames = new Map(a.state.map((s) => [s.key, s]));
  for (const member of a.thisUses) {
    const prop = thisMember(member)!;
    const up = member.parent()!;
    if (removedDeclarators.has(up.id())) continue;
    if (prop === "props") {
      if (a.propsMode === "object") edits.replace(member, a.propsName);
      else edits.replace(up, up.field("property")!.text());
    } else if (prop === "state") edits.replace(up, up.field("property")!.text());
    else if (prop === "context") edits.replace(member, "context");
    else if (prop === "setState") continue;
    else if (methods.has(prop)) edits.replace(member, prop);
    else if (fields.get(prop)?.ref) edits.replace(member, prop);
    else edits.replace(member, `${prop}.current`);
  }
  // The constructor's parameter, in the state and field values kept from it.
  if (a.constructorProps && a.constructorNode) {
    const { start, end } = a.constructorNode.range();
    const keptValues = [...a.state.map((s) => s.init), ...a.fields.map((f) => f.init)].filter(
      (v): v is Node =>
        !!v && v.range().start.index >= start.index && v.range().end.index <= end.index,
    );
    for (const value of keptValues)
      for (const id of identifiers(value)) {
        if (id.text() !== a.constructorProps) continue;
        if (a.propsMode === "pattern") {
          const up = id.parent()!;
          edits.replace(up, up.field("property")!.text());
        } else if (id.kind() === "shorthand_property_identifier")
          edits.replace(id, `${id.text()}: ${a.propsName}`);
        else if (a.constructorProps !== a.propsName) edits.replace(id, a.propsName);
      }
  }
  // setState, innermost first.
  const calls = [...a.setStateCalls].sort((x, y) => x.text().length - y.text().length);
  for (const call of calls) {
    const arg = named(call.field("arguments"))[0]!;
    let inner = arg;
    while (inner.kind() === "parenthesized_expression") inner = named(inner)[0]!;
    const setters: string[] = [];
    if (inner.kind() === "object") {
      for (const part of named(inner)) {
        const key =
          part.kind() === "pair"
            ? part
                .field("key")!
                .text()
                .replace(/^["']|["']$/g, "")
            : part.text();
        const value = part.kind() === "pair" ? part.field("value")! : part;
        setters.push(`${stateNames.get(key)!.setter}(${edits.text(value)})`);
      }
    } else {
      const { entries } = updaterEntries(inner);
      for (const { key, value, reads } of entries) {
        // A name of its own, so it doesn't shadow the state variable.
        const prev = `prev${key.charAt(0).toUpperCase()}${key.slice(1)}`;
        const readEdits = reads.map((r) => r.replace(prev));
        const text = edits.text(value, readEdits);
        const fn = reads.length ? `(${prev}) => ${wrapObject(text)}` : `() => ${wrapObject(text)}`;
        setters.push(`${stateNames.get(key)!.setter}(${fn})`);
      }
    }
    const up = call.parent()!;
    if (setters.length === 1) edits.consume(call, setters[0]!);
    else if (up.kind() === "expression_statement" && named(up).length === 1) {
      const semi = up.text().trimEnd().endsWith(";") ? ";" : "";
      edits.consume(up, setters.map((s) => s + semi).join(`\n${indentOf(up)}`));
    } else if (up.kind() === "arrow_function" && up.field("body")?.id() === call.id())
      edits.consume(call, `{ ${setters.map((s) => `${s};`).join(" ")} }`);
    else edits.consume(call, `(${setters.join(", ")})`);
  }
  // Destructures of this.state and this.props, whose names now come from the component.
  for (const { declaration, aliases } of a.removedDestructures) {
    if (aliases.length) {
      const keyword = declaration.children()[0]!.text();
      edits.replace(
        declaration,
        aliases
          .map(([local, key]) => `${keyword} ${local} = ${key};`)
          .join(`\n${indentOf(declaration)}`),
      );
    } else edits.add(removeStatement(declaration));
  }
}

function bases(imports: ReturnType<typeof reactImports>): Bases {
  const component = new Set<string>();
  const pure = new Set<string>();
  const c = imports.local("Component");
  const p = imports.local("PureComponent");
  if (c) component.add(c);
  if (p) pure.add(p);
  return { component, pure, namespace: imports.namespace };
}

/** Module-level `const NAME = { ... }`. */
function moduleObjects(root: Node): Map<string, Node> {
  const result = new Map<string, Node>();
  for (const statement of named(root)) {
    const declaration =
      statement.kind() === "export_statement" ? statement.field("declaration") : statement;
    if (
      declaration?.kind() !== "lexical_declaration" ||
      !declaration.children().some((c) => c.text() === "const")
    )
      continue;
    for (const declarator of named(declaration)) {
      const value = declarator.field("value");
      if (declarator.field("name")?.kind() === "identifier" && value?.kind() === "object")
        result.set(declarator.field("name")!.text(), value);
    }
  }
  return result;
}

/** Hooks a converted class needs. */
function hooksOf(a: Analysis): Hook[] {
  const needed: Hook[] = [];
  if (a.state.length) needed.push("useState");
  if (a.fields.length) needed.push("useRef");
  if (a.mount || a.unmount) needed.push("useEffect");
  if (a.context) needed.push("useContext");
  if (a.pure) needed.push("memo");
  return needed;
}

export function convert(file: WorkflowFile, refTargets: readonly string[] = []): Change[] {
  const root = parse<TSX>(file).root();
  const imports = reactImports(root);
  if (!imports.bindings.length) return [];
  const isTs = /\.[cm]?tsx?$/.test(file.path);
  const declared = declaredNames(root);
  const ctxBase = {
    root,
    bases: bases(imports),
    createRef: [
      imports.local("createRef"),
      imports.namespace && `${imports.namespace}.createRef`,
    ].filter((n): n is string => !!n),
    isTs,
    moduleObjects: moduleObjects(root),
    declared,
  };
  const changes: Change[] = [];
  const converted: Analysis[] = [];
  for (const node of root.findAll({
    rule: { any: [{ kind: "class_declaration" }, { kind: "class" }] },
  })) {
    const base = baseOf(node, ctxBase.bases);
    if (!base) continue;
    const isComponent = base === "component" || base === "pure";
    if (!isComponent) {
      const hasRender = named(node.field("body")).some(
        (m) => m.kind() === "method_definition" && m.field("name")?.text() === "render",
      );
      if (hasRender)
        changes.push({ rule: "class component", line: line(node), skipped: "extends-other-class" });
      continue;
    }
    if (node.kind() === "class") {
      changes.push({ rule: "class component", line: line(node), skipped: "class-expression" });
      continue;
    }
    try {
      const name = node.field("name")?.text() ?? "";
      const a = analyze(node, { ...ctxBase, hasRefFromParent: refTargets.includes(name) });
      converted.push(a);
    } catch (error) {
      if (!(error instanceof Skip)) throw error;
      changes.push({ rule: "class component", line: line(node), skipped: error.message });
    }
  }
  if (!converted.length) return changes;

  const needed = new Set(converted.flatMap(hooksOf));
  for (const hook of needed) {
    if (!imports.local(hook) && declared.has(hook) && !imports.namespace) {
      for (const a of converted)
        changes.push({
          rule: "class component",
          line: line(a.node),
          skipped: `name-taken:${hook}`,
        });
      return changes;
    }
  }
  const specs = imports.bindings.flatMap((b) => b.names.map((n) => n.node));
  const drop = ["Component", "PureComponent", "createRef"].filter((name) => {
    const local = imports.local(name);
    return local && usesOutside(root, local, [...converted.map((a) => a.outer), ...specs]) === 0;
  });
  const update = updateImports(imports, [...needed], drop);
  if (!update) {
    for (const a of converted)
      changes.push({
        rule: "class component",
        line: line(a.node),
        skipped: "no-react-import-to-extend",
      });
    return changes;
  }

  const fileEdits: Edit[] = [...update.edits];
  for (const a of converted) {
    const edits = new Edits();
    rewriteInside(a, edits);
    const { text, hoisted } = generate(a, edits, update.names, isTs);
    let replacement = text;
    const fromOutside = a.consumedStatements.find((s) => s.text().includes(".defaultProps"));
    if (hoisted && !fromOutside) replacement = `${hoisted}\n\n${text}`;
    fileEdits.push(a.outer.replace(replacement));
    for (const statement of a.consumedStatements) {
      if (hoisted && statement === fromOutside) fileEdits.push(statement.replace(hoisted));
      else fileEdits.push(removeStatement(statement));
    }
    changes.push({ rule: "class component", line: line(a.node) });
    for (const check of a.checks)
      changes.push({ rule: "class component", line: line(a.node), check });
  }
  const output = root.commitEdits(fileEdits);
  try {
    file.write(output);
  } catch {
    return [
      ...changes.filter((c) => c.skipped),
      ...converted.map((a) => ({
        rule: "class component",
        line: line(a.node),
        skipped: "output-did-not-parse",
      })),
    ];
  }
  return changes;
}

const convertFile: FileCallback<Change[]> = (file) => convert(file);

export default convertFile;
