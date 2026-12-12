export class C { go(): number { return 1 } }
export function pair(): [C, number] { return [new C(), 1] }
export function obj(): { c: C } { return { c: new C() } }
export function useIt() {
  const [c] = pair()
  c.go()
  const { c: d } = obj()
  d.go()
  const p = pair()
  p[0].go()
  const e: C = pair()[0]
  e.go()
}
