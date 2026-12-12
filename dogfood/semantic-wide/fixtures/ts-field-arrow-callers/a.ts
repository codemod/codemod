export class C {
  #pf: (n: number) => number = n => n
  pub: (n: number) => number = n => n
  arrow = (n: number) => n + 1
  #pm(n: number) { return n }
  run() {
    this.#pf(1)
    this.pub(2)
    this.arrow(3)
    this.#pm(4)
  }
}
export function outside(c: C) {
  c.pub(5)
  c.arrow(6)
}
