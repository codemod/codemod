export default class C {
  get(x: string) {
    return x;
  }
  freeze() {
    return this;
  }
  freezeTyped(): this {
    return this;
  }
}
