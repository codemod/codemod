// Reads one class component and decides whether every part of it has a hooks equivalent.
// Anything that doesn't throws `Skip` with the reason, and the class is left as it is.
import {
  type Node,
  FUNCTIONS,
  deferred,
  findKind,
  hasModifier,
  identifiers,
  isPrimitive,
  leadingComments,
  named,
  sameThis,
  thisMember,
  unquote,
} from "./ast.ts";

export class Skip extends Error {}

const skip = (reason: string): never => {
  throw new Skip(reason);
};

const UNSUPPORTED = new Map(
  Object.entries({
    shouldComponentUpdate: "shouldComponentUpdate",
    getSnapshotBeforeUpdate: "getSnapshotBeforeUpdate",
    getDerivedStateFromProps: "getDerivedStateFromProps",
    componentDidCatch: "error-boundary",
    getDerivedStateFromError: "error-boundary",
    getChildContext: "legacy-context",
    childContextTypes: "legacy-context",
    contextTypes: "legacy-context",
  }),
);
const LEGACY = new Set(["componentWillMount", "componentWillReceiveProps", "componentWillUpdate"]);

export interface Method {
  name: string;
  node: Node;
  /** `handle = () => {}` rather than `handle() {}`. */
  arrow: boolean;
}

export interface Field {
  name: string;
  /** The class field, if there is one. */
  node: Node | null;
  init: Node | null;
  type: string | null;
  /** `createRef()`: `this.x` is the ref object itself. */
  ref: boolean;
}

export interface StateKey {
  key: string;
  init: Node | null;
  /** A setter name that doesn't clash with anything in the class. */
  setter: string;
  /** Whether a `setState` call sets it. */
  set: boolean;
  type: string | null;
}

/** One `{ a, b: c = 1 } = this.props` entry, or a `this.props.a` read. */
export interface PropEntry {
  key: string;
  /** The local name, or a nested pattern. */
  target: string;
  fallback: string | null;
  /** Names the entry declares. */
  locals: string[];
}

export interface Analysis {
  name: string;
  node: Node;
  /** The class, or the `export` statement around it. */
  outer: Node;
  exportPrefix: string;
  pure: boolean;
  typeParameters: string;
  propsType: string | null;
  stateType: Node | null;
  methods: Method[];
  fields: Field[];
  state: StateKey[];
  context: Node | null;
  /** `object`: a `props` parameter. `pattern`: the props destructured in the parameter. */
  propsMode: "object" | "pattern";
  propsName: string;
  propsUsed: boolean;
  /** Constructor parameter, renamed to `propsName`. */
  constructorProps: string | null;
  pattern: { entries: PropEntry[]; rest: string | null };
  defaults: { node: Node; constName: string; hoist: boolean } | null;
  defaultEntries: Map<string, Node>;
  /** Statements outside the class that it replaces (`X.defaultProps = ...`). */
  consumedStatements: Node[];
  statics: { key: string; value: Node; comments: Node[] }[];
  render: Node;
  mount: Node | null;
  unmount: Node | null;
  updateDeps: { kind: "props" | "state"; key: string }[] | null;
  /** Declarations removed because their names now come from the component scope. */
  removedDestructures: { declaration: Node; member: Node; aliases: [string, string][] }[];
  setStateCalls: Node[];
  thisUses: Node[];
  constructorNode: Node | null;
  constructorComments: Node[];
  checks: string[];
  /** Names the component scope declares. */
  scopeNames: Set<string>;
}

const memberName = (member: Node): Node | null => member.field("name") ?? member.field("property");

/** The value a class field is set to. */
const fieldValue = (member: Node): Node | null => member.field("value");

function heritage(node: Node): { base: Node | null; typeArgs: Node | null } {
  const clause = node.children().find((c) => c.kind() === "class_heritage");
  if (!clause) return { base: null, typeArgs: null };
  const ext = clause.children().find((c) => c.kind() === "extends_clause");
  if (ext) {
    const parts = named(ext);
    return {
      base: parts.find((p) => p.kind() !== "type_arguments") ?? null,
      typeArgs: parts.find((p) => p.kind() === "type_arguments") ?? null,
    };
  }
  if (clause.children().some((c) => c.kind() === "implements_clause") && !named(clause)[0])
    return { base: null, typeArgs: null };
  return { base: named(clause)[0] ?? null, typeArgs: null };
}

export interface Bases {
  component: Set<string>;
  pure: Set<string>;
  namespace: string | null;
}

/** "component", "pure", "other" for a class that extends something else, or null. */
export function baseOf(node: Node, bases: Bases): "component" | "pure" | "other" | null {
  const { base } = heritage(node);
  if (!base) return null;
  const text = base.text();
  if (bases.component.has(text)) return "component";
  if (bases.pure.has(text)) return "pure";
  if (bases.namespace) {
    if (text === `${bases.namespace}.Component`) return "component";
    if (text === `${bases.namespace}.PureComponent`) return "pure";
  }
  return "other";
}

const isCall = (node: Node | null, names: string[]): boolean => {
  if (!node || node.kind() !== "call_expression") return false;
  const fn = node.field("function")?.text();
  return !!fn && names.includes(fn);
};

/** A field or `this.x =` value that can be evaluated on every render without side effects. */
function sideEffectFree(node: Node): boolean {
  const kind = node.kind();
  if (isPrimitive(node) || kind === "identifier" || kind === "arrow_function") return true;
  if (kind === "member_expression") return sideEffectFree(node.field("object")!);
  if (kind === "array" || kind === "object")
    return named(node).every((c) =>
      c.kind() === "pair"
        ? sideEffectFree(c.field("value")!)
        : c.kind() !== "spread_element" && sideEffectFree(c),
    );
  if (kind === "new_expression")
    return (
      ["Map", "Set", "WeakMap", "WeakSet"].includes(node.field("constructor")?.text() ?? "") &&
      named(node.field("arguments")).length === 0
    );
  if (kind === "parenthesized_expression") return named(node).every(sideEffectFree);
  if (kind === "as_expression" || kind === "satisfies_expression")
    return sideEffectFree(named(node)[0]!);
  return false;
}

