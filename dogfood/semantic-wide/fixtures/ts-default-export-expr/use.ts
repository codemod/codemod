import a from './a.js';
import b from './b.js';
import c from './c.js';
import C from './C.js';

export function viaFreeze() {
  return a.get('1');
}
export function viaPlain() {
  return b.get('2');
}
export function viaTyped() {
  return c.get('3');
}
export function local() {
  const d = new C().freeze();
  return d.get('4');
}
import dflt, { named } from './d.js';
export function viaNamed() {
  return named.get('5');
}
export function viaDefaultVar() {
  return dflt.get('6');
}
