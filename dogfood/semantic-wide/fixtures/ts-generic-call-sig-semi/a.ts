type Stream<D = string> = { d?: D }

export type Pipe = {
  (file: string): Stream;
  <D extends string>(dest: D): Stream<D>;
  <D extends number>(dest: D): D
}

export const useBash = (): void => setShell('bash')

function setShell(n: string): void {
  helper(n.length)
}

export function helper(n: number): number {
  return n + 1
}
