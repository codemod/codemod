# Codemod cookbook

Everyday codebase questions and changes, each written once as a recipe: the problem, the grep/sed/read way and
what it gets wrong, a short workflow (or `execute`) program on the public 2.1 API, what it returns, and why it works.
The same files are the human docs, the Codemod MCP's instructions (a few recipes, compact) and its `api_docs`
tool (all of them, searchable by API, language and task). `apis.md` has short worked examples per API.

Examples are illustrative: they use the real 2.1 API names and are meant to be plausible and readable, not a test
suite. Recipes marked **proposed** use an API that doesn't exist yet; each says which part.

How much the semantic queries know depends on the language: strongest in TypeScript/JavaScript (references, call
graph, dataflow, types, module resolution), partial in Python (cross-module references and definitions, types
through ty, a thinner call graph), and mostly structural in Go, Java and Rust (patterns and syntax kinds; no
cross-file references yet).

| # | Recipe | Language | Task | Main APIs |
|---|---|---|---|---|
| 1 | [Every real call of a function](01-python-real-calls.md) | Python | find | `repo.callers`, `symbols().references` |
| 2 | [Which packages import lodash, and which functions](02-ts-monorepo-imports.md) | TS monorepo | find | `forEachFile` + reducer |
| 3 | [What a Go file does and calls](03-go-understand-handler.md) | Go | understand | `parse`, `findAll` |
| 4 | [Spring endpoints and the services they hit](04-java-spring-endpoints.md) | Java | understand | `forEachFile` + reducer |
| 5 | [Rename a prop on one React component](05-react-rename-prop.md) | TSX | change | `symbols().references`, `commitChanges` |
| 6 | [`objects.get` → `get_object_or_404` in views](06-django-get-object-or-404.md) | Python/Django | change | patterns, `commitEdits` |
| 7 | [Bump `actions/checkout` in every workflow](07-actions-checkout-v4.md) | YAML | change | `forEachFile`, `file.write` |
| 8 | [What breaks if a function can return null](08-ts-nullable-return.md) | TS | check | `callGraph`, `dataflow`, `languageServer` (**proposed** `diagnostics`) |
| 9 | [Typecheck only the touched files](09-typecheck-touched-files.md) | any | check | `languageServer` (**proposed** `diagnostics`), `repo.sh` |
| 10 | [Ignored errors (Go) and `unwrap()` (Rust)](10-go-rust-ignored-errors.md) | Go, Rust | structural | `astGrep` rules |
| 11 | [Does `req.query` reach a SQL string](11-express-query-to-sql.md) | TS/Express | dataflow | `dataflow`, `crawl` |
| 12 | [Which tests mock a module](12-tests-that-mock-a-module.md) | Jest/Vitest | tests | `symbols().importers` (kind `mock`) |
| 13 | [Promises nobody awaits](13-ts-unawaited-promises.md) | TS | check | `types().typeOf` |
| 14 | [Entry points, and which reach a function](14-entry-points-reaching-a-function.md) | TS/Express | understand | `entryPoints`, `crawl` |
| 15 | [Can I delete this export or file](15-can-i-delete-this-export.md) | TS library | check | `publicSpecifiers`, `hasTopLevelEffects` |
| 16 | [Where an object is mutated](16-where-an-object-is-mutated.md) | JS | understand | `mutations` |
| 17 | [Where a barrel import comes from; import it directly](17-resolve-barrel-import.md) | TS monorepo | change | `resolveExport`, `specifierFor`, `ensureImport` |
| 18 | [Next.js routes, server vs client, data loading](18-nextjs-routes-model.md) | Next.js 16 | understand | **proposed** framework model |
| 19 | [Every place TLS verification is off](19-tls-verification-off.md) | TS, Python | security | **proposed** security-facts model; rules today |
| 20 | [Crypto inventory: RSA/ECC with key sizes](20-crypto-inventory.md) | any | security | **proposed** crypto-inventory model; rules today |
| 21 | [Which calls change in a library's next major](21-library-major-upgrade.md) | TS, Python | migrate | `dependencies()`, `semver`, **proposed** API-diff model |
| 22 | [Is there already a codemod for this](22-is-there-a-codemod.md) | any | reuse | `codemod search`, `codemod()`; **proposed** registry in `api_docs` |
| 23 | [Run a published workflow](23-run-a-published-workflow.md) | any | reuse | `npx codemod@next`, `codemod()` |
| 24 | [Use a published model inside execute](24-use-a-published-model.md) | TS | reuse | **proposed** model packages from the registry |
| 25 | [Turn a one-off script into a published workflow](25-publish-a-one-off-script.md) | any | reuse | `emitWorkflow`, `codemod publish` |

The `repo.*` helpers (`repo.grep`, `repo.def`, `repo.refs`, `repo.callers`, `repo.outline`, `repo.read`,
`repo.edit`, `repo.sh`, …) exist in the Codemod MCP's `execute` today, as thin wrappers over `forEachFile` and the
semantic APIs; they are **proposed** as runtime APIs so the same code runs in a `workflow.ts`.
