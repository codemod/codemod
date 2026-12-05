/**
 * Generates node builders from tree-sitter grammars.
 *
 * For each language this reads the grammar's `grammar.json` (the rule tree:
 * token order, fields, alternatives) and `node-types.json` (supertypes, which
 * kinds are leaves, the kinds each field accepts) from the grammar crate that
 * Cargo resolves for this workspace, and writes
 * `src/ast_grep/builders/tables/<lang>.json`: the rules in a compact tuple
 * form, with the facts about kinds that `builders.ts` reads at run time
 * behind `root.builder`. For a language whose node types the npm package
 * ships (`crates/cli/npm/types/langs/<lang>.d.ts`), it also writes the
 * builders' types at the end of that file (`builder-types.mts`).
 *
 * Run from the repository root:
 *   node crates/codemod-sandbox/scripts/generate-builders.mts
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { BUILDERS_MARKER, builderTypes, type Table } from "./builder-types.mts";

interface LanguageSource {
  /** Output name: the language's name as hosts report it, lowercased (`csharp`). */
  name: string;
  /** Cargo package that ships the grammar. */
  crate: string;
  /** Folder inside the crate that holds `grammar.json` and `node-types.json`. */
  srcDir: string;
}

/**
 * The languages built into the CLI (ast-grep's `SupportLang`), with the
 * grammar each one parses with.
 */
const LANGUAGES: LanguageSource[] = [
  { name: "bash", crate: "tree-sitter-bash", srcDir: "src" },
  { name: "c", crate: "tree-sitter-c", srcDir: "src" },
  { name: "cpp", crate: "tree-sitter-cpp", srcDir: "src" },
  { name: "csharp", crate: "tree-sitter-c-sharp", srcDir: "src" },
  { name: "css", crate: "tree-sitter-css", srcDir: "src" },
  { name: "dart", crate: "tree-sitter-dart", srcDir: "src" },
  { name: "elixir", crate: "tree-sitter-elixir", srcDir: "src" },
  { name: "go", crate: "tree-sitter-go", srcDir: "src" },
  { name: "haskell", crate: "tree-sitter-haskell", srcDir: "src" },
  { name: "hcl", crate: "tree-sitter-hcl", srcDir: "src" },
  { name: "html", crate: "tree-sitter-html", srcDir: "src" },
  { name: "java", crate: "tree-sitter-java", srcDir: "src" },
  { name: "javascript", crate: "tree-sitter-javascript", srcDir: "src" },
  { name: "json", crate: "tree-sitter-json", srcDir: "src" },
  { name: "kotlin", crate: "tree-sitter-kotlin-sg", srcDir: "src" },
  { name: "lua", crate: "tree-sitter-lua", srcDir: "src" },
  { name: "markdown", crate: "tree-sitter-md", srcDir: "tree-sitter-markdown/src" },
  { name: "nix", crate: "tree-sitter-nix", srcDir: "src" },
  { name: "php", crate: "tree-sitter-php", srcDir: "php_only/src" },
  { name: "python", crate: "tree-sitter-python", srcDir: "src" },
  { name: "ruby", crate: "tree-sitter-ruby", srcDir: "src" },
  { name: "rust", crate: "tree-sitter-rust", srcDir: "src" },
  { name: "scala", crate: "tree-sitter-scala", srcDir: "src" },
  { name: "solidity", crate: "tree-sitter-solidity", srcDir: "src" },
  { name: "swift", crate: "tree-sitter-swift", srcDir: "src" },
  { name: "tsx", crate: "tree-sitter-typescript", srcDir: "tsx/src" },
  { name: "typescript", crate: "tree-sitter-typescript", srcDir: "typescript/src" },
  { name: "yaml", crate: "tree-sitter-yaml", srcDir: "src" },
];

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "..", "..", "..");
const outDir = join(here, "..", "src", "ast_grep", "builders", "tables");
const langsDir = join(repoRoot, "crates", "cli", "npm", "types", "langs");
/** Languages whose types file has another name. */
const TYPES_FILE: Record<string, string> = { csharp: "c_sharp" };
/** Languages with a `string(value, options)` builder (`custom` in builders.ts). */
const CUSTOM_STRING = new Set(["javascript", "typescript", "tsx", "python"]);

