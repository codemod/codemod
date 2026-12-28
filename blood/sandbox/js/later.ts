// Calls that the program answers later, while other code runs.

import { host } from "codemod-internal:engine";

type Settle = { resolve(value: unknown): void; reject(error: unknown): void };
const waiting = new Map<number, Settle>();
let last = 0;

/** Call the program with a number for the answer, which `wake` brings. */
export function later(name: string, ...args: unknown[]): Promise<any> {
  const id = ++last;
  return new Promise((resolve, reject) => {
    waiting.set(id, { resolve, reject });
    host(name, id, ...args);
  });
}

/** Take answers: `[number, whether it worked, value or message]` of each. */
export function wake(answers: [number, boolean, unknown][]): void {
  for (const [id, ok, value] of answers) {
    const settle = waiting.get(id);
    waiting.delete(id);
    if (ok) settle?.resolve(value);
    else settle?.reject(new Error(String(value)));
  }
}
