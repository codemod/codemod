import { Chunk } from "./a"

export class Holder {
  one: Chunk = new Chunk()
  list: Chunk[] = []
  m: Map<number, Chunk> = new Map()

  go(i: number): void {
    const x = new Chunk()
    x.edit("x")
    this.one.edit("one")
    const y = this.list[i]
    y.edit("y")
    this.list[i].edit("z")
    const g = this.m.get(i)
    g!.edit("g")
  }
}
