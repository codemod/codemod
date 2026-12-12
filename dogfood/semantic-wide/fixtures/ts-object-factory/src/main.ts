function freeze<T>(obj: T): Readonly<T> {
  return Object.freeze(obj);
}

export interface Factory {
  create(n: number): number;
}

export const Plain = {
  create(n: number) {
    return n + 1;
  },
};

export const Typed: Factory = {
  create(n) {
    return n + 2;
  },
};

export const Frozen: Factory = freeze<Factory>({
  create(n) {
    return n + 3;
  },
});

export const FrozenInfer = freeze({
  create(n: number) {
    return n + 4;
  },
});

Plain.create(1);
Typed.create(1);
Frozen.create(1);
FrozenInfer.create(1);
