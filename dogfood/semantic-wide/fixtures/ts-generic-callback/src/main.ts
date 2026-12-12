export class Ctx {
  registry = new Map<string, number>();
  lookup(k: string) {
    return this.registry.get(k);
  }
}

function plain(fn: (v: number, ctx: Ctx) => number) {
  return fn;
}

function generic<I>(fn: (v: I, ctx: Ctx) => number) {
  return fn;
}

function generic2<I, O>(check: (v: any) => v is I, fn: (v: I, ctx: Ctx) => O) {
  return { check, fn };
}

export const a = plain((v, ctx) => ctx.lookup("a") ?? v);
export const b = generic<number>((v, ctx) => ctx.lookup("b") ?? v);
export const c = generic((v: number, ctx) => ctx.lookup("c") ?? v);
export const d = generic2((v: any): v is number => typeof v === "number", (v, ctx) => ctx.lookup("d") ?? v);
plain((v, ctx) => ctx.lookup("e") ?? v);
new Ctx().lookup("f");
function named(ctx: Ctx) { return ctx.lookup("g"); }
