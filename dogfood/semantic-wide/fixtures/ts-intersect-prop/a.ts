export type Fn = ((x: number) => number) & {
  cancel: () => void;
};

export interface Obj {
  cancel: () => void;
}

export type Lit = {
  cancel: () => void;
};

export function make(): Fn {
  const f = function (x: number) { return x; } as Fn;
  f.cancel = () => {};
  return f;
}

export function makeObj(): Obj {
  return { cancel: () => {} };
}

export function makeLit(): Lit {
  return { cancel: () => {} };
}

export function use() {
  const a = make();
  a.cancel();
  const b = makeObj();
  b.cancel();
  const c = makeLit();
  c.cancel();
}
