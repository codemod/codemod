export class Repo {
  find(id: string) {
    return "repo";
  }
}

export interface IRepo {
  find(id: string): string;
}

export class SqlRepo implements IRepo {
  find(id: string) {
    return "sql";
  }
}

export class Box<T> {
  v: T;
  constructor(v: T) {
    this.v = v;
  }
}

export class Other {
  find(id: string) {
    return "other";
  }
}
