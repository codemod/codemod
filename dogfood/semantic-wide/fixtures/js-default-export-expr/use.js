import a from './a.js';
import b from './b.js';

export function viaExpr() {
  return a.get('1');
}
export function viaVar() {
  return b.get('2');
}
