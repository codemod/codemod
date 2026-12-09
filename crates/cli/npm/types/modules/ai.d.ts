// `codemod/ai`: AI steps and questions, all experimental.
//
// - `agent` hands a prompt to a coding agent, as a step of the workflow body.
// - `ask` asks a decision model (TypeSafe's System One by default, or
//   OpenAI's Decisions API) typed questions about a file, with the files it
//   imports as context, inside `forEachFile` callbacks and function steps.
//   `yesNo`, `choice`, `number` and `list` build its questions; they are
//   plain data and work anywhere.
//
// - `generate` asks the engine's LLM client for text (it was `codemod/llm`).
//
// A run whose workflow calls `ask` sends files to the model, so it needs
// `--allow-ai` (or a yes when asked) and a key. Importing only `agent` or the
// question builders needs neither.

declare module "codemod:ai" {
  import type { JsonValue, Task } from "codemod:workflow";

  /** Option names, or names to descriptions (`null` for none). */
  type OptionsOf<O extends string> = readonly O[] | { readonly [K in O]: string | null };

  /** @experimental */
  export interface YesNoQuestion {
    readonly type: "yesNo";
    readonly instructions: string;
    readonly yes?: string;
    readonly no?: string;
    readonly threshold?: number;
  }

  /** @experimental */
  export interface ChoiceQuestion<O extends string = string> {
    readonly type: "choice";
    readonly instructions?: string;
    readonly options: readonly { readonly name: O; readonly description?: string }[];
  }

  /** @experimental */
  export interface NumberQuestion {
    readonly type: "number";
    readonly instructions: string;
    readonly min: number;
    readonly max: number;
    readonly levels?: readonly string[];
  }

  /** @experimental */
  export interface ListQuestion<O extends string = string> {
    readonly type: "list";
    readonly instructions: string;
    readonly options: readonly { readonly name: O; readonly description?: string }[];
    readonly threshold?: number;
  }

  /** @experimental */
  export type Question = YesNoQuestion | ChoiceQuestion | NumberQuestion | ListQuestion;

  /**
   * Questions by id; answers come back under the same ids.
   * @experimental
   */
  export type Questions = { readonly [id: string]: Question };

  /**
   * A yes/no question. The answer is `true` when the probability of yes is
   * at least `threshold` (default 0.5); `details` has the probability.
   * `yes` and `no` say what counts as each.
   * @experimental
   */
  export function yesNo(
    instructions: string,
    options?: { yes?: string; no?: string; threshold?: number },
  ): YesNoQuestion;

  /**
   * One of several options (2 to 255): `choice(["a", "b"])`, or with the
   * question and a description of each, `choice("Which?", { a: "When ...", b: null })`.
   * @experimental
   */
  export function choice<const O extends string>(options: OptionsOf<O>): ChoiceQuestion<O>;
  /** @experimental */
  export function choice<const O extends string>(
    instructions: string,
    options: OptionsOf<O>,
  ): ChoiceQuestion<O>;

  /**
   * A whole number from `min` to `max` (2 to 10 of them), `levels` describing
   * each. The answer is the probability-weighted number, so it may fall
   * between two; `details.likeliest` is the likeliest one.
   * @experimental
   */
  export function number(
    instructions: string,
    range: { min: number; max: number; levels?: readonly string[] },
  ): NumberQuestion;

  /**
   * Which of the options (1 to 50) apply. Each is asked as a yes/no
   * question; the answer lists those at or above `threshold` (default 0.5).
   * @experimental
   */
  export function list<const O extends string>(
    instructions: string,
    options: OptionsOf<O>,
    settings?: { threshold?: number },
  ): ListQuestion<O>;

  /**
   * The typed answer to a question.
   * @experimental
   */
  export type Answer<Q> = Q extends YesNoQuestion
    ? boolean
    : Q extends ChoiceQuestion<infer O>
      ? O
      : Q extends NumberQuestion
        ? number
        : Q extends ListQuestion<infer O>
          ? O[]
          : never;

  /**
   * What the model said about a question besides its answer.
   * @experimental
   */
  export type Detail<Q> = Q extends YesNoQuestion
    ? { probability: number }
    : Q extends ChoiceQuestion<infer O>
      ? { probabilities: Record<O, number>; confidence: number }
      : Q extends NumberQuestion
        ? { probabilities: Record<string, number>; likeliest: number; confidence: number }
        : Q extends ListQuestion<infer O>
          ? { probabilities: Record<O, number> }
          : never;

  /** @experimental */
  export interface AskResult<Q extends Questions> {
    answers: { -readonly [K in keyof Q]: Answer<Q[K]> };
    details: { -readonly [K in keyof Q]: Detail<Q[K]> };
    /** The file, then every file shown with it, relative to the target. */
    context: string[];
    /** The provider that answered: `"systemone"` or `"openai"`. */
    provider: string;
    /** The model that answered, as the provider names it (`jev-1.13.0`). */
    model: string;
    /** Requests made (more than one when the model asked for more files) and tokens. */
    usage: { calls: number; inputTokens: number; outputTokens: number };
  }

  /** @experimental */
  export interface AskContext {
    /**
     * The files the file imports, followed through re-exports to the files
     * that define what it imports: `true` (the default) for those, a number
     * for that many levels of imports, `false` for none. JavaScript and
     * TypeScript files only.
     */
    imports?: boolean | number;
    /** The files of the target that import it: `true` for up to 10, or how many. Default `false`. */
    dependents?: boolean | number;
    /** More files to show, relative to the target. */
    extra?: readonly string[];
    /** Characters of context shown besides the file (default 100000); files past it are named, not shown. */
    limit?: number;
  }

