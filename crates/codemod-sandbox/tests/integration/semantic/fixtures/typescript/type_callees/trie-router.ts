import type { Router } from "./router";

export class TrieRouter implements Router {
  match(method: string, path: string) {
    return method + path;
  }
}
