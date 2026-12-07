import { Svc } from "./svc";

export function inspect(svc: Svc) {
  return svc.limit;
}

export function anything(x: any) {
  return x.limit;
}

export function computed(svc: Svc, k: string) {
  return svc[k];
}

export function setup() {
  const svc = new Svc();
  svc.setLimit(5);
}
