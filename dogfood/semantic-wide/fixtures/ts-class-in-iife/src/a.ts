export class Base {
  base() {
    return 1;
  }
}

export const App = /* @__PURE__ */ (() => {
  class App extends Base {
    register(n: number) {
      return this;
    }
  }
  return App;
})();

export class Plain extends Base {
  register(n: number) {
    return this;
  }
}
