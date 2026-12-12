import { C } from 'pkg-a'
function one(): C { return new C() }
function tup(): [C, number] { return [new C(), 1] }
function arr(): C[] { return [new C()] }
export function use() {
  const a = one()
  a.go()
  const [b] = tup()
  b.go()
  const [c] = arr()
  c.go()
  const t = tup()
  t[0].go()
}
import { G, type AnyG } from 'pkg-a'
function gt(): [G<string>] { return [new G<string>()] }
function gat(): [G<AnyG>] { return [new G<AnyG>()] }
export function useG() {
  const [g] = gt()
  g.go()
  const [h] = gat()
  h.go()
}
import { C2 } from 'pkg-a'
function t2(): [C2] { return [new C2()] }
function o2(): C2 { return new C2() }
export function useC2() {
  const [x] = t2()
  x.go()
  const y = o2()
  y.go()
}
