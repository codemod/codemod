// node patch-workflow.mjs <in workflow.ts> <out workflow.ts>
// Adds the opt-in prefilter (--param prefilter=on) to pqc-audit 2.0.1.
//
// With it, step 2b picks the files that can hold a finding: candidates (a
// modeled module import, a public-key API token, or a scan-crypto candidate
// line), minus minified bundles. It then takes the closure 2 caller hops (and
// 1 import hop) out when that fits the budget (--param prefilterBudget, 3000
// files by default), else the candidates alone (--param prefilterHops=0|2
// forces one). The semantic steps visit only those files with
// `semanticScope: "selection"` (codemod 2.2.2+), so their whole-workspace
// lookups read only them too. The choice is recorded in the report
// (coverage.prefilter in findings.json, and under "What this audit does not
// do" in REPORT.md). See PREFILTER.md.
import fs from "node:fs";
import path from "node:path";

const here = path.dirname(new URL(import.meta.url).pathname);
const [, , input, output] = process.argv;
let src = fs.readFileSync(input, "utf8");
const core = fs.readFileSync(path.join(here, "prefilter-core.js"), "utf8");
const GENERIC = new Set(["express", "hono", "next", "fs", "fs/promises"]);
const modules = [
  ...new Set(
    [...src.matchAll(/modules: \[([^\]]*)\]/g)].flatMap((m) =>
      [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]),
    ),
  ),
]
  .filter((m) => !GENERIC.has(m))
  .sort();

const replaceOnce = (from, to) => {
  const i = src.indexOf(from);
  if (i < 0 || src.indexOf(from, i + 1) >= 0)
    throw new Error(`anchor not unique: ${from.slice(0, 80)}`);
  src = src.slice(0, i) + to + src.slice(i + from.length);
};

// 1. Helpers before the workflow function.
replaceOnce(
  "async function pqcAudit(ctx) {",
  `${core}
/** Modeled modules (every model's \`modules\`, minus frameworks and fs), for the prefilter. */
const PREFILTER_MODULES = ${JSON.stringify(modules)};
const prefilterModules = () => ({ js: PREFILTER_MODULES, rust: PREFILTER_MODULES.map((m) => m.replace(/-/g, "_")).filter((m) => /^[a-z][a-z0-9_]*$/.test(m)), py: PREFILTER_MODULES });
/** Files where the Express, Hono, Next.js and Koa models can find an entry point. */
const FRAMEWORK_SPEC = /["'\`](?:express|hono|next|koa|@koa\\/router|koa-router|@hono\\/[^"'\`]+|next\\/[^"'\`]+|express-[^"'\`]+)["'\`]/;
const FRAMEWORK_HINT = /\\.(?:get|post|put|patch|delete|del|all|use|route|options|head)\\s*\\(\\s*["'\`/]|\\bnew\\s+(?:Koa|Hono|Router)\\b|["']use server["']|\\bexport\\s+(?:async\\s+)?(?:function|const)\\s+(?:GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS|middleware|generateMetadata|getServerSideProps)\\b|\\bexport\\s+default\\b/;
const isFrameworkFile = (path, text) => /(^|\\/)(?:middleware|proxy|instrumentation)\\.[cm]?[jt]sx?$|(^|\\/)(?:app|pages)\\//.test(path) || FRAMEWORK_SPEC.test(text) || FRAMEWORK_HINT.test(text);
async function pqcAudit(ctx) {`,
);