// ---------------------------------------------------------------------------
// grammar.json and node-types.json shapes

type GrammarRule =
  | { type: "BLANK" }
  | { type: "STRING"; value: string }
  | { type: "PATTERN"; value: string; flags?: string }
  | { type: "SYMBOL"; name: string }
  | { type: "SEQ" | "CHOICE"; members: GrammarRule[] }
  | { type: "REPEAT" | "REPEAT1" | "TOKEN" | "IMMEDIATE_TOKEN"; content: GrammarRule }
  | {
      type: "PREC" | "PREC_LEFT" | "PREC_RIGHT" | "PREC_DYNAMIC";
      value: unknown;
      content: GrammarRule;
    }
  | { type: "FIELD"; name: string; content: GrammarRule }
  | { type: "ALIAS"; content: GrammarRule; named: boolean; value: string }
  | { type: "RESERVED"; content: GrammarRule; context_name: string };

interface Grammar {
  name: string;
  rules: Record<string, GrammarRule>;
  externals: GrammarRule[];
  supertypes?: string[];
}

interface NodeTypeRef {
  type: string;
  named: boolean;
}
interface NodeTypeChildren {
  multiple: boolean;
  required: boolean;
  types: NodeTypeRef[];
}
interface NodeTypeEntry {
  type: string;
  named: boolean;
  subtypes?: NodeTypeRef[];
  fields?: Record<string, NodeTypeChildren>;
  children?: NodeTypeChildren;
}

// ---------------------------------------------------------------------------
// Compact rule form. Must match `Rule` in src/ast_grep/builders/builders.ts.

type Rule =
  | [0, string] // STRING
  | [1, string] // SYMBOL
  | [2, Rule[]] // SEQ
  | [3, Rule[]] // CHOICE
  | [4, Rule] // REPEAT
  | [5, Rule] // REPEAT1
  | [6, string, Rule] // FIELD
  | [7, Rule, 0 | 1, string] // ALIAS (content, named, value)
  | [8] // BLANK
  | [9, string]; // PATTERN (a token's regex)

function compact(rule: GrammarRule): Rule {
  switch (rule.type) {
    case "BLANK":
      return [8];
    case "STRING":
      return [0, rule.value];
    case "PATTERN":
      return [9, rule.value];
    case "SYMBOL":
      return [1, rule.name];
    case "SEQ": {
      const members = rule.members.map(compact);
      return members.length === 1 ? members[0]! : [2, members];
    }
    case "CHOICE": {
      const members = rule.members.map(compact);
      return members.length === 1 ? members[0]! : [3, members];
    }
    case "REPEAT":
      return [4, compact(rule.content)];
    case "REPEAT1":
      return [5, compact(rule.content)];
    case "FIELD":
      return [6, rule.name, compact(rule.content)];
    case "ALIAS":
      return [7, compact(rule.content), rule.named ? 1 : 0, rule.value];
    // Precedence and tokenization only matter to the parser. Text comes out
    // the same, so the builder keeps only what they wrap.
    case "TOKEN":
    case "IMMEDIATE_TOKEN":
    case "PREC":
    case "PREC_LEFT":
    case "PREC_RIGHT":
    case "PREC_DYNAMIC":
    case "RESERVED":
      return compact(rule.content);
  }
}

// ---------------------------------------------------------------------------
// Hidden rules (`_name`) are inlined, as the runtime does.

interface Analysis {
  rules: Record<string, Rule>;
  supertypes: Set<string>;
  externals: Set<string>;
}

function isHiddenRule(a: Analysis, name: string): boolean {
  return (
    name.startsWith("_") && !a.supertypes.has(name) && !a.externals.has(name) && name in a.rules
  );
}

