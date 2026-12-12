import { C, pair } from './a.ts'
declare function later(f: () => void): void
export function useC() {
  const [c] = pair()
  const d = new C()
  later(() => {
    c.go()
    d.go()
  })
}
