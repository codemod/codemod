import { Chunk } from "./a"

export function loc(i: number): void {
  const arr: Chunk[] = []
  arr[i].edit("arr")
  const first = arr[0]
  first.edit("first")
  const mm = new Map<number, Chunk>()
  mm.get(i)!.edit("mm")
  const f = arr.find(() => true)
  f!.edit("find")
  for (const k of arr) k.edit("loop")
}
