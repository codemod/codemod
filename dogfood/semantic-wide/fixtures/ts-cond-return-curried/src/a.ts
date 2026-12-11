function impl(s: number) {
  const useThing: any = () => s;
  return useThing;
}

export const create = (s?: number) => (s ? impl(s) : impl);

export function test() {
  const useThing = create()(2);
  function Counter() {
    return useThing();
  }
  return Counter;
}
