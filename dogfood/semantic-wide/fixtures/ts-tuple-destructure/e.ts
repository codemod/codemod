export interface Logic { kind: string }
export class Act<TL extends Logic> {
  constructor(public l: TL) {}
  sub(): number { return 1 }
}
export function idle<TL extends Logic>(l: TL | Act<TL>): [Act<TL>, (a: Act<TL>) => void] {
  return [l instanceof Act ? l : new Act(l), () => {}]
}
export function idleOne<TL extends Logic>(l: TL | Act<TL>): Act<TL> {
  return l instanceof Act ? l : new Act(l)
}
export function idleLogic<TL extends Logic>(l: TL): [Act<TL>, number] {
  return [new Act(l), 1]
}
export function use(x: Logic | Act<Logic>, y: Logic) {
  const [a] = idle(x)
  a.sub()
  const b = idleOne(x)
  b.sub()
  const [c] = idleLogic(y)
  c.sub()
}
