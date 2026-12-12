import { C, pair } from './a.ts'
export function ov(x: number): C;
export function ov(x: string): C;
export function ov(x: any): C {
  const [c] = pair()
  c.go()
  const d = new C()
  d.go()
  return c
}
export function ovRest(x: number, ...args: any[]): void {
  const [c] = pair()
  c.go()
}
