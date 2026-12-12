export class A { go(): number { return 1 } }
export class B { go(): number { return 2 } }
export type U = A | B

export function one(x: A) { return x.go() }
export function union(x: U) { return x.go() }
export function loop(xs: readonly A[]) { for (const x of xs) { x.go() } }
export function loopU(xs: readonly U[]) { for (const x of xs) { x.go() } }
