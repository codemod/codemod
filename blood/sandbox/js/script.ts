// A script that runs by itself.

import { host } from "codemod-internal:engine";
import "codemod-internal:nodes";
import "codemod-internal:console";
export { wake } from "codemod-internal:later";

export async function run(): Promise<void> {
  await import(host("work"));
}
