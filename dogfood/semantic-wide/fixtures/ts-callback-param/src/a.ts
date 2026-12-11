export class App<T = {}> {
  group<R>(prefix: string, run: (group: App<T>) => R): this {
    return this;
  }
  guard(run: (app: this) => unknown): this {
    return this;
  }
  use(plugin: (app: App) => unknown): this {
    return this;
  }
  decorate(name: string): App<T & { x: 1 }> {
    return this as any;
  }
}
