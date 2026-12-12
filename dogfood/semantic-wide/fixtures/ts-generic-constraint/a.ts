export class S<T = unknown> {
  check(v: unknown): boolean {
    return v !== undefined
  }
}
type AnyS = S<any>

export function one<A extends AnyS>(x: A) {
  return x.check(1)
}

export function many<A extends AnyS>(xs: A[]) {
  for (const x of xs) x.check(2)
}

export function tup<A extends AnyS, B extends AnyS[]>(xs: [A, ...B]) {
  for (const x of xs) x.check(3)
}

export function plain(xs: [AnyS, ...AnyS[]]) {
  for (const x of xs) x.check(4)
}

export function direct(x: S<any>) {
  return x.check(5)
}

export function aliased(x: AnyS) {
  return x.check(6)
}

export function gen2<A extends S<any>>(x: A) {
  return x.check(7)
}

export function arr(xs: S<any>[]) {
  for (const x of xs) x.check(8)
}
