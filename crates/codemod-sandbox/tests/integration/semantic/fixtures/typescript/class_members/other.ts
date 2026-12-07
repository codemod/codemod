import { Svc, Repo } from "./svc";

export class Sub extends Svc {
  bump() {
    this.count = this.total;
    this.save();
  }
}

export class Shadow extends Svc {
  count = 10;
  read() {
    return this.count;
  }
}

const s = new Svc(new Repo(), "a");
s.save();
s.count;

export function use(other: Svc, anything: any) {
  other.count;
  anything.count;
  return other.total;
}

new Sub(new Repo(), "b").count;