// ---------------------------------------------------------------------------
// Output

function generate(
  lang: LanguageSource,
  crateDir: string,
): { json: string; table: Table; nodeTypes: NodeTypeEntry[] } {
  const grammar: Grammar = JSON.parse(
    readFileSync(join(crateDir, lang.srcDir, "grammar.json"), "utf8"),
  );
  const nodeTypes: NodeTypeEntry[] = JSON.parse(
    readFileSync(join(crateDir, lang.srcDir, "node-types.json"), "utf8"),
  );

  const rules: Record<string, Rule> = {};
  for (const [name, rule] of Object.entries(grammar.rules)) rules[name] = compact(rule);

  // Named aliases create node kinds that have no rule of their own
  // (`property_identifier` is `identifier` printed under another name), and
  // other forms of kinds that have one (Ruby's `call` is also `_call`, a
  // call with no arguments).
  const aliases: Record<string, Rule> = {};
  const alternatives: Record<string, Rule[]> = {};
  const findAliases = (rule: Rule) => {
    switch (rule[0]) {
      case 2:
      case 3:
        rule[1].forEach(findAliases);
        break;
      case 4:
      case 5:
        findAliases(rule[1]);
        break;
      case 6:
        findAliases(rule[2]);
        break;
      case 7:
        if (rule[2] === 1 && !(rule[3] in rules) && !(rule[3] in aliases)) {
          aliases[rule[3]] = rule[1];
        } else if (rule[2] === 1 && rule[3] in rules) {
          const self = rule[1][0] === 1 && rule[1][1] === rule[3];
          if (!Object.hasOwn(alternatives, rule[3])) alternatives[rule[3]] = [];
          const known = alternatives[rule[3]]!;
          if (!self && !known.some((r) => JSON.stringify(r) === JSON.stringify(rule[1]))) {
            known.push(rule[1]);
          }
        }
        findAliases(rule[1]);
        break;
      default:
        break;
    }
  };
  Object.values(rules).forEach(findAliases);

  const externals = grammar.externals
    .filter((e): e is { type: "SYMBOL"; name: string } => e.type === "SYMBOL")
    .map((e) => e.name);

  const subtypes: Record<string, string[]> = {};
  const leaves: string[] = [];
  const byKind = new Map<string, NodeTypeEntry>();
  for (const entry of nodeTypes) {
    if (!entry.named) continue;
    byKind.set(entry.type, entry);
    if (entry.subtypes) {
      subtypes[entry.type] = entry.subtypes.filter((s) => s.named).map((s) => s.type);
    } else if (!entry.children && Object.keys(entry.fields ?? {}).length === 0) {
      leaves.push(entry.type);
    }
  }

  const analysis: Analysis = {
    rules,
    supertypes: new Set([...(grammar.supertypes ?? []), ...Object.keys(subtypes)]),
    externals: new Set(externals),
  };

  // Kinds a builder can make with no input, so a required field of that kind
  // may be left out (`parameters` defaults to `()`).
  const emptyKinds = new Set<string>();
  const canBeEmpty = (rule: Rule, seen: Set<string>): boolean => {
    switch (rule[0]) {
      case 0:
      case 8:
      case 4:
        return true;
      case 9:
        return false;
      case 1:
        if (isHiddenRule(analysis, rule[1]) && !seen.has(rule[1])) {
          seen.add(rule[1]);
          return canBeEmpty(rules[rule[1]]!, seen);
        }
        return false;
      case 2:
        return rule[1].every((m) => canBeEmpty(m, seen));
      case 3:
        return rule[1].some((m) => canBeEmpty(m, seen));
      case 5:
        return canBeEmpty(rule[1], seen);
      case 6:
        return defaultableContent(rule[2]);
      case 7:
        return rule[2] === 0;
    }
  };
  const defaultableContent = (rule: Rule): boolean => {
    if (rule[0] === 1) return emptyKinds.has(rule[1]);
    if (rule[0] === 3) return rule[1].some(defaultableContent);
    return false;
  };
  // Only empty containers (`()`, `{}`, `[]`, `<>`) are filled in. An empty
  // string literal or template is valid code but never a sensible default.
  const firstToken = (rule: Rule): string | null => {
    switch (rule[0]) {
      case 0:
        return rule[1];
      case 2:
        return rule[1].length ? firstToken(rule[1][0]!) : null;
      default:
        return null;
    }
  };
  const OPENERS = new Set(["(", "[", "{", "<"]);
  for (let changed = true; changed; ) {
    changed = false;
    for (const [name, rule] of Object.entries(rules)) {
      if (name.startsWith("_") || emptyKinds.has(name) || leaves.includes(name)) continue;
      if (!OPENERS.has(firstToken(rule) ?? "")) continue;
      if (canBeEmpty(rule, new Set())) {
        emptyKinds.add(name);
        changed = true;
      }
    }
  }

  const table = {
    name: grammar.name,
    // The first rule is the grammar's start rule: the root of every file.
    root: Object.keys(grammar.rules)[0],
    rules,
    aliases,
    alternatives,
    supertypes: subtypes,
    leaves,
    externals,
    emptyKinds: [...emptyKinds].sort(),
  };
  return { json: `${JSON.stringify(table)}\n`, table, nodeTypes };
}