const stripParens = (node: Node): Node => {
  let n = node;
  while (n.kind() === "parenthesized_expression" && named(n).length === 1) n = named(n)[0]!;
  return n;
};

/** `{ a: 1, b }` → key and value node, or null when a key isn't a plain name. */
function objectEntries(object: Node): { key: string; value: Node; node: Node }[] | null {
  const entries: { key: string; value: Node; node: Node }[] = [];
  for (const part of named(object)) {
    if (part.kind() === "pair") {
      const key = part.field("key")!;
      const name = key.kind() === "property_identifier" ? key.text() : unquote(key);
      if (!name || !/^[A-Za-z_$][\w$]*$/.test(name)) return null;
      entries.push({ key: name, value: part.field("value")!, node: part });
    } else if (part.kind() === "shorthand_property_identifier") {
      entries.push({ key: part.text(), value: part, node: part });
    } else return null;
  }
  return entries;
}

const capitalize = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

export interface Context {
  root: Node;
  bases: Bases;
  createRef: string[];
  /** Components that a parent gives a `ref`, so they need an instance. */
  hasRefFromParent: boolean;
  isTs: boolean;
  /** Module-level `const NAME = {...}`, for `X.defaultProps = NAME`. */
  moduleObjects: Map<string, Node>;
  declared: Set<string>;
}

