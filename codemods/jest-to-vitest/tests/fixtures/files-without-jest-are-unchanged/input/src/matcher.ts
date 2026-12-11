// Nothing here runs under jest.
export function test(input: string) {
  return /jest/.test(input);
}