// 2. After step 2: the opt-in prefilter step.
replaceOnce(
  `	const scriptGlobs = [
		...tsGlobs,
		...tsxGlobs,
		...jsGlobs
	];
	const fullTestScan`,
  `	const prefilterOn = p$31.prefilter === true || p$31.prefilter === "true" || p$31.prefilter === "on";
	const prefilterBudget = Number(p$31.prefilterBudget ?? 3e3) || 3e3;
	const prefilterForced = p$31.prefilterHops === void 0 ? null : Number(p$31.prefilterHops) || 0;
	const prefilter = prefilterOn ? await step("2b · Prefilter (opt-in): files that can hold a finding, and framework files", () => {
		const code = listing.all.filter((file) => /\\.(?:[cm]?[jt]sx?|rs|py)$/.test(file) && !IGNORED_DIR.test(file));
		const texts = [];
		const minified = [];
		const skipMinified = p$31.prefilterMinified !== "keep";
		for (const file of code) {
			try {
				const text$1 = files.read(file);
				if (text$1.length > 2e6) continue;
				// Minified bundles (a line over 5,000 characters in a file over
				// 100 KB, or *.min.js): built third-party code, kept out of the
				// semantic steps (one costs more than thousands of source files).
				if (skipMinified && (/\\.min\\.[cm]?js$/.test(file) || text$1.length > 1e5 && text$1.split("\\n").some((line) => line.length > 5e3))) {
					minified.push(file);
					continue;
				}
				texts.push({ path: file, text: text$1 });
			} catch {}
		}
		const useScan = p$31.prefilterScan !== "off" && p$31.prefilterScan !== false && p$31.prefilterScan !== "false";
		const scanCandidates = !useScan ? [] : text.outputs.filter((output) => output.candidates.length && /\\.(?:[cm]?[jt]sx?|rs|py)$/.test(output.file)).map((output) => output.file);
		const packages = [];
		const cargoDirs = [];
		const crateNames = [];
		for (const file of listing.all) {
			if (IGNORED_DIR.test(file)) continue;
			const dir = file.includes("/") ? file.slice(0, file.lastIndexOf("/")) : "";
			try {
				if (/(^|\\/)package\\.json$/.test(file)) {
					const name$1 = JSON.parse(files.read(file)).name;
					if (typeof name$1 === "string") packages.push({ dir, name: name$1 });
				} else if (/(^|\\/)Cargo\\.toml$/.test(file)) {
					cargoDirs.push(dir);
					const m = /\\[package\\][^[]*?\\bname\\s*=\\s*"([^"]+)"/s.exec(files.read(file));
					if (m) crateNames.push({ dir, name: m[1] });
				}
			} catch {}
		}
		const minifiedSet = new Set(minified);
		const hops = prefilterForced ?? 2;
		const res = pqcPrefilter(texts, { modules: prefilterModules(), extraCandidates: scanCandidates.filter((file) => !minifiedSet.has(file)), packages, cargoDirs, crateNames, callerHops: hops, importHops: Math.min(hops, 1) });
		// The closure when it fits the budget (or was asked for), else the candidates alone.
		const closure = hops > 0 && (prefilterForced !== null || res.closure.length <= prefilterBudget);
		const chosen = closure ? res.closure : res.candidates;
		const mode = closure ? "closure (" + hops + " caller hops)" : "candidates";
		const why = prefilterForced !== null ? "asked for with prefilterHops" : closure ? "within the budget of " + prefilterBudget + " files" : "the " + hops + "-hop closure, " + res.closure.length + " files, is over the budget of " + prefilterBudget;
		const framework = texts.filter((f) => /\\.[cm]?[jt]sx?$/.test(f.path) && isFrameworkFile(f.path, f.text)).map((f) => f.path);
		return {
			files: chosen,
			framework,
			report: { mode, why, budget: prefilterBudget, codeFiles: texts.length, candidates: res.candidates.length, scanCandidates: scanCandidates.length, closure: res.closure.length, selected: chosen.length, frameworkFiles: framework.length, minifiedSkipped: minified.length, hops: res.hops }
		};
	}) : null;
	const only = (globs) => prefilter ? prefilter.files.filter((file) => globs.some((glob) => matchesExt(glob, file))) : globs;
	const matchesExt = (glob, file) => {
		const m = /\\*\\.(\\{[^}]+\\}|[\\w]+)$/.exec(glob);
		if (!m) return false;
		const exts = m[1].startsWith("{") ? m[1].slice(1, -1).split(",") : [m[1]];
		return exts.some((ext) => file.endsWith(\`.\${ext}\`));
	};
	const scriptGlobs = [
		...tsGlobs,
		...tsxGlobs,
		...jsGlobs
	];
	const fullTestScan`,
);