export function analyze(node: Node, ctx: Context): Analysis {
  const parent = node.parent()!;
  const outer = parent.kind() === "export_statement" ? parent : node;
  if (outer.parent()?.kind() !== "program") skip("nested-class");
  if (
    node.children().some((c) => c.kind() === "decorator") ||
    outer.children().some((c) => c.kind() === "decorator")
  )
    skip("decorators");
  const nameNode = node.field("name");
  if (!nameNode) skip("anonymous-class");
  const name = nameNode!.text();
  if (ctx.hasRefFromParent) skip("parent-holds-a-ref");
  const pure = baseOf(node, ctx.bases) === "pure";
  const exportPrefix =
    outer === node
      ? ""
      : outer.children().some((c) => c.text() === "default")
        ? "export default "
        : "export ";

  const typeParamsNode = node.field("type_parameters");
  const typeParameters = typeParamsNode?.text() ?? "";
  if (typeParameters && pure) skip("generic-PureComponent");
  const { typeArgs } = heritage(node);
  const [propsTypeNode, stateTypeNode] = named(typeArgs);
  const checks: string[] = [];

  // Members.
  const body = node.field("body")!;
  const methods: Method[] = [];
  const fieldsByName = new Map<string, Field>();
  const statics: Analysis["statics"] = [];
  let render: Node | null = null;
  let mount: Node | null = null;
  let unmount: Node | null = null;
  let update: Node | null = null;
  let constructorNode: Node | null = null;
  let stateInit: Node | null = null;
  let stateField: Node | null = null;
  let defaultsNode: Node | null = null;
  let contextNode: Node | null = null;
  for (const member of named(body)) {
    const kind = member.kind();
    if (kind === "comment") continue;
    if (kind === "class_static_block") skip("static-block");
    if (
      kind === "method_signature" ||
      kind === "abstract_method_signature" ||
      kind === "index_signature"
    )
      skip(`unsupported-member:${kind}`);
    if (
      kind !== "method_definition" &&
      kind !== "field_definition" &&
      kind !== "public_field_definition"
    )
      skip(`unsupported-member:${kind}`);
    const nameN = memberName(member);
    if (!nameN || nameN.kind() !== "property_identifier")
      skip(
        nameN?.kind() === "private_property_identifier" ? "private-member" : "computed-member-name",
      );
    const key = nameN!.text();
    const isStatic = hasModifier(member, "static");
    if (UNSUPPORTED.has(key)) skip(UNSUPPORTED.get(key)!);
    if (LEGACY.has(key) || LEGACY.has(key.replace(/^UNSAFE_/, ""))) skip(`legacy-lifecycle:${key}`);
    if (member.children().some((c) => c.kind() === "decorator")) skip("decorators");
    if (isStatic) {
      const value = fieldValue(member);
      if (kind === "method_definition" || !value) skip(`static-member:${key}`);
      if (key === "propTypes" || key === "displayName")
        statics.push({ key, value: value!, comments: leadingComments(member) });
      else if (key === "defaultProps") defaultsNode = value;
      else if (key === "contextType") contextNode = value;
      else skip(`static-member:${key}`);
      continue;
    }
    if (kind === "method_definition") {
      if (["get", "set"].some((w) => hasModifier(member, w))) skip(`accessor:${key}`);
      if (hasModifier(member, "*")) skip(`generator:${key}`);
      if (key === "constructor") constructorNode = member;
      else if (key === "render") render = member;
      else if (key === "componentDidMount") mount = member;
      else if (key === "componentWillUnmount") unmount = member;
      else if (key === "componentDidUpdate") update = member;
      else if (key === "forceUpdate" || key === "setState") skip(`overrides-${key}`);
      else methods.push({ name: key, node: member, arrow: false });
      continue;
    }
    // A field.
    if (
      member.children().some((c) => !c.isNamed() && (c.text() === "!" || c.text() === "?")) &&
      fieldValue(member)
    )
      skip(`unusual-field:${key}`);
    if (member.children().some((c) => !c.isNamed() && c.text() === "declare")) {
      if (key === "context" || key === "props" || key === "state") continue;
      skip(`declared-field:${key}`);
    }
    const value = fieldValue(member);
    const type = member.field("type");
    if (key === "state") {
      if (!value || stripParens(value).kind() !== "object") skip("state-not-an-object");
      stateField = member;
      stateInit = stripParens(value!);
      continue;
    }
    if (key === "props" || key === "context" || key === "refs") skip(`field-named-${key}`);
    if (value && stripParens(value).kind() === "arrow_function") {
      methods.push({ name: key, node: member, arrow: true });
      continue;
    }
    if (value && ["function_expression", "function"].includes(value.kind()))
      skip(`function-field:${key}`);
    const typeText = type ? type.text().replace(/^:\s*/, "") : null;
    if (value && isCall(value, ctx.createRef)) {
      fieldsByName.set(key, { name: key, node: member, init: value, type: typeText, ref: true });
      continue;
    }
    if (value && !sideEffectFree(value)) skip(`field-initializer:${key}`);
    fieldsByName.set(key, { name: key, node: member, init: value, type: typeText, ref: false });
  }
  if (!render) skip("no-render");

  // Constructor.
  let constructorProps: string | null = null;
  const constructorComments: Node[] = [];
  const binds = new Set<string>();
  if (constructorNode) {
    const params = named(constructorNode.field("parameters"));
    if (params.length > 2) skip("constructor-params");
    const first = params[0];
    if (first) {
      const id = first.kind() === "required_parameter" ? first.field("pattern") : first;
      if (id?.kind() !== "identifier") skip("constructor-params");
      constructorProps = id!.text();
    }
    if (params[1]) skip("constructor-context-param");
    for (const statement of named(constructorNode.field("body"))) {
      if (statement.kind() === "comment") {
        constructorComments.push(statement);
        continue;
      }
      const expr = statement.kind() === "expression_statement" ? named(statement)[0] : null;
      if (!expr) skip("constructor-statement");
      if (expr!.kind() === "call_expression" && expr!.field("function")?.kind() === "super")
        continue;
      if (expr!.kind() !== "assignment_expression") skip("constructor-statement");
      const left = expr!.field("left")!;
      const right = stripParens(expr!.field("right")!);
      const target = thisMember(left);
      if (!target) skip("constructor-statement");
      if (target === "state") {
        if (stateInit || right.kind() !== "object") skip("constructor-state");
        stateInit = right;
        continue;
      }
      // this.handle = this.handle.bind(this)
      if (
        right.kind() === "call_expression" &&
        thisMember(right.field("function")?.field("object")) === target &&
        right.field("function")?.field("property")?.text() === "bind" &&
        named(right.field("arguments"))
          .map((a) => a.kind())
          .join() === "this"
      ) {
        binds.add(target!);
        continue;
      }
      if (fieldsByName.get(target!)?.init) skip(`field-set-twice:${target}`);
      const ref = isCall(right, ctx.createRef);
      if (!ref && !sideEffectFree(right)) skip(`constructor-statement:${target}`);
      const existing = fieldsByName.get(target!);
      fieldsByName.set(target!, {
        name: target!,
        node: existing?.node ?? null,
        init: right,
        type: existing?.type ?? null,
        ref,
      });
    }
    for (const bound of binds)
      if (!methods.some((m) => m.name === bound && !m.arrow))
        skip(`bind-of-unknown-method:${bound}`);
  }
  if (stateField && constructorNode && stateInit !== stripParens(fieldValue(stateField)!))
    skip("state-initialized-twice");

  // Statements after the class that belong to it.
  const consumedStatements: Node[] = [];
  const program = outer.parent()!;
  const classRange = outer.range();
  for (const statement of named(program)) {
    if (statement.range().start.index < classRange.end.index) continue;
    const expr = statement.kind() === "expression_statement" ? named(statement)[0] : null;
    if (expr?.kind() !== "assignment_expression") continue;
    const left = expr.field("left")!;
    if (left.kind() !== "member_expression" || left.field("object")?.text() !== name) continue;
    const key = left.field("property")?.text();
    if (key === "defaultProps") {
      if (defaultsNode) skip("defaultProps-set-twice");
      defaultsNode = expr.field("right");
      consumedStatements.push(statement);
    } else if (key === "contextType") {
      contextNode = expr.field("right");
      consumedStatements.push(statement);
    } else if (key && UNSUPPORTED.has(key)) skip(UNSUPPORTED.get(key)!);
  }

  // How the rest of the file uses the class.
  for (const ref of [
    ...findKind(ctx.root, "identifier"),
    ...findKind(ctx.root, "type_identifier"),
  ]) {
    if (ref.text() !== name || ref.id() === nameNode!.id()) continue;
    if (
      ref.range().start.index >= classRange.start.index &&
      ref.range().end.index <= classRange.end.index
    ) {
      // Inside the class, only `X.static` reads make sense.
      if (ref.parent()?.kind() !== "member_expression") skip("class-refers-to-itself");
      continue;
    }
    const up = ref.parent()!;
    if (ref.kind() === "type_identifier") skip("class-used-as-type");
    if (up.kind() === "member_expression" && up.field("object")?.id() === ref.id()) {
      const key = up.field("property")?.text() ?? "";
      const assigned =
        up.parent()?.kind() === "assignment_expression" &&
        up.parent()!.field("left")?.id() === up.id();
      if (key === "prototype") skip("prototype-use");
      if (!assigned && (key === "defaultProps" || key === "contextType")) skip(`reads-${key}`);
      continue;
    }
    if (up.kind() === "new_expression") skip("constructed-with-new");
    if (up.kind() === "binary_expression" && up.children().some((c) => c.text() === "instanceof"))
      skip("instanceof");
    if (up.kind() === "class_heritage" || up.kind() === "extends_clause") skip("class-is-extended");
    if (up.kind() === "arguments") {
      const callee = up.parent()?.field("function")?.text() ?? "a function";
      checks.push(`wrapped-by:${callee.replace(/\(.*$/s, "")}`);
    }
  }

  const within = (n: Node, r: Node) =>
    r.range().start.index <= n.range().start.index && n.range().end.index <= r.range().end.index;

  // Every `this` in the class.
  const thisUses: Node[] = [];
  const setStateCalls: Node[] = [];
  const propsReads: Node[] = [];
  const propsDestructures: Node[] = [];
  const stateReads = new Map<string, Node[]>();
  const stateDestructures: Node[] = [];
  const contextReads: Node[] = [];
  const methodRefs = new Map<string, Node[]>();
  const fieldWrites = new Map<string, Node[]>();
  const fieldNames = new Set(fieldsByName.keys());
  const methodNames = new Set(methods.map((m) => m.name));
  const ownerOf = (n: Node): Node => n.ancestors().find((a) => a.parent()?.id() === body.id())!;
  const insideConstructor = (n: Node) =>
    !!constructorNode &&
    constructorNode.range().start.index <= n.range().start.index &&
    n.range().end.index <= constructorNode.range().end.index;
  const keptConstructorValues = [
    ...(stateInit && constructorNode && insideConstructor(stateInit) ? [stateInit] : []),
    ...[...fieldsByName.values()]
      .map((f) => f.init)
      .filter((v): v is Node => !!v && insideConstructor(v)),
  ];
  const inKeptConstructorValue = (n: Node) =>
    keptConstructorValues.some(
      (v) =>
        v.range().start.index <= n.range().start.index &&
        n.range().end.index <= v.range().end.index,
    );

  // `this.x = ...` anywhere makes x an instance field.
  for (const self of body.findAll({ rule: { kind: "this" } })) {
    const member = self.parent()!;
    const prop = thisMember(member);
    const up = member.parent();
    if (!prop || !up || !sameThis(self, ownerOf(self))) continue;
    const written =
      (["assignment_expression", "augmented_assignment_expression"].includes(up.kind()) &&
        up.field("left")?.id() === member.id()) ||
      up.kind() === "update_expression";
    if (
      written &&
      !["props", "state", "context", "setState", "forceUpdate", "refs"].includes(prop) &&
      !methodNames.has(prop) &&
      ownerOf(self).id() !== constructorNode?.id()
    )
      fieldNames.add(prop);
  }
  for (const sup of body.findAll({ rule: { kind: "super" } }))
    if (ownerOf(sup).id() !== constructorNode?.id()) skip("super-use");

  for (const self of body.findAll({ rule: { kind: "this" } })) {
    const owner = ownerOf(self);
    if (!sameThis(self, owner)) continue;
    if (owner.id() === constructorNode?.id() && !inKeptConstructorValue(self)) continue;
    if (hasModifier(owner, "static")) skip("this-in-static");
    const member = self.parent()!;
    const prop = thisMember(member);
    if (!prop) skip("this-passed-elsewhere");
    thisUses.push(member);
    const up = member.parent()!;
    const assigned =
      ["assignment_expression", "augmented_assignment_expression"].includes(up.kind()) &&
      up.field("left")?.id() === member.id();
    const updated = up.kind() === "update_expression";
    if (prop === "props") {
      if (assigned || updated) skip("props-assigned");
      if (up.kind() === "member_expression" && up.field("object")?.id() === member.id())
        propsReads.push(up);
      else if (
        up.kind() === "variable_declarator" &&
        up.field("value")?.id() === member.id() &&
        up.field("name")?.kind() === "object_pattern"
      )
        propsDestructures.push(up);
      else propsReads.push(member);
    } else if (prop === "state") {
      if (assigned || updated) skip("state-assigned");
      if (up.kind() === "member_expression" && up.field("object")?.id() === member.id()) {
        const key = up.field("property")!.text();
        const upUp = up.parent()!;
        if (
          (["assignment_expression", "augmented_assignment_expression"].includes(upUp.kind()) &&
            upUp.field("left")?.id() === up.id()) ||
          upUp.kind() === "update_expression"
        )
          skip("state-mutated");
        stateReads.set(key, [...(stateReads.get(key) ?? []), up]);
      } else if (
        up.kind() === "variable_declarator" &&
        up.field("value")?.id() === member.id() &&
        up.field("name")?.kind() === "object_pattern"
      )
        stateDestructures.push(up);
      else skip("state-used-whole");
    } else if (prop === "setState") {
      if (up.kind() !== "call_expression" || up.field("function")?.id() !== member.id())
        skip("setState-passed-elsewhere");
      setStateCalls.push(up);
    } else if (prop === "forceUpdate") skip("forceUpdate");
    else if (prop === "context") {
      if (!contextNode) skip("legacy-context");
      if (assigned) skip("context-assigned");
      contextReads.push(member);
    } else if (prop === "refs") skip("string-refs");
    else if (methodNames.has(prop!)) {
      if (assigned || updated) skip(`method-reassigned:${prop}`);
      methodRefs.set(prop!, [...(methodRefs.get(prop!) ?? []), member]);
    } else if (fieldNames.has(prop!)) {
      if (assigned || updated) {
        fieldWrites.set(prop!, [...(fieldWrites.get(prop!) ?? []), member]);
        if (!fieldsByName.has(prop!))
          fieldsByName.set(prop!, { name: prop!, node: null, init: null, type: null, ref: false });
        if (owner.id() === render!.id() && !deferred(member, owner))
          skip(`field-written-in-render:${prop}`);
      }
      if (!fieldsByName.has(prop!))
        fieldsByName.set(prop!, { name: prop!, node: null, init: null, type: null, ref: false });
    } else skip(`unknown-member:${prop}`);
  }
  for (const [key, writes] of fieldWrites) {
    const field = fieldsByName.get(key)!;
    if (field.ref) skip(`ref-reassigned:${key}`);
    if (writes.length && field.init && field.init.kind() === "arrow_function")
      skip(`method-reassigned:${key}`);
  }
  for (const method of methods)
    if (!methodRefs.get(method.name)?.length) skip(`method-not-used-inside:${method.name}`);
  for (const [key, field] of fieldsByName) {
    if (!field.init) continue;
    for (const inner of field.init.findAll({ rule: { kind: "this" } }))
      if (thisMember(inner.parent()) !== "props") skip(`field-initializer:${key}`);
  }

  // State.
  const stateKeys = new Map<string, StateKey>();
  const taken = new Set<string>([...methodNames, ...fieldNames]);
  const addKey = (key: string, init: Node | null, set = false) => {
    const existing = stateKeys.get(key);
    if (existing) {
      if (init) existing.init = init;
      existing.set ||= set;
      return;
    }
    stateKeys.set(key, { key, init, setter: "", type: null, set });
  };
  if (stateInit) {
    const entries = objectEntries(stateInit);
    if (!entries) skip("state-init-shape");
    for (const { key, value } of entries!) {
      for (const inner of value.findAll({ rule: { kind: "this" } }))
        if (thisMember(inner.parent()) !== "props") skip("state-init-reads-instance");
      addKey(key, value);
    }
  }
  const updaterParams: Node[] = [];
  for (const call of setStateCalls) {
    const args = named(call.field("arguments"));
    if (args.length !== 1) skip("setState-callback");
    const arg = stripParens(args[0]!);
    if (arg.kind() === "object") {
      const entries = objectEntries(arg);
      if (!entries) skip("setState-dynamic");
      for (const { key, value } of entries!) {
        if (
          thisMember(value.field("object")) === "state" &&
          value.field("property")?.text() === key
        )
          skip("setState-same-state");
        addKey(key, null, true);
      }
    } else if (arg.kind() === "arrow_function" || arg.kind() === "function_expression") {
      const updater = updaterEntries(arg);
      for (const { key } of updater.entries) addKey(key, null, true);
      updaterParams.push(arg);
    } else skip("setState-dynamic");
    // Reads of this.state that run after the call: later in the function that calls it.
    const scope = call.ancestors().find((a) => FUNCTIONS.has(a.kind()))!;
    const after = (n: Node) => within(n, scope) && n.range().start.index > call.range().end.index;
    for (const reads of stateReads.values())
      for (const read of reads) if (after(read)) skip("state-read-after-setState");
    for (const d of stateDestructures) if (after(d)) skip("state-read-after-setState");
  }
  for (const key of stateReads.keys()) if (!stateKeys.has(key)) addKey(key, null);
  const removedDestructures: Analysis["removedDestructures"] = [];
  for (const declarator of stateDestructures) {
    const declaration = declarator.parent()!;
    if (named(declaration).filter((c) => c.kind() === "variable_declarator").length !== 1)
      skip("state-destructure-mixed");
    const aliases: [string, string][] = [];
    for (const part of named(declarator.field("name"))) {
      if (part.kind() === "shorthand_property_identifier_pattern") addKey(part.text(), null);
      else if (part.kind() === "pair_pattern" && part.field("value")?.kind() === "identifier") {
        const key = part.field("key")!.text();
        addKey(key, null);
        aliases.push([part.field("value")!.text(), key]);
      } else skip("state-destructure-shape");
    }
    removedDestructures.push({ declaration, member: ownerOf(declarator), aliases });
  }
  for (const k of stateKeys.values()) {
    if (taken.has(k.key)) skip(`name-collision:${k.key}`);
    taken.add(k.key);
  }
  for (const k of stateKeys.values()) {
    if (!k.set) continue;
    let setter = `set${capitalize(k.key)}`;
    if (taken.has(setter)) setter = `set${capitalize(k.key)}State`;
    if (taken.has(setter)) skip(`name-collision:${setter}`);
    taken.add(setter);
    k.setter = setter;
  }
  if (stateKeys.size && !stateInit && !setStateCalls.length) skip("state-never-set");

  // Props.
  const defaultEntries = new Map<string, Node>();
  let defaults: Analysis["defaults"] = null;
  if (defaultsNode) {
    let object = stripParens(defaultsNode);
    let constName: string | null = null;
    if (object.kind() === "identifier") {
      constName = object.text();
      object = ctx.moduleObjects.get(constName) ?? object;
    }
    if (object.kind() !== "object") skip("defaultProps-not-an-object");
    const entries = objectEntries(object);
    if (!entries) skip("defaultProps-shape");
    for (const { key, value } of entries!) defaultEntries.set(key, value);
    const needsConst = entries!.some(({ value }) => !isPrimitive(value));
    if (needsConst && !constName) {
      constName = ctx.declared.has("defaultProps")
        ? `${name.charAt(0).toLowerCase()}${name.slice(1)}DefaultProps`
        : "defaultProps";
      if (ctx.declared.has(constName)) skip(`name-collision:${constName}`);
      defaults = { node: object, constName, hoist: true };
    } else defaults = { node: object, constName: constName ?? "", hoist: false };
    if (ctx.isTs) skip("defaultProps-in-TypeScript");
  }
  const constructorPropsUses: Node[] = [];
  if (constructorProps)
    for (const value of keptConstructorValues)
      for (const id of identifiers(value))
        if (id.text() === constructorProps) constructorPropsUses.push(id);

  let propsMode: Analysis["propsMode"] = "object";
  const pattern: Analysis["pattern"] = { entries: [], rest: null };
  if (defaultsNode) {
    // Default values go in the parameter's pattern, so every read has to be a plain key.
    const fail = (why: string) => skip(`defaultProps-with-${why}`);
    for (const read of propsReads) {
      if (read.kind() !== "member_expression" || thisMember(read.field("object")) !== "props")
        fail("whole-props");
      const key = read.field("property")!.text();
      pattern.entries.push({ key, target: key, fallback: null, locals: [key] });
    }
    for (const use of constructorPropsUses) {
      const up = use.parent()!;
      if (up.kind() !== "member_expression" || up.field("object")?.id() !== use.id())
        fail("whole-props");
      const key = up.field("property")!.text();
      pattern.entries.push({ key, target: key, fallback: null, locals: [key] });
    }
    for (const declarator of propsDestructures) {
      const declaration = declarator.parent()!;
      if (named(declaration).filter((c) => c.kind() === "variable_declarator").length !== 1)
        fail("mixed-declaration");
      const locals: string[] = [];
      for (const part of named(declarator.field("name"))) {
        if (part.kind() === "shorthand_property_identifier_pattern") {
          pattern.entries.push({
            key: part.text(),
            target: part.text(),
            fallback: null,
            locals: [part.text()],
          });
          locals.push(part.text());
        } else if (part.kind() === "object_assignment_pattern") {
          const left = part.field("left")!;
          if (left.kind() !== "shorthand_property_identifier_pattern") fail("pattern");
          pattern.entries.push({
            key: left.text(),
            target: left.text(),
            fallback: part.field("right")!.text(),
            locals: [left.text()],
          });
          locals.push(left.text());
        } else if (part.kind() === "pair_pattern") {
          const key = part.field("key")!;
          if (key.kind() !== "property_identifier") fail("pattern");
          let value = part.field("value")!;
          let fallback: string | null = null;
          if (value.kind() === "assignment_pattern") {
            fallback = value.field("right")!.text();
            value = value.field("left")!;
          }
          const declared = identifiers(value).map((i) => i.text());
          pattern.entries.push({
            key: key.text(),
            target: value.text(),
            fallback,
            locals: declared,
          });
          locals.push(...declared);
        } else if (part.kind() === "rest_pattern") {
          if (propsDestructures.length !== 1 || propsReads.length || constructorPropsUses.length)
            fail("rest");
          pattern.rest = part.text();
          locals.push(...identifiers(part).map((i) => i.text()));
        } else fail("pattern");
      }
      // A reassigned local would now be shared with the methods that read the same prop.
      if (declaration.children().some((c) => c.text() === "let")) {
        const owner = ownerOf(declarator);
        for (const assignment of owner.findAll({
          rule: {
            any: [
              { kind: "assignment_expression" },
              { kind: "augmented_assignment_expression" },
              { kind: "update_expression" },
            ],
          },
        })) {
          const target = assignment.field("left") ?? assignment.field("argument");
          if (target && locals.includes(target.text())) fail("reassigned-local");
        }
      }
      removedDestructures.push({ declaration, member: ownerOf(declarator), aliases: [] });
    }
    if (pattern.rest)
      for (const key of defaultEntries.keys())
        if (!pattern.entries.some((e) => e.key === key)) fail("rest");
    propsMode = "pattern";
  }
  const propsUsed = propsReads.length + propsDestructures.length + constructorPropsUses.length > 0;
  if (ctx.isTs && propsUsed && !propsTypeNode) skip("untyped-props-in-TypeScript");

  // Names the new component scope declares, and the names its code refers to.
  const scopeNames = new Set<string>(taken);
  const contextName = "context";
  if (contextNode) scopeNames.add(contextName);
  let propsName = "props";
  if (propsMode === "pattern") {
    const byLocal = new Map<string, string>();
    for (const entry of pattern.entries) {
      for (const local of entry.locals) {
        if (byLocal.has(local) && byLocal.get(local) !== entry.key) skip(`name-collision:${local}`);
        byLocal.set(local, entry.key);
        if (taken.has(local)) skip(`name-collision:${local}`);
        scopeNames.add(local);
      }
    }
    if (pattern.rest)
      for (const local of pattern.rest
        .replace(/^\.\.\./, "")
        .split(/\W+/)
        .filter(Boolean))
        scopeNames.add(local);
  }
  const removedRanges = [
    ...removedDestructures.map((d) => d.declaration),
    ...(update ? [update] : []),
    ...(constructorNode ? [constructorNode] : []),
  ];
  const destructuredHere = (n: Node) =>
    removedDestructures.some(
      (d) =>
        within(n, d.member) &&
        named(d.declaration).some((decl) =>
          identifiers(decl.field("name") ?? decl).some((i) => i.text() === n.text()),
        ),
    );
  const bodyIds = identifiers(body).filter(
    (id) =>
      !removedRanges.some((r) => within(id, r)) &&
      !updaterParams.some((u) => within(id, u) && updaterParamNames(u).includes(id.text())) &&
      !destructuredHere(id),
  );
  const ownBodyNames = new Set(bodyIds.map((i) => i.text()));
  if (propsMode === "object" && propsUsed && ownBodyNames.has("props"))
    propsName = "componentProps";
  if (propsMode === "object" && propsUsed) {
    if (ownBodyNames.has(propsName) || taken.has(propsName)) skip("name-collision:props");
    scopeNames.add(propsName);
  }
  // Kept constructor values refer to the constructor's parameter, which becomes propsName.
  for (const value of keptConstructorValues)
    for (const id of identifiers(value))
      if (id.text() !== constructorProps && scopeNames.has(id.text()))
        skip(`name-collision:${id.text()}`);
  for (const id of bodyIds) if (scopeNames.has(id.text())) skip(`name-collision:${id.text()}`);
  if (
    constructorProps &&
    constructorProps !== propsName &&
    propsMode === "object" &&
    constructorPropsUses.length &&
    scopeNames.has(constructorProps)
  )
    skip(`name-collision:${constructorProps}`);
  if (scopeNames.has(name)) skip(`name-collision:${name}`);

  // Effects.
  const live = liveness(methods);
  const readsLive = (n: Node) => {
    const prop = thisMember(n);
    return prop === "props" || prop === "state" || prop === "context";
  };
  const effectUses = (member: Node) => thisUses.filter((u) => within(u, member));
  if (mount) {
    if (hasModifier(mount, "async")) skip("async-componentDidMount");
    const block = mount.field("body")!;
    if (block.findAll({ rule: { kind: "return_statement" } }).some((r) => !deferred(r, block)))
      skip("componentDidMount-returns-early");
    for (const use of effectUses(mount)) {
      const later = deferred(use, block);
      const prop = thisMember(use)!;
      if (readsLive(use) && later) skip("componentDidMount-reads-props-or-state-later");
      if (methodNames.has(prop)) {
        const called =
          use.parent()?.kind() === "call_expression" &&
          use.parent()!.field("function")?.id() === use.id();
        const m = live.get(prop)!;
        if ((called && !later && m.later) || ((!called || later) && (m.now || m.later)))
          skip("componentDidMount-reads-props-or-state-later");
      }
      if (
        fieldsByName.get(prop)?.ref &&
        use.parent()?.kind() === "member_expression" &&
        use.parent()!.field("property")?.text() === "current" &&
        !later
      )
        if (!checks.includes("componentDidMount-reads-a-DOM-ref"))
          checks.push("componentDidMount-reads-a-DOM-ref");
    }
  }
  if (unmount) {
    for (const use of effectUses(unmount)) {
      const prop = thisMember(use)!;
      const m = live.get(prop);
      if (readsLive(use) || (m && (m.now || m.later)))
        skip("componentWillUnmount-reads-props-or-state");
    }
  }
  let updateDeps: Analysis["updateDeps"] = null;
  if (update) updateDeps = exactUpdate(update, mount);

  // TypeScript state types.
  if (ctx.isTs) {
    const typeNode = named(stateField?.field("type"))[0] ?? stateTypeNode ?? null;
    for (const k of stateKeys.values())
      k.type = typeNode ? stateKeyType(ctx.root, typeNode, k.key) : null;
    for (const field of fieldsByName.values()) {
      if (!field.ref) continue;
      const typeArgs = field.init?.field("type_arguments")?.text();
      const annotated = field.type?.match(/RefObject<(.*)>$/s)?.[1];
      field.type = typeArgs ?? (annotated ? `<${annotated}>` : null);
    }
  }

  return {
    name,
    node,
    outer,
    exportPrefix,
    pure,
    typeParameters,
    propsType: propsTypeNode?.text() ?? null,
    stateType: stateTypeNode ?? null,
    methods,
    fields: [...fieldsByName.values()],
    state: [...stateKeys.values()],
    context: contextNode,
    propsMode,
    propsName,
    propsUsed,
    constructorProps,
    pattern,
    defaults,
    defaultEntries,
    consumedStatements,
    statics,
    render: render!,
    mount,
    unmount,
    updateDeps,
    removedDestructures,
    setStateCalls,
    thisUses,
    constructorNode,
    constructorComments,
    checks,
    scopeNames,
  };
}

