import type { Router } from "./router";

export interface AppOptions {
  router?: Router;
}

// The field is only declared here; a subclass sets it (see main-app.ts).
export class BaseApp {
  router!: Router;
  constructor(options: AppOptions = {}) {}
  #dispatch(method: string) {
    return this.router.match(method, "/");
  }
  fetch(method: string) {
    return this.#dispatch(method);
  }
}