  /** @experimental */
  export interface AskOptions<Q extends Questions> {
    questions: Q;
    context?: AskContext;
    /** Over the workflow's codemod.yaml, the user config and the environment. */
    provider?: "systemone" | "openai";
    model?: string;
    /**
     * Let the model ask for one more file, from the imports one level deeper
     * and the files that import this one, up to this many times (at most 5).
     * Each time is another request.
     */
    allowMoreContext?: number;
    /** How long one request may take: milliseconds, or `"30s"`. Default one minute. */
    timeout?: number | string;
  }

  /**
   * Ask the run's decision model `options.questions` about `file` (a
   * `forEachFile` file, or a path relative to the target). Works in
   * `forEachFile` callbacks and function steps, where the answers are
   * recorded with the step, so a resumed run does not ask again; elsewhere
   * it rejects.
   *
   * ```ts
   * const { answers } = await ask(file, {
   *   questions: {
   *     handlesErrors: yesNo("Does this file handle the errors its async calls can throw?"),
   *     smell: choice(["swallowed", "logged-only", "none"]),
   *   },
   * });
   * answers.handlesErrors; // boolean
   * answers.smell; // "swallowed" | "logged-only" | "none"
   * ```
   * @experimental
   */
  export function ask<const Q extends Questions>(
    file: string | { readonly path: string; readonly text?: string },
    options: AskOptions<Q>,
  ): Promise<AskResult<Q>>;

  /**
   * What a step's `ask()` calls used: `assessed` on a `forEachFile` or
   * function step's result.
   * @experimental
   */
  export interface AskUsage {
    /** Calls that were answered. */
    assessments: number;
    /** Requests to the decision model, more when it asked for more files. */
    calls: number;
    inputTokens: number;
    outputTokens: number;
  }

  // ── Coding agents ──────────────────────────────────────────────────────

  /**
   * Coding agents `agent(...)` can run, by id. Aliases such as `"claude"` work too.
   * @experimental
   */
  export type CodingAgent =
    | "claude-code"
    | "codex"
    | "cursor"
    | "gemini"
    | "antigravity"
    | "opencode"
    | "copilot"
    | "amp"
    | "qwen-code"
    | "goose"
    | "droid"
    | "kimi"
    | "crush"
    | "openclaw"
    | "aider"
    | "kiro"
    | "auggie"
    | "cline";

  /** @experimental */
  export interface AgentOptions {
    /**
     * The coding agent to run, which must be installed. Without one: the run's
     * agent (`--agent`, `LLM_AGENT`); the agent the workflow itself runs
     * inside, which gets the prompt back; one the person picks; or the
     * built-in agent when `LLM_API_KEY` is set.
     */
    agent?: CodingAgent | (string & {});
    /** Extra instructions for the agent. */
    systemPrompt?: string;
    /** A model name the agent understands. */
    model?: string;
    /**
     * `"full"` (default): edit files and run commands without asking.
     * `"read-only"`: the agent may look but not change anything. Agents that
     * cannot be held to that (see the agent table in the docs) fail the step
     * instead of running.
     */
    autonomy?: "full" | "read-only";
    /** Stop the agent after this many seconds. */
    timeoutSeconds?: number;
    /** Built-in agent only: the most tool-using steps it may take. */
    maxSteps?: number;
    /** Built-in agent only. */
    tools?: readonly string[];
    /** Built-in agent only. */
    endpoint?: string;
    /** Built-in agent only. */
    apiKey?: string;
    /** Built-in agent only. */
    llmProtocol?: string;
  }

  /** @experimental */
  export interface AgentUsage {
    inputTokens?: number;
    outputTokens?: number;
    costUsd?: number;
  }

  /** @experimental */
  export interface AgentResult {
    skipped?: true;
    /** The prompt went back to the coding agent this workflow runs inside (`true`), or nowhere (`false`). */
    handedOff?: boolean;
    /** The agent that ran the prompt (`"built-in"` for the built-in agent). */
    agent?: string;
    /** The agent's final answer. */
    result?: string | null;
    /** The agent's session, to continue it there. */
    sessionId?: string | null;
    model?: string | null;
    /** Tokens and cost, as far as the agent reports them. */
    usage?: AgentUsage | null;
    /** Structured output from the built-in agent. */
    data?: JsonValue;
  }

  /**
   * Hands a prompt to a coding agent. Only in the workflow body, as a step:
   * `await step("Fix the rest", agent("Fix the failing tests"))`. Elsewhere it throws.
   * @experimental
   */
  export function agent(prompt: string, options?: AgentOptions): Task<AgentResult>;

  /** What `generate` asks for. @experimental */
  export interface LlmRequest {
    prompt: string;
    systemPrompt?: string;
    outputSchema?: Record<string, unknown> | boolean;
    maxTokens?: number;
  }

  /** What `generate` answers. @experimental */
  export interface LlmResponse {
    output: string;
  }

  /**
   * Generate text through the engine-owned LLM client. It was `generate`
   * of `codemod/llm`.
   *
   * Provider credentials and model selection come from the engine. The engine
   * records provider-reported usage automatically; codemods never submit usage
   * telemetry themselves. It needs the `fetch` capability, and works inside
   * steps and callbacks only.
   * @experimental
   */
  export function generate(request: LlmRequest): Promise<LlmResponse>;
}
