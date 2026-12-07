class Printer {
  emit() {}
  static check() {}
}
class Preview {
  emit() {}
}
function prepare(context, next) {
  context.printer = new Printer();
  context.Driver = Printer;
  return next();
}
function finish(request) {
  request.printer.emit("shared");
  request.Driver.check("static");
}
function unrelated(request) {
  request.printer.emit("unknown");
}
function rebound(request) {
  request = opaque();
  request.printer.emit("rebound");
}
function preview(request) {
  request.printer.emit("other-context");
}
export function run() {
  const shared = {};
  prepare(shared, () => finish(shared));
  prepare(shared, () => rebound(shared));
  preview({ printer: new Preview() });
}
function launch() {}
function ignore() {}
export function dispatch(external, choice) {
  const registry = new Map();
  registry.set("paper", launch);
  registry.set("screen", ignore);
  const key = "paper";
  registry.get(key)("selected");
  const object = { paper: ignore, screen: launch };
  object[key]("object-selected");
  registry.get(choice)("unknown-key");
  external.get(key)("unknown-registry");
}
async function make() {
  return { device: new Printer() };
}
export async function batch() {
  const [, result] = await Promise.all([null, make()]);
  result.device.emit("tuple");
  const assigned = Object.assign({}, result, { level: 1 });
  assigned.device.emit("assign");
  const copied = { ...assigned, level: 2 };
  copied.device.emit("spread");
  const replaced = { ...assigned, device: opaque() };
  replaced.device.emit("overwritten");
  const uncertain = { ...assigned, ...opaque() };
  uncertain.device.emit("unknown-spread");
  const last = Object.assign({}, assigned, { device: new Preview() });
  last.device.emit("assign-overwrite");
  const shadow = { all: opaque };
  const [, unresolved] = await shadow.all([null, make()]);
  unresolved.device.emit("other-all");
  const pending = { ...make() };
  pending.device.emit("unawaited");
  const edited = { ...assigned };
  const alias = edited;
  alias.device = opaque();
  const indirect = { ...edited };
  indirect.device.emit("edited-copy");
}
