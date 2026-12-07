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

class Engine {
  #driver;
  get Driver() {
    this.#driver ||= makeDriver();
    return this.#driver;
  }
}
function makeDriver() {
  return class Driver {
    emit() {}
    static check() {}
  };
}
function makeView(engine) {
  return class View {
    get engine() {
      return engine;
    }
  };
}
function install(context, engine) {
  let cached;
  Object.defineProperty(context, "view", {
    get: () => {
      cached ||= new (makeView(engine))();
      return cached;
    },
  });
}
function render(context) {
  const { Driver } = context.view.engine;
  new Driver().emit("lazy-descriptor");
  Driver.check("lazy-static");
}
function renderOther(context) {
  new context.view.engine.Driver().emit("descriptor-decoy");
}
function renderRebound(context) {
  context = opaque();
  new context.view.engine.Driver().emit("descriptor-rebound");
}
function installDecoy(context, Object) {
  Object.defineProperty(context, "view", {
    get: () => ({ engine: new Engine() }),
  });
}
function renderShadow(context) {
  new context.view.engine.Driver().emit("descriptor-shadow");
}
const engine = new Engine();
export function renderAll() {
  const context = {};
  install(context, engine);
  render(context);
  renderOther({ view: { engine: { Driver: Preview } } });
  renderRebound(context);
  const shadow = {};
  installDecoy(shadow, opaque());
  renderShadow(shadow);
}

async function buildDevice() {
  const device = new engine.Driver();
  return { device };
}
export async function collectDevices() {
  const merged = Object.assign({}, ...(await Promise.all([{ other: 1 }, buildDevice()])));
  merged.device.emit("array-assign");
  const overwritten = Object.assign(
    {},
    ...(await Promise.all([buildDevice(), { device: new Preview() }])),
  );
  overwritten.device.emit("array-overwrite");
  const opaqueTail = Object.assign({}, ...(await Promise.all([buildDevice(), ...opaque()])));
  opaqueTail.device.emit("array-unknown");
  const tuple = await Promise.all([buildDevice()]);
  tuple.push({ device: new Preview() });
  const changed = Object.assign({}, ...tuple);
  changed.device.emit("array-mutated");
}
export async function collectDecoy(Promise) {
  const decoy = Object.assign({}, ...(await Promise.all([buildDevice()])));
  decoy.device.emit("array-shadow");
}
