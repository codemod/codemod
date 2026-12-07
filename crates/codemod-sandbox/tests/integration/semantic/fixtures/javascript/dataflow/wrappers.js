function fire(owner, message) {
  return message;
}

function decoy() {}

const actions = { fire, unused: decoy };
const table = Object.fromEntries(
  Object.entries(actions).map(([key, fn]) => [key, fn.bind(null, "captured")]),
);
function invoke(table, message) {
  const { fire: launch } = table;
  return launch(message);
}
const run = invoke.bind(null, table);
run("request");

function make() {
  return class Job {
    issue(message) {
      return message;
    }
  };
}
class Service {
  #job;
  get Job() {
    this.#job ||= make();
    return this.#job;
  }
}
function render() {
  const { Job } = this;
  return new Job().issue("rendered");
}
const receiver = new Service();
const callback = render.bind(receiver);
callback();

function opaque(ctx) {
  return new ctx.service.Job().issue("unresolved");
}
