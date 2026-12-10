export class Repo {
  save() {
    return 1;
  }
}

export function make(): Repo {
  return new Repo();
}

class Other {
  save() {
    return 2;
  }
}

export const other = new Other();

// Says nothing about what it returns: an unrelated save must not be found.
export function makeAny(): any {
  return {};
}
