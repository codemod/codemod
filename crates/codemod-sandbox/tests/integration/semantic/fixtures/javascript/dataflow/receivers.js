import { install } from "./services/receiver-registration.js";

class Work {
  run() {}
}

class Registry {
  #handlers = new Map();
  constructor() {
    install.call(this);
  }
  get Work() {
    return Work;
  }
  add(name, handler) {
    this.#handlers.set(name, handler.bind(this));
  }
  park(handler) {
    const held = handler.bind(this);
  }
}

export function selected() {
  const { Work } = this;
  new Work().run("registered");
}

export function ignored() {
  const { Work } = this;
  new Work().run("unregistered");
}

export function parked() {
  const { Work } = this;
  new Work().run("parked");
}

class Preview {
  run() {}
}

class PreviewRegistry {
  #handlers = new Map();
  get Work() {
    return Preview;
  }
  add(name, handler) {
    this.#handlers.set(name, handler.bind(this));
  }
}

function preview() {
  const { Work } = this;
  new Work().run("lookalike");
}

new Registry();
new PreviewRegistry().add("work", preview);
