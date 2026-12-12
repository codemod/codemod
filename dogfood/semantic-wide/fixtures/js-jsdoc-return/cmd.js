export class Command {
  constructor() {
    /** @type {Command[]} */
    this.commands = [];
  }

  /**
   * @return {Command | undefined}
   */
  find(name) {
    return this.commands.find((c) => c.name === name);
  }

  /** @return {Command} */
  first() {
    return this.commands[0];
  }

  prepare() {}

  dispatch(name) {
    const sub = this.find(name);
    sub.prepare();
    const one = this.first();
    one.prepare();
    const typed = /** @type {Command} */ (this.find(name));
    typed.prepare();
  }
}



/** @param {Command} c */
function viaParam(c) {
  c.prepare();
}

/** @type {Command} */
const top = makeIt();
function makeIt() { return JSON.parse("{}"); }
top.prepare();

class Helper {
  /** @param {Command} c */
  run(c) {
    c.prepare();
  }
}
