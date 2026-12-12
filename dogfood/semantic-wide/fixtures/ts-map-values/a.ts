export class Task {
  run(): number {
    return 1;
  }
}

export class Bench {
  readonly #tasks: Map<string, Task> = new Map<string, Task>();
  readonly list: Task[] = [];

  runAll() {
    for (const task of this.#tasks.values()) {
      task.run();
    }
    for (const t of this.list) {
      t.run();
    }
    const m = new Map<string, Task>();
    for (const x of m.values()) {
      x.run();
    }
    const arr: Task[] = [];
    for (const y of arr) {
      y.run();
    }
  }
}
