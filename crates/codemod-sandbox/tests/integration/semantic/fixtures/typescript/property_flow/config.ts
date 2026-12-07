export const config = { debug: false };

export function enableDebug(flag: boolean) {
  config.debug = flag;
}

export function isDebug() {
  return config.debug;
}

export function readDebug() {
  const { debug } = config;
  return debug;
}

const a = { p: 1 };
const b = { p: 2 };
export function writeA(v: number) {
  a.p = v;
}
export function readB() {
  return b.p;
}
