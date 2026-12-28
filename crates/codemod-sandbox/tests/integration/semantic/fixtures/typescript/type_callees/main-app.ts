import { BaseApp } from "./base-app";
import type { AppOptions } from "./base-app";
import { TrieRouter } from "./trie-router";

export class MainApp extends BaseApp {
  constructor(options: AppOptions = {}) {
    super(options);
    this.router = options.router ?? new TrieRouter();
  }
}