/** Writes the builders' types at the end of the language's types file, if it has one. */
function writeTypes(lang: LanguageSource, table: Table, nodeTypes: NodeTypeEntry[]): string | null {
  const file = join(langsDir, `${TYPES_FILE[lang.name] ?? lang.name}.d.ts`);
  if (!existsSync(file)) return null;
  const text = readFileSync(file, "utf8");
  const typesName = /^type (\w+) = /m.exec(text)?.[1];
  if (!typesName) throw new Error(`${file} has no node types`);
  const marker = text.indexOf(BUILDERS_MARKER);
  const head = (marker >= 0 ? text.slice(0, marker) : text)
    .replace(new RegExp(`^export default ${typesName};\\s*$`, "m"), "")
    .trimEnd();
  const types = builderTypes(table, nodeTypes, {
    typesName,
    customString: CUSTOM_STRING.has(lang.name),
  });
  writeFileSync(file, `${head}\n\n${types}`);
  return file;
}

// ---------------------------------------------------------------------------

function crateDirs(): Map<string, string> {
  const metadata = JSON.parse(
    execFileSync("cargo", ["metadata", "--format-version", "1"], {
      cwd: repoRoot,
      encoding: "utf8",
      maxBuffer: 256 * 1024 * 1024,
    }),
  ) as {
    packages: { id: string; name: string; manifest_path: string }[];
    resolve: { nodes: { id: string }[] };
  };
  const resolved = new Set(metadata.resolve.nodes.map((n) => n.id));
  const dirs = new Map<string, string>();
  for (const pkg of metadata.packages) {
    if (resolved.has(pkg.id)) dirs.set(pkg.name, dirname(pkg.manifest_path));
  }
  return dirs;
}

const dirs = crateDirs();
mkdirSync(outDir, { recursive: true });
const typeFiles: string[] = [];
for (const lang of LANGUAGES) {
  const crateDir = dirs.get(lang.crate);
  if (!crateDir) throw new Error(`${lang.crate} is not a dependency of this workspace`);
  const file = join(outDir, `${lang.name}.json`);
  const { json, table, nodeTypes } = generate(lang, crateDir);
  writeFileSync(file, json);
  process.stdout.write(`wrote ${file}\n`);
  const types = writeTypes(lang, table, nodeTypes);
  if (types) {
    typeFiles.push(types);
    process.stdout.write(`wrote ${types}\n`);
  }
}
// The repository's formatter, so the files stay as `pnpm format` leaves them.
execFileSync("pnpm", ["exec", "oxfmt", ...typeFiles], { cwd: repoRoot, stdio: "ignore" });
