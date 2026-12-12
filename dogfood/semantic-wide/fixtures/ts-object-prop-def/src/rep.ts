export interface Reporter<A> {
  readonly report: (x: number) => A
}
const fold = (n: number) => (x: number) => String(x + n)
export const Annotated: Reporter<string> = { report: fold(1) }
export const Plain = { report: fold(2) }
export const Method = {
  report(x: number) {
    return String(x)
  }
}
export const Arrow = { report: (x: number) => String(x) }