// 3. Narrow the semantic steps' includes.
replaceOnce(
  `	const frameworkFiles = scriptGlobs.length ? (await step("3-pre · Framework entry points and Koa middleware context flow", forEachFile({
		include: scriptGlobs,`,
  `	const frameworkFiles = scriptGlobs.length ? (await step("3-pre · Framework entry points and Koa middleware context flow", forEachFile({
		include: prefilter ? prefilter.framework.filter((file) => scriptGlobs.some((glob) => matchesExt(glob, file))) : scriptGlobs,
		...(prefilter ? { semanticScope: "selection" } : {}),`,
);
replaceOnce(
  `	const scripts = scriptGlobs.length ? await step("3 · TypeScript, TSX, JavaScript: library crypto facts by symbols, dataflow, callGraph, entryPoints", forEachFile({
		include: scriptGlobs,`,
  `	const scripts = scriptGlobs.length ? await step("3 · TypeScript, TSX, JavaScript: library crypto facts by symbols, dataflow, callGraph, entryPoints", forEachFile({
		include: only(scriptGlobs),
		...(prefilter ? { semanticScope: "selection" } : {}),`,
);
replaceOnce(
  `	const reexports = rustGlobs.length ? (await step("3d-pre · Rust: pub use re-exports of modeled crates", forEachFile({
		include: rustGlobs,`,
  `	const reexports = rustGlobs.length ? (await step("3d-pre · Rust: pub use re-exports of modeled crates", forEachFile({
		include: only(rustGlobs),
		...(prefilter ? { semanticScope: "selection" } : {}),`,
);
replaceOnce(
  `	const rust = rustGlobs.length ? await step("3d · Rust: modeled crate uses, header reads (types, symbols, callGraph)", forEachFile({
		include: rustGlobs,`,
  `	const rust = rustGlobs.length ? await step("3d · Rust: modeled crate uses, header reads (types, symbols, callGraph)", forEachFile({
		include: only(rustGlobs),
		...(prefilter ? { semanticScope: "selection" } : {}),`,
);
replaceOnce(
  `	const python = pyGlobs.length ? await step("3e · Python: PyPI crypto facts by symbols, dataflow and callGraph", forEachFile({
		include: pyGlobs,`,
  `	const python = pyGlobs.length ? await step("3e · Python: PyPI crypto facts by symbols, dataflow and callGraph", forEachFile({
		include: only(pyGlobs),
		...(prefilter ? { semanticScope: "selection" } : {}),`,
);
// 4. With the prefilter, JS/TS tests are handed to 3-pre and 3 (so a bounded
// workspace still indexes them: wrapper call sites and test callers live
// there) but skipped by the callbacks, as the test excludes did.
replaceOnce(
  `	const scriptExclude = fullTestScan ? exclude : [...exclude, ...TEST_SCRIPT_GLOBS];`,
  `	const scriptExclude = fullTestScan || prefilter ? exclude : [...exclude, ...TEST_SCRIPT_GLOBS];
	const skipTests = Boolean(prefilter) && !fullTestScan;`,
);
replaceOnce(
  `	}, (file) => {
		const language = jsLanguage(file.path);
		const versions$2 = securityFacts().declaredFor(listing.manifests, file.path);`,
  `	}, (file) => {
		if (skipTests && isTestPath(file.path)) return void 0;
		const language = jsLanguage(file.path);
		const versions$2 = securityFacts().declaredFor(listing.manifests, file.path);`,
);
replaceOnce(
  `	}, async (file) => {
		const language = jsLanguage(file.path);
		const libraries = librariesFor(listing.manifests, file.path);`,
  `	}, async (file) => {
		if (skipTests && isTestPath(file.path)) return void 0;
		const language = jsLanguage(file.path);
		const libraries = librariesFor(listing.manifests, file.path);`,
);
// 5. Record what the prefilter chose: coverage.prefilter (findings.json) and a
// line under "What this audit does not do" (REPORT.md).
replaceOnce(
  `			notRun: tests.outputs.length || tests.failures.length ? [...NOT_RUN, TEST_SCAN_LIMIT] : NOT_RUN
		});`,
  `			notRun: [...(tests.outputs.length || tests.failures.length ? [...NOT_RUN, TEST_SCAN_LIMIT] : NOT_RUN), ...(prefilter ? [\`prefilter (--param prefilter=on): the semantic steps read \${prefilter.report.selected} of \${prefilter.report.codeFiles} code files, \${prefilter.report.mode} (\${prefilter.report.why}); \${prefilter.report.minifiedSkipped} minified bundle(s) skipped. A use or caller in another file is not seen\${prefilter.report.mode === "candidates" ? ", so reach and wrapper call sites outside the candidates may be missing" : ""}\`] : [])]
		});
		if (prefilter) assembled.coverage.prefilter = prefilter.report;`,
);
fs.writeFileSync(output, src);
console.log(`patched: ${modules.length} modules`);
