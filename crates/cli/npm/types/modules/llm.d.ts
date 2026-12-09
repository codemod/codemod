/**
 * Codemod 1.x's `codemod:llm`, which 1.x jssg transforms still import: the
 * CLI keeps it for them.
 *
 * @deprecated `generate` moved to `codemod/ai`: `import { generate } from "codemod/ai"`.
 */
declare module "codemod:llm" {
  import type { LlmRequest, LlmResponse } from "codemod:ai";

  export type { LlmRequest, LlmResponse };

  /**
   * @deprecated Moved to `codemod/ai`: `import { generate } from "codemod/ai"`.
   */
  export function generate(request: LlmRequest): Promise<LlmResponse>;

  /** @deprecated Moved to `codemod/ai`: `import { generate } from "codemod/ai"`. */
  export default generate;
}
