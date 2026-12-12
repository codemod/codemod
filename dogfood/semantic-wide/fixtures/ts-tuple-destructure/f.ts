import { C } from './a.ts'
function q(): [C] { return [new C()] }
function r(): C[] { return [new C()] }
export function use() {
  const [x] = q()
  x.go()
  const [y] = r()
  y.go()
}
