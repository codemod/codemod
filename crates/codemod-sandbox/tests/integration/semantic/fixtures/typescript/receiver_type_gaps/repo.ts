export class Repo {
  static shared: Repo;
  find(id: string) {
    return "repo";
  }
  static create(): Repo {
    return Repo.shared;
  }
}

export class Other {
  static shared: Other;
  find(id: string) {
    return "other";
  }
}

export class Box<T> {
  v: T;
  constructor(v: T) {
    this.v = v;
  }
}
export class Mid<T> extends Box<T> {}
export class RepoBox extends Mid<Repo> {}
export class Raw extends Box {}

export async function loadRepo(): Promise<Repo> {
  return Repo.shared;
}

export function either(flag: boolean) {
  return flag ? Repo.shared : Other.shared;
}
