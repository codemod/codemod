import type { App as AppType } from "./types/app.ts";

export const App = (() => {
  class App {
    register(n: number) {
      return this;
    }
  }
  return App;
})() as unknown as { new (): AppType };

export const App2 = class {
  register(n: number) {
    return this;
  }
} as unknown as { new (): AppType };

export function make(): AppType {
  return new App();
}

export const App3 = (() => {
  class App3 {
    register(n: number) {
      return this;
    }
  }
  return App3;
})() as unknown as { new (): AppType };

export type App3 = AppType;
