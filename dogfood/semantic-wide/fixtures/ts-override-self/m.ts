export class Base {
  run() {
    return this.hook(1);
  }
  hook(x: number) {
    return x;
  }
}
export class Sub extends Base {
  override hook(x: number) {
    return x + 1;
  }
}
export function use() {
  new Sub().run();
}
