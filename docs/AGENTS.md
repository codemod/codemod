# Documentation Rules

Docs are Mintlify MDX. Follow the existing navigation in `docs/docs.json` and the writing style in
`codemod-docs` skill.

## Content

- Write task-oriented docs that start with the user's goal and expected outcome.
- Keep terminology consistent with the CLI, JSSG, workflow, registry, and platform surfaces.
- Use Mintlify components only when they clarify the page: `Note`, `Tip`, `Warning`, `Info`, `Check`,
  `Steps`, `Tabs`, `AccordionGroup`, `RequestExample`, and `ResponseExample`.
- When adding or moving pages, update `docs/docs.json` in the same change.
- Mark an experimental page or section with the shared callout: `import Experimental from "/snippets/experimental.mdx";`
  then `<Experimental />` at the top of the page or section. For a whole page, also add `tag: "Experimental"`
  to its frontmatter so the sidebar shows the badge. Don't decide what is experimental in a docs change.
- Verify code snippets against current CLI names and package paths.

## Community docs ownership (CLI vs Workflow)

Keep these references MECE. Cross-link; do not copy full prose into both pages.

| Page | Owns |
|------|------|
| `community/cli/reference` | CLI commands and flags (`codemod workflow run/resume/…`), launcher, brief exit codes |
| `community/workflows/reference` | `workflow.ts` authoring API (`codemod/workflow`, `codemod/git`, `codemod/ai`, …) |
| `community/workflows/exit-codes` | Script-oriented exit-code detail |

Bridging behavior (approval trust model, resume rematch *why*) has one prose home—usually Workflow reference for author semantics, CLI for flag signatures—and a short pointer from the other. Do not reintroduce full flag catalogs in Workflow reference or full API dumps in CLI reference.

## Mintlify vs Wish skill-docs (MECE)

This tree is **human product documentation** only.

| Corpus | Location | Audience | Update when |
|--------|----------|----------|-------------|
| **Product docs (this tree)** | `docs/` in this repo | Humans | User-facing product/CLI behavior, concepts, how-tos |
| **Wish skill-docs** | `codemod-app` → `packages/modern-ai/src/global-chat/skill-docs/` | Wish (`load_skill`) | In-app agent SDK/tools, agent policy, embedded schemas |

- Do **not** document Wish internals here: `load_skill`, `execute` / `execute_server`, page SDK
  method lists, Zod dumps for chat tools, or agent consent/policy rules.
- A short product overview of Wish (what it is, when to open it) is fine — e.g.
  `docs/enterprise/codemod-agent.mdx`.
- Same product topic may appear in both corpora; keep concepts/how-tos here and agent contracts in
  `codemod-app` skill-docs. Do not paste skill-docs into Mintlify or Mintlify pages into skill-docs.

## End of development

Before claiming a change done:

1. If the change is user-facing (CLI/platform/product behavior or concepts), **update the matching
   Mintlify pages before claiming done**. Also update `docs/docs.json` when adding, removing,
   renaming, or moving pages.
2. If Wish / in-app agent contracts also changed, **heads-up the user** to update skill-docs in
   `codemod-app` — do not silently skip.
3. If no docs apply (internal/test-only, or Wish-only with no human surface), say so briefly.

Heads-up example:

> **Docs follow-up (`codemod-app` repo):** Update
> `packages/modern-ai/src/global-chat/skill-docs/` (and `skillRegistry` if needed). Open
> `codemod-app` or ask there so `wish-skill-docs` can be applied.
