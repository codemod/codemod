/** @typedef { import("./cmd.js").Command } Command */

/** @param {Command} c */
export function useIt(c) {
  c.prepare();
}