/** The parameter names of a `setState` updater. */
export function updaterParamNames(fn: Node): string[] {
  const params = fn.field("parameters") ?? fn.field("parameter");
  if (!params) return [];
  return identifiers(params).map((i) => i.text());
}

/**
 * `setState(prev => ({ open: !prev.open }))` → key and value, with each value reading
 * only its own key of the previous state.
 */
export function updaterEntries(fn: Node): {
  entries: { key: string; value: Node; reads: Node[] }[];
  param: string | null;
  destructured: boolean;
} {
  const paramsNode = fn.field("parameters") ?? fn.field("parameter");
  const params = paramsNode
    ? paramsNode.kind() === "formal_parameters"
      ? named(paramsNode)
      : [paramsNode]
    : [];
  if (params.length > 1) skip("setState-updater-reads-props");
  if (hasModifier(fn, "async")) skip("setState-updater-shape");
  let param: Node | null = params[0] ?? null;
  if (param?.kind() === "required_parameter") {
    if (param.field("type")) skip("setState-updater-shape");
    param = param.field("pattern");
  }
  let body = fn.field("body")!;
  if (body.kind() === "statement_block") {
    const statements = named(body);
    if (statements.length !== 1 || statements[0]!.kind() !== "return_statement")
      skip("setState-updater-shape");
    body = named(statements[0])[0]!;
  }
  body = stripParens(body);
  if (body.kind() !== "object") skip("setState-updater-shape");
  const entries = objectEntries(body);
  if (!entries) skip("setState-updater-shape");
  const destructured = param?.kind() === "object_pattern";
  const names = new Map<string, string>();
  if (destructured) {
    for (const part of named(param)) {
      if (part.kind() === "shorthand_property_identifier_pattern")
        names.set(part.text(), part.text());
      else if (part.kind() === "pair_pattern" && part.field("value")?.kind() === "identifier")
        names.set(part.field("value")!.text(), part.field("key")!.text());
      else skip("setState-updater-shape");
    }
  } else if (param && param.kind() !== "identifier") skip("setState-updater-shape");
  const paramName = destructured ? null : (param?.text() ?? null);
  const result = [];
  for (const { key, value } of entries!) {
    const reads: Node[] = [];
    for (const id of identifiers(value)) {
      if (paramName && id.text() === paramName) {
        const up = id.parent()!;
        if (up.kind() !== "member_expression" || up.field("object")?.id() !== id.id())
          skip("setState-updater-reads-whole-state");
        if (up.field("property")!.text() !== key) skip("setState-updater-reads-other-state");
        reads.push(up);
      } else if (names.has(id.text())) {
        if (names.get(id.text()) !== key) skip("setState-updater-reads-other-state");
        reads.push(id);
      } else if (id.text() === `prev${capitalize(key)}`) skip(`name-collision:${id.text()}`);
    }
    if (value.find({ rule: { kind: "this" } })) {
      for (const self of value.findAll({ rule: { kind: "this" } }))
        if (thisMember(self.parent()) === "state") skip("setState-updater-reads-other-state");
    }
    result.push({ key, value, reads });
  }
  return { entries: result, param: paramName, destructured };
}

