export type * from "./http";
export type * as auth from "./auth";

export function using(x: number) {
  return x;
}

export function run(open: () => Disposable) {
  using res = open();
  const n = using(1) + using(2);
  return [res, n];
}
