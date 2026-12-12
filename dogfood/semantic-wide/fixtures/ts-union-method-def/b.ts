export function f(xs: number[]) {
  let acc = 0
  for (const x of xs) {
    acc = x
  }
  return acc
}
export function g(c: boolean) {
  let acc = 0
  if (c) {
    acc = 1
  }
  return acc
}
export function h() {
  let acc = 0
  acc = 2
  return acc
}