/** Whether each method reads props, state or context now (when called) or later (in a callback). */
function liveness(methods: Method[]): Map<string, { now: boolean; later: boolean }> {
  const result = new Map(methods.map((m) => [m.name, { now: false, later: false }]));
  const names = new Set(methods.map((m) => m.name));
  const bodyOf = (m: Method) =>
    m.arrow ? stripParens(fieldValue(m.node)!) : m.node.field("body")!;
  let changed = true;
  while (changed) {
    changed = false;
    for (const m of methods) {
      const own = result.get(m.name)!;
      const scope = bodyOf(m);
      for (const self of scope.findAll({ rule: { kind: "this" } })) {
        if (!sameThis(self, m.node)) continue;
        const member = self.parent()!;
        const p = thisMember(member) ?? "";
        const later = deferred(member, scope);
        let now = false;
        let late = false;
        if (p === "props" || p === "state" || p === "context") {
          if (later) late = true;
          else now = true;
        } else if (names.has(p)) {
          const other = result.get(p)!;
          const called =
            member.parent()?.kind() === "call_expression" &&
            member.parent()!.field("function")?.id() === member.id();
          if (called && !later) {
            now = other.now;
            late = other.later;
          } else late = other.now || other.later;
        }
        if (now && !own.now) {
          own.now = true;
          changed = true;
        }
        if (late && !own.later) {
          own.later = true;
          changed = true;
        }
      }
    }
  }
  return result;
}

