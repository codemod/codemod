export class G<T> {
  sub(x: number): number;
  sub(x: string): number;
  sub(x: any): number { return 1 }
  plain(): number { return 2 }
}
export function gpair<T>(t: T | G<T>): [G<T>, (g: G<T>) => void] { return [new G<T>(), () => {}] }
export function useG(v: string) {
  const [g, setG] = gpair(v)
  g.sub(1)
  g.plain()
  const h: G<string> = new G<string>()
  h.sub(1)
}
