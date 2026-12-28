import type { Router } from "./router";

// The router is an interface-typed field, set from a parameter: only its
// type says which classes' `match` the call may reach.
export class App {
  router: Router;
  constructor(router: Router) {
    this.router = router;
  }
  handle() {
    return this.router.match("GET", "/");
  }
}
