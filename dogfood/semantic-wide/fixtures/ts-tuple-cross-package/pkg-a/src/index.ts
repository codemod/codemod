export class C { go(): number { return 1 } }
export function make(): C { return new C() }
export class G<T> { go(): number { return 2 } }
export type AnyG = G<any>
export { C2 } from './c2.ts'
