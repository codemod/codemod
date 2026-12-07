export class Svc {
  label = "default";
  limit: number;

  setLimit(n: number) {
    this.limit = n;
  }

  run() {
    return [this.limit, this.label];
  }
}

export class Sibling {
  limit = 99;
  show() {
    return this.limit;
  }
}
