import { agent, ask, choice, yesNo } from "codemod/ai";

export const asking = (path: string) =>
  ask(path, { questions: { ok: yesNo("Is it fine?"), kind: choice(["a", "b"]) } });

export const handing = agent("Fix the tests", { agent: "codex", autonomy: "read-only" });
