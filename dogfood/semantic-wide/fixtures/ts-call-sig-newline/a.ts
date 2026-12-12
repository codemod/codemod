export const pick: {
  <A>(a: A): (b: A) => A
  <A>(a: A, b: A): A
} = (a: any, b?: any) => a

export const pickSemi: {
  <A>(a: A): (b: A) => A;
  <A>(a: A, b: A): A;
} = (a: any, b?: any) => a

export function useBoth() {
  const x = pick(1, 2)
  const y = pickSemi(1, 2)
  return x + y
}
