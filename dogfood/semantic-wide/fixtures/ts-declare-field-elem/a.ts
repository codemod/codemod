export class Chunk {
  edit(s: string): void {
    void s
  }
}

interface Src {
  content: Chunk
}

export class Bag {
  declare items: Src[]
  plain: Src[] = []
  declare byStart: Map<number, Chunk>
  map: Map<number, Chunk> = new Map()

  run(i: number): void {
    const a = this.items[i]
    a.content.edit("a")
    const b = this.plain[i]
    b.content.edit("b")
    let c = this.byStart.get(i)
    while (c) {
      c.edit("c")
      c = undefined
    }
    const d = this.map.get(i)
    if (d) d.edit("d")
    const e = this.byStart.get(i)
    if (e) e.edit("e")
  }
}
