import type { Router } from "./router";

export class LinearRouter implements Router {
  match(method: string, path: string) {
    return path + method;
  }
}
