declare function f(v: number): void;
declare function g(v: number): void;
export function straight() {
  let x = 1;
  f(x);
  x = 2;
  g(x);
}
export function uninit() {
  let y: number | undefined;
  y = 3;
  g(y);
}
