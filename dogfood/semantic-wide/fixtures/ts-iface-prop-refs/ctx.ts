export interface Ctx {
  tryUse: () => number | null;
  get(): number;
}

export function make(): Ctx {
  return {
    tryUse: () => {
      return 1;
    },
    get() {
      return 2;
    },
  };
}

export function makePlain() {
  return {
    tryUse: () => {
      return 3;
    },
  };
}
