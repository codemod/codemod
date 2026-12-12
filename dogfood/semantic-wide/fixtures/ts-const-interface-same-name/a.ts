export interface Box { get(): number }
export interface BoxRef { make(n: number): Box; twice(n: number): number }
export const Box: BoxRef = {
  make(n) { return { get: () => n } },
  twice(n) { return n * 2 },
}
export const Plain = {
  twice(n: number) { return n * 2 },
}
export const Typed: BoxRef = {
  make(n) { return { get: () => n } },
  twice(n) { return n * 2 },
}
export const helper = (x: number) => Plain.twice(x) + Box.twice(x)
export function helper2(x: number) { return Plain.twice(x) + Box.twice(x) }
