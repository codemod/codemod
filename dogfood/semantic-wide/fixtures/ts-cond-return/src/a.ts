function impl(s: number) {
  return () => s;
}

export const create = (s?: number) => (s ? impl(s) : impl);

const useThing = create(1);
useThing();

function makeStore() {
  const setState = () => {};
  return { setState };
}

const api = makeStore();
watch(api, "setState");
Object.assign(useThing, api);

function watch(o: object, key: string) {
  return [o, key];
}