const squash = (text: string) => text.replace(/\s+/g, " ").trim();

/**
 * componentDidUpdate(prevProps) { if (this.props.id !== prevProps.id) { <same as didMount> } }
 * → the keys to list as effect dependencies.
 */
function exactUpdate(update: Node, mount: Node | null): { kind: "props" | "state"; key: string }[] {
  const fail = () => skip("componentDidUpdate");
  if (!mount) fail();
  const params = named(update.field("parameters")).map((p) =>
    p.kind() === "required_parameter" ? p.field("pattern") : p,
  );
  if (params.some((p) => p?.kind() !== "identifier")) fail();
  const [prevProps, prevState] = params.map((p) => p!.text());
  const statements = named(update.field("body"));
  if (statements.length !== 1 || statements[0]!.kind() !== "if_statement") fail();
  const ifStatement = statements[0]!;
  if (ifStatement.field("alternative")) fail();
  const consequence = ifStatement.field("consequence")!;
  if (
    consequence.kind() !== "statement_block" ||
    squash(consequence.text()) !== squash(mount!.field("body")!.text())
  )
    fail();
  const deps: { kind: "props" | "state"; key: string }[] = [];
  const visit = (cond: Node): void => {
    const node = stripParens(cond);
    if (node.kind() !== "binary_expression") return fail();
    const op = node
      .children()
      .find((c) => !c.isNamed())
      ?.text();
    if (op === "||") {
      visit(node.field("left")!);
      visit(node.field("right")!);
      return;
    }
    if (op !== "!==" && op !== "!=") return fail();
    const sides = [node.field("left")!, node.field("right")!];
    const current = sides.find((s) =>
      ["props", "state"].includes(thisMember(s.field("object")) ?? ""),
    );
    const previous = sides.find((s) => s !== current);
    if (!current || !previous || previous.kind() !== "member_expression") return fail();
    const kind = thisMember(current.field("object")) as "props" | "state";
    const key = current.field("property")!.text();
    const prevName = kind === "props" ? prevProps : prevState;
    if (
      !prevName ||
      previous.field("object")?.text() !== prevName ||
      previous.field("property")?.text() !== key
    )
      return fail();
    if (!deps.some((d) => d.kind === kind && d.key === key)) deps.push({ kind, key });
  };
  visit(ifStatement.field("condition")!);
  return deps;
}

/** The type of `key` in the state type: its property's type, or `S["key"]`. */
function stateKeyType(root: Node, typeNode: Node, key: string): string {
  const typeText = typeNode.text();
  let literal: Node | null = typeNode.kind() === "object_type" ? typeNode : null;
  if (typeNode.kind() === "type_identifier") {
    for (const declaration of root.findAll({
      rule: { any: [{ kind: "interface_declaration" }, { kind: "type_alias_declaration" }] },
    })) {
      if (declaration.field("name")?.text() !== typeText || declaration.field("type_parameters"))
        continue;
      const body = declaration.field("body") ?? declaration.field("value");
      if (body && (body.kind() === "object_type" || body.kind() === "interface_body"))
        literal = body;
    }
  }
  const property = literal
    ? named(literal).find(
        (p) => p.kind() === "property_signature" && p.field("name")?.text() === key,
      )
    : null;
  const type = property?.field("type")?.text().replace(/^:\s*/, "");
  const optional = property?.children().some((c) => !c.isNamed() && c.text() === "?");
  if (type && !optional) return type;
  if (typeNode.kind() !== "object_type") return `${typeText}["${key}"]`;
  return type ? `${type} | undefined` : "any";
}
