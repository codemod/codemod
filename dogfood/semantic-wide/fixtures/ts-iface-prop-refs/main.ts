import { make, makePlain } from "./ctx";

export function run() {
  const c = make();
  const a = c.tryUse();
  const b = c.get();
  const p = makePlain();
  const d = p.tryUse();
  return [a, b, d];
}
