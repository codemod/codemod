// Type tests for `codemod/ai`. Checked with `pnpm --filter codemod typecheck`;
// nothing here runs. The workflow is the example in the reference docs.

import { parse } from "codemod/ast-grep";
import {
  agent,
  ask,
  generate,
  type LlmResponse,
  choice,
  list,
  number,
  yesNo,
  type AskOptions,
  type AskResult,
} from "codemod/ai";
import { forEachFile, step } from "codemod/workflow";

type Equal<A, B> =
  (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
function expectType<T extends true>(_: T) {}

// Questions are data: define them once, at module level.
const QUESTIONS = {
  handlesErrors: yesNo("Does this file handle the errors its async calls can throw?"),
  smell: choice("Which error-handling smell fits it best?", {
    swallowed: "Errors are caught and dropped",
    "logged-only": "Errors are caught and only logged",
    none: null,
  }),
  risk: number("How risky is it to change this file's error handling?", { min: 1, max: 5 }),
  uses: list("Which of these does it use?", ["fetch", "fs", "database"]),
};

export default async function main() {
  // 1. Classify each file, with the files it imports as context.
  const classified = await step(
    "Classify error handling",
    forEachFile({ language: "typescript", concurrency: 4 }, async (file) => {
      const { answers, details, context, usage } = await ask(file, {
        questions: QUESTIONS,
        context: { imports: true, dependents: 3 },
        allowMoreContext: 1,
        timeout: "30s",
      });
      expectType<Equal<typeof answers.handlesErrors, boolean>>(true);
      expectType<Equal<typeof answers.smell, "swallowed" | "logged-only" | "none">>(true);
      expectType<Equal<typeof answers.risk, number>>(true);
      expectType<Equal<typeof answers.uses, ("fetch" | "fs" | "database")[]>>(true);
      expectType<
        Equal<
          typeof details.smell.probabilities,
          Record<"swallowed" | "logged-only" | "none", number>
        >
      >(true);
      expectType<Equal<typeof details.handlesErrors, { probability: number }>>(true);
      expectType<Equal<typeof context, string[]>>(true);
      expectType<Equal<typeof usage.calls, number>>(true);
      // @ts-expect-error not a question
      void answers.missing;
      return { path: file.path, smell: answers.smell, sure: details.smell.confidence > 0.8 };
    }),
  );
  expectType<
    Equal<(typeof classified.outputs)[number]["smell"], "swallowed" | "logged-only" | "none">
  >(true);
  // What the step's ask() calls used.
  expectType<Equal<NonNullable<typeof classified.assessed>["inputTokens"], number>>(true);

  // 2. Rewrite only the files that swallow errors, with ast-grep.
  const swallowing = classified.outputs
    .filter((output) => output.smell === "swallowed" && output.sure)
    .map((output) => output.path);
  await step(
    "Log swallowed errors",
    forEachFile({ include: swallowing, language: "typescript" }, (file) => {
      const root = parse(file).root();
      const edits = root
        .findAll({ rule: { pattern: "catch ($E) {}" } })
        .map((node) =>
          node.replace(
            `catch (${node.getMatch("E")?.text() ?? "error"}) { console.error(${node.getMatch("E")?.text() ?? "error"}); }`,
          ),
        );
      if (edits.length) file.write(root.commitEdits(edits));
    }),
  );

  // A function step may ask about a file by path; the choice may name the provider.
  const one = await step("One file", async () => {
    const { answers, model } = await ask("src/index.ts", {
      questions: { kind: choice(["library", "app"]) },
      provider: "openai",
      model: "gpt-6-luna",
      context: { imports: 2, extra: ["README.md"], limit: 50_000 },
    });
    return { kind: answers.kind, model };
  });
  expectType<Equal<(typeof one)["kind"], "library" | "app">>(true);

  // agent is a step of the body; its options and result are typed.
  const handed = await step("Fix the rest", agent("Fix the failing tests", { maxSteps: 5 }));
  expectType<Equal<typeof handed.handedOff, boolean | undefined>>(true);
  expectType<Equal<typeof handed.result, string | null | undefined>>(true);
  // @ts-expect-error autonomy is "full" or "read-only"
  void agent("x", { autonomy: "some" });

  // The option and result types are exported for helpers.
  const options: AskOptions<typeof QUESTIONS> = { questions: QUESTIONS };
  const asked: AskResult<typeof QUESTIONS> = await ask("a.ts", options);
  expectType<Equal<typeof asked.answers.risk, number>>(true);

  // @ts-expect-error only the two providers
  void ask("a.ts", { questions: QUESTIONS, provider: "gemini" });
  // @ts-expect-error a question is built with yesNo, choice, number or list
  void ask("a.ts", { questions: { ok: "Is it fine?" } });
}

// `generate`, which was `codemod/llm`, is part of `codemod/ai`.
export const generated: Promise<LlmResponse> = generate({ prompt: "Name this function" });
// @ts-expect-error a request needs a prompt.
void generate({ systemPrompt: "x" });
// Codemod 1.x transforms still get `codemod:llm` (deprecated).
import { generate as legacyGenerate } from "codemod:llm";
export const legacy: Promise<LlmResponse> = legacyGenerate({ prompt: "x" });
