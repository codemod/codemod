import { files } from "codemod/files";
import { Inline, Table, type Toml, tableName } from "./toml.ts";
import {
  Attr,
  Derived,
  Dict,
  FileText,
  Find,
  ModuleName,
  type Value,
  stringOf,
  stringsOf,
} from "./values.ts";

export interface Change {
  rule: string;
  line?: number;
  /** Why it was left for a person. */
  skipped?: string;
}

/** One `setup()` keyword, from setup.py or setup.cfg. */
export interface Arg {
  value: Value | undefined;
  from: "setup.py" | "setup.cfg";
  line: number;
}

export interface Built {
  tables: Table[];
  /** The lowest setuptools the new tables need. */
  setuptools: string;
  /** Keywords that stay where they are, with why. */
  kept: Map<string, string>;
  changes: Change[];
}

/** Keywords setuptools still needs from setup.py, and why they can't move. */
const STAY: Record<string, string> = {
  cmdclass: "custom-commands",
  ext_modules: "extension-modules",
  setup_requires: "setup-requires (list them in [build-system] requires)",
  tests_require: "tests-require (removed from setuptools)",
  test_suite: "test-suite (removed from setuptools)",
  dependency_links: "dependency-links (not supported by pip)",
  namespace_packages: "namespace-packages (deprecated)",
  data_files: "data-files (deprecated)",
  scripts: "script-files (deprecated)",
  options: "options",
  distclass: "custom-distribution",
  libraries: "c-libraries",
  use_scm_version: "setuptools-scm",
  use_2to3: "use-2to3",
  provides: "distutils-metadata",
  requires: "distutils-metadata",
  obsoletes: "distutils-metadata",
};

const SPDX = new Set([
  "0BSD",
  "AGPL-3.0-only",
  "AGPL-3.0-or-later",
  "Apache-2.0",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "BSL-1.0",
  "CC0-1.0",
  "EPL-2.0",
  "GPL-2.0-only",
  "GPL-2.0-or-later",
  "GPL-3.0-only",
  "GPL-3.0-or-later",
  "ISC",
  "LGPL-2.1-only",
  "LGPL-2.1-or-later",
  "LGPL-3.0-only",
  "LGPL-3.0-or-later",
  "MIT",
  "MIT-0",
  "MPL-2.0",
  "PSF-2.0",
  "Unlicense",
  "Zlib",
]);

const SPDX_ALIASES: Record<string, string> = {
  "mit license": "MIT",
  "the mit license": "MIT",
  "apache 2.0": "Apache-2.0",
  "apache-2": "Apache-2.0",
  "apache 2": "Apache-2.0",
  "apache license 2.0": "Apache-2.0",
  "apache license, version 2.0": "Apache-2.0",
  "apache software license 2.0": "Apache-2.0",
  "bsd 3-clause": "BSD-3-Clause",
  "bsd-3": "BSD-3-Clause",
  "3-clause bsd": "BSD-3-Clause",
  "bsd 2-clause": "BSD-2-Clause",
  "2-clause bsd": "BSD-2-Clause",
  "isc license": "ISC",
  "mpl 2.0": "MPL-2.0",
  "mozilla public license 2.0": "MPL-2.0",
  "the unlicense": "Unlicense",
};

const README_TYPES: Record<string, string> = {
  ".md": "text/markdown",
  ".markdown": "text/markdown",
  ".rst": "text/x-rst",
  ".txt": "text/plain",
};

/** Fields setuptools reads from `[project]`, in the order they are written. */
const PROJECT_ORDER = [
  "name",
  "version",
  "description",
  "readme",
  "requires-python",
  "license",
  "license-files",
  "authors",
  "maintainers",
  "keywords",
  "classifiers",
  "dependencies",
  "dynamic",
];

function extension(path: string): string {
  const match = /\.[^./]+$/.exec(path);
  return match ? match[0].toLowerCase() : "";
}

function lines(text: string): string[] {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"));
}

function dictOf(value: Value | undefined): Dict | undefined {
  const plain = value instanceof ModuleName ? value.value : value;
  return plain instanceof Dict ? plain : undefined;
}

/** A list of strings, or a string of lines (or commas, for setup.cfg-style lists). */
function listOf(value: Value | undefined, split: RegExp): string[] | undefined {
  const text = stringOf(value);
  if (text !== undefined)
    return text
      .split(split)
      .map((s) => s.trim())
      .filter(Boolean);
  return stringsOf(value)?.map((s) => s.trim());
}

/** The lowest Python 3 minor version a `python_requires` allows, when it says. */
function lowestPython(spec: string | undefined): number | undefined {
  if (!spec) return undefined;
  let lowest: number | undefined;
  for (const part of spec.split(",")) {
    const match = /^\s*(>=|>|~=|==)\s*(\d+)(?:\.(\d+))?/.exec(part);
    if (!match) continue;
    const major = Number(match[2]);
    const minor = major < 3 ? -1 : Number(match[3] ?? 0) + (match[1] === ">" ? 1 : 0);
    lowest = lowest === undefined ? minor : Math.max(lowest, minor);
  }
  return lowest;
}

/** A requirement with an extra environment marker added. */
function withMarker(requirement: string, marker: string): string {
  const at = requirement.indexOf(";");
  if (at < 0) return `${requirement}; ${marker}`;
  return `${requirement.slice(0, at).trimEnd()}; (${requirement.slice(at + 1).trim()}) and (${marker})`;
}

/** Requirement files setuptools can read with `{file = ...}`: no pip options or references. */
function requirementFiles(dir: string, value: Value | undefined): string[] | undefined {
  const paths =
    value instanceof FileText ? value.paths : value instanceof Derived ? value.paths : undefined;
  if (!paths?.length) return undefined;
  for (const path of paths) {
    if (!/requirements?[^/]*\.(txt|in)$/i.test(path) || !files.exists(dir + path)) return undefined;
    if (lines(files.read(dir + path)).some((line) => line.startsWith("-") || line.includes("://")))
      return undefined;
  }
  return paths;
}

/** The dotted name setuptools' `attr:` needs for a module file, through `package_dir`. */
function moduleAttr(path: string, packageDir: Dict | undefined): string | undefined {
  let module = path.replace(/\.py$/, "").replace(/\/__init__$/, "");
  const root = packageDir?.get("");
  if (typeof root === "string" && root && root !== ".") {
    if (!module.startsWith(`${root}/`)) return undefined;
    module = module.slice(root.length + 1);
  } else if (packageDir) {
    for (const [name, dir] of packageDir.entries) {
      if (typeof dir !== "string" || !name) continue;
      if (module === dir || module.startsWith(`${dir}/`)) {
        module = name.replaceAll(".", "/") + module.slice(dir.length);
        break;
      }
    }
  }
  return /^[A-Za-z_][\w/]*$/.test(module) ? module.replaceAll("/", ".") : undefined;
}

export function build(args: Map<string, Arg>, dir: string): Built {
  const kept = new Map<string, string>();
  const changes: Change[] = [];
  const project = new Table("project");
  const dynamic = new Set<string>();
  const urls = new Table(tableName(["project", "urls"]));
  const scripts = new Table(tableName(["project", "scripts"]));
  const guiScripts = new Table(tableName(["project", "gui-scripts"]));
  const entryPoints: Table[] = [];
  const optional = new Table(tableName(["project", "optional-dependencies"]));
  const setuptools = new Table(tableName(["tool", "setuptools"]));
  const packageDirTable = new Table(tableName(["tool", "setuptools", "package-dir"]));
  const find = new Table(tableName(["tool", "setuptools", "packages", "find"]));
  const packageData = new Table(tableName(["tool", "setuptools", "package-data"]));
  const excludeData = new Table(tableName(["tool", "setuptools", "exclude-package-data"]));
  const dynamicTable = new Table(tableName(["tool", "setuptools", "dynamic"]));
  let minimum = 61;

  const value = (name: string) => args.get(name)?.value;
  const line = (name: string) => args.get(name)?.line;
  /** Records a move once for keywords that fill one field together. */
  const moved = (names: string | string[], rule = String(names)) => {
    const present = [names].flat().filter((name) => args.has(name));
    if (present.length)
      changes.push({ rule, line: Math.min(...present.map((name) => line(name)!)) });
  };
  /** Leaves keywords where they are; a project field they fill becomes dynamic. */
  const keep = (names: string[], reason: string, fields: string[] = []) => {
    const present = names.filter((name) => args.has(name));
    if (!present.length) return;
    for (const name of present) {
      kept.set(name, reason);
      changes.push({ rule: name, line: line(name), skipped: reason });
    }
    for (const field of fields) dynamic.add(field);
  };

  // name
  const name = stringOf(value("name"));
  if (name === undefined) throw new Skip(args.has("name") ? "name-not-static" : "no-name");
  project.set("name", name);
  moved("name");

  const packageDir = dictOf(value("package_dir"));

  // version
  if (args.has("version")) {
    const version = value("version");
    const literal = stringOf(version);
    const attr = (path: string, attribute: string) => {
      const module = moduleAttr(path, packageDir);
      return module && `${module}.${attribute}`;
    };
    let source: Toml | undefined;
    if (version instanceof ModuleName && literal !== undefined && version.path.endsWith(".py")) {
      // Read from the package (`__version__` in `__init__.py`): keep one place to bump it.
      const target = attr(version.path, version.name);
      if (target) source = new Inline([["attr", target]]);
    } else if (version instanceof Attr) {
      source = new Inline([["attr", version.attr]]);
    } else if (
      version instanceof Derived &&
      version.paths.length === 1 &&
      version.paths[0]!.endsWith(".py")
    ) {
      // `re.search('__version__ = ...', f.read())` over the package's `__init__.py`.
      const path = version.paths[0]!;
      const target =
        /^\s*__version__\s*=\s*["'][^"']+["']\s*$/m.test(files.read(dir + path)) &&
        attr(path, "__version__");
      if (target) source = new Inline([["attr", target]]);
    } else if (version instanceof FileText && version.paths.length === 1 && !version.lines) {
      source = new Inline([["file", version.paths[0]!]]);
    }
    if (source) {
      dynamic.add("version");
      dynamicTable.set("version", source);
      moved("version", "version: dynamic");
    } else if (literal !== undefined && !(version instanceof ModuleName)) {
      project.set("version", literal);
      moved("version");
    } else keep(["version"], "version-not-static", ["version"]);
  } else if (args.has("use_scm_version")) {
    dynamic.add("version");
  } else {
    project.set("version", "0.0.0");
    changes.push({ rule: "version", skipped: "no-version (set to 0.0.0)" });
  }

  // description
  if (args.has("description")) {
    const description = stringOf(value("description"));
    if (description !== undefined && !description.includes("\n")) {
      project.set("description", description);
      moved("description");
    } else if (value("description") instanceof FileText) {
      dynamic.add("description");
      dynamicTable.set(
        "description",
        new Inline([["file", (value("description") as FileText).paths]]),
      );
      moved("description", "description: dynamic");
    } else
      keep(["description"], description === undefined ? "not-static" : "description-has-newlines", [
        "description",
      ]);
  }

  // readme
  if (args.has("long_description")) {
    const readme = value("long_description");
    const given = stringOf(value("long_description_content_type"));
    const contentOk = !args.has("long_description_content_type") || given !== undefined;
    const text = stringOf(readme);
    if (contentOk && readme instanceof FileText && !readme.lines && readme.paths.length === 1) {
      const path = readme.paths[0]!;
      const implied = README_TYPES[extension(path)];
      project.set(
        "readme",
        given === undefined && implied
          ? path
          : given === implied
            ? path
            : new Inline([
                ["file", path],
                ["content-type", given ?? "text/x-rst"],
              ]),
      );
      moved("long_description", "readme");
    } else if (contentOk && readme instanceof FileText && !readme.lines) {
      dynamic.add("readme");
      dynamicTable.set(
        "readme",
        new Inline([
          ["file", readme.paths],
          ["content-type", given ?? README_TYPES[extension(readme.paths[0]!)] ?? "text/x-rst"],
        ]),
      );
      moved("long_description", "readme: dynamic");
    } else if (contentOk && text !== undefined) {
      project.set(
        "readme",
        new Inline([
          ["text", text],
          ["content-type", given ?? "text/x-rst"],
        ]),
      );
      moved("long_description", "readme");
    } else keep(["long_description", "long_description_content_type"], "not-static", ["readme"]);
  } else keep(["long_description_content_type"], "no-long-description");

  // requires-python
  let python: string | undefined;
  if (args.has("python_requires")) {
    python = stringOf(value("python_requires"));
    if (python !== undefined) {
      project.set("requires-python", python);
      moved("python_requires", "requires-python");
    } else keep(["python_requires"], "not-static", ["requires-python"]);
  }

  // classifiers, needed before the license
  let classifiers: string[] | undefined;
  if (args.has("classifiers")) {
    classifiers = listOf(value("classifiers"), /\r?\n/);
    const file = value("classifiers");
    if (classifiers === undefined && file instanceof FileText && file.paths.length === 1) {
      dynamic.add("classifiers");
      dynamicTable.set("classifiers", new Inline([["file", file.paths[0]!]]));
      moved("classifiers", "classifiers: dynamic");
    } else if (classifiers === undefined) keep(["classifiers"], "not-static", ["classifiers"]);
  }

  // license
  let spdx: string | undefined;
  const licenseFiles = args.has("license_files")
    ? listOf(value("license_files"), /[,\n]/)
    : undefined;
  const licenseFile = args.has("license_file") ? listOf(value("license_file"), /[,\n]/) : undefined;
  if (args.has("license")) {
    const license = stringOf(value("license"))?.trim();
    if (license === undefined) keep(["license"], "not-static", ["license"]);
    else {
      const id = SPDX.has(license) ? license : SPDX_ALIASES[license.toLowerCase()];
      const lowest = lowestPython(python);
      const classifiersKnown = !args.has("classifiers") || classifiers !== undefined;
      if (id && lowest !== undefined && lowest >= 9 && classifiersKnown) {
        // setuptools 77 takes SPDX expressions and refuses License classifiers next to them.
        spdx = id;
        minimum = 77;
        project.set("license", id);
        moved("license", id === license ? "license" : "license: SPDX expression");
        const dropped = classifiers?.filter((c) => c.startsWith("License ::")) ?? [];
        if (dropped.length) {
          classifiers = classifiers!.filter((c) => !c.startsWith("License ::"));
          changes.push({
            rule: "classifiers: License classifiers removed (superseded by the SPDX license)",
            line: line("classifiers"),
          });
        }
      } else {
        project.set("license", new Inline([["text", license]]));
        changes.push({
          rule: "license",
          line: line("license"),
          skipped: id
            ? `license-as-text ("${id}" as an SPDX expression needs setuptools 77, which needs Python 3.9+)`
            : "license-as-text (not an SPDX expression)",
        });
      }
    }
  }
  const allLicenseFiles = [...(licenseFile ?? []), ...(licenseFiles ?? [])];
  if (args.has("license_files") && licenseFiles === undefined)
    keep(["license_files"], "not-static");
  if (args.has("license_file") && licenseFile === undefined) keep(["license_file"], "not-static");
  if (allLicenseFiles.length && !kept.has("license_files") && !kept.has("license_file")) {
    if (spdx) project.set("license-files", allLicenseFiles);
    else setuptools.set("license-files", allLicenseFiles);
    moved(["license_file", "license_files"], "license-files");
  }

  // authors and maintainers
  for (const [person, field] of [
    ["author", "authors"],
    ["maintainer", "maintainers"],
  ] as const) {
    const names = [person, `${person}_email`];
    if (!names.some((n) => args.has(n))) continue;
    const who = stringOf(value(person));
    const email = stringOf(value(`${person}_email`));
    const known =
      (!args.has(person) || who !== undefined) &&
      (!args.has(`${person}_email`) || email !== undefined);
    const split = (text: string | undefined) =>
      text
        ?.split(",")
        .map((s) => s.trim())
        .filter(Boolean) ?? [];
    const people = split(who);
    const emails = split(email);
    let list: Inline[] | undefined;
    if (!known) list = undefined;
    else if (!emails.length) list = [new Inline([["name", who!.trim()]])];
    else if (!people.length) list = emails.map((e) => new Inline([["email", e]]));
    else if (people.length === emails.length) {
      list = people.map(
        (p, i) =>
          new Inline([
            ["name", p],
            ["email", emails[i]!],
          ]),
      );
    }
    if (list) {
      project.set(field, list);
      moved(names, field);
    } else keep(names, known ? "names-and-emails-differ-in-count" : "not-static", [field]);
  }

  // keywords
  if (args.has("keywords")) {
    const text = stringOf(value("keywords"));
    const keywords =
      text !== undefined
        ? text
            .split(text.includes(",") ? "," : /\s+/)
            .map((s) => s.trim())
            .filter(Boolean)
        : stringsOf(value("keywords"));
    if (keywords) {
      project.set("keywords", keywords);
      moved("keywords");
    } else keep(["keywords"], "not-static", ["keywords"]);
  }

  if (classifiers !== undefined) {
    project.set("classifiers", classifiers);
    moved("classifiers");
  }

  // urls
  const urlNames = ["url", "download_url", "project_urls"].filter((n) => args.has(n));
  if (urlNames.length) {
    const projectUrls = dictOf(value("project_urls"));
    const home = stringOf(value("url"));
    const download = stringOf(value("download_url"));
    const known =
      (!args.has("url") || home !== undefined) &&
      (!args.has("download_url") || download !== undefined) &&
      (!args.has("project_urls") ||
        (projectUrls !== undefined &&
          projectUrls.entries.every(([, v]) => typeof stringOf(v) === "string")));
    if (known) {
      if (home) urls.set("Homepage", home);
      if (download) urls.set("Download", download);
      for (const [label, url] of projectUrls?.entries ?? []) urls.set(label, stringOf(url)!);
      moved(urlNames, "urls");
    } else keep(urlNames, "not-static", ["urls"]);
  }

  // dependencies
  const dependencies: string[] = [];
  let dependenciesKnown = true;
  if (args.has("install_requires")) {
    const requires = value("install_requires");
    const list = listOf(requires, /\r?\n/);
    const fromFiles = list === undefined ? requirementFiles(dir, requires) : undefined;
    if (list) {
      dependencies.push(...list.filter((r) => r && !r.startsWith("#")));
      moved("install_requires", "dependencies");
    } else if (fromFiles) {
      dynamic.add("dependencies");
      dynamicTable.set("dependencies", new Inline([["file", fromFiles]]));
      moved("install_requires", "dependencies: dynamic");
      dependenciesKnown = false;
    } else {
      keep(["install_requires"], "not-static", ["dependencies"]);
      dependenciesKnown = false;
    }
  }

  // optional dependencies
  if (args.has("extras_require")) {
    const extras = dictOf(value("extras_require"));
    const groups = new Map<string, string[]>();
    const conditional: string[] = [];
    let ok = extras !== undefined;
    for (const [group, requires] of extras?.entries ?? []) {
      const list = listOf(requires, /\r?\n/);
      if (!list) {
        ok = false;
        break;
      }
      const [extra, marker] = group.includes(":")
        ? [group.slice(0, group.indexOf(":")), group.slice(group.indexOf(":") + 1)]
        : [group, ""];
      const requirements = list.filter(Boolean).map((r) => (marker ? withMarker(r, marker) : r));
      if (!extra) conditional.push(...requirements);
      else groups.set(extra, [...(groups.get(extra) ?? []), ...requirements]);
    }
    if (ok && (conditional.length === 0 || dependenciesKnown)) {
      dependencies.push(...conditional);
      for (const [extra, requirements] of groups) optional.set(extra, requirements);
      moved("extras_require", "optional-dependencies");
    } else keep(["extras_require"], "not-static", ["optional-dependencies"]);
  }
  if (dependencies.length || (args.has("install_requires") && dependenciesKnown)) {
    project.set("dependencies", dependencies);
  }

  // entry points
  if (args.has("entry_points")) {
    const points = entryPointsOf(value("entry_points"));
    if (points) {
      for (const [group, entries] of points) {
        const table =
          group === "console_scripts"
            ? scripts
            : group === "gui_scripts"
              ? guiScripts
              : new Table(tableName(["project", "entry-points", group]));
        for (const [n, target] of entries) table.set(n, target);
        if (table !== scripts && table !== guiScripts) entryPoints.push(table);
      }
      moved("entry_points", "entry-points");
    } else keep(["entry_points"], "not-static", ["scripts", "gui-scripts", "entry-points"]);
  }

  // packages
  const packages = value("packages");
  if (args.has("packages")) {
    const list = stringsOf(packages);
    if (list) {
      setuptools.set("packages", list);
      moved("packages");
    } else if (packages instanceof Find) {
      if (packages.where !== undefined && packages.where !== ".")
        find.set("where", [packages.where]);
      if (packages.include) find.set("include", packages.include);
      if (packages.exclude) find.set("exclude", packages.exclude);
      // find_packages() skips directories without __init__.py; pyproject's find doesn't by default.
      if (!packages.namespaces) find.set("namespaces", false);
      moved("packages", "packages.find");
    } else keep(["packages"], "not-static");
  }
  if (args.has("py_modules")) {
    const modules = listOf(value("py_modules"), /[,\n]/);
    if (modules) {
      setuptools.set("py-modules", modules);
      moved("py_modules", "py-modules");
    } else keep(["py_modules"], "not-static");
  }
  if (args.has("package_dir")) {
    if (packageDir && packageDir.entries.every(([, v]) => typeof v === "string")) {
      for (const [k, v] of packageDir.entries) packageDirTable.set(k, v as string);
      moved("package_dir", "package-dir");
    } else keep(["package_dir"], "not-static");
  }
  for (const [kw, table] of [
    ["package_data", packageData],
    ["exclude_package_data", excludeData],
  ] as const) {
    if (!args.has(kw)) continue;
    const data = dictOf(value(kw));
    const entries = data?.entries.map(
      ([pkg, patterns]) => [pkg || "*", listOf(patterns, /[,\n]/)] as const,
    );
    if (entries?.every(([, patterns]) => patterns)) {
      for (const [pkg, patterns] of entries) table.set(pkg, patterns!);
      moved(kw, kw.replaceAll("_", "-"));
    } else keep([kw], "not-static");
  }
  if (args.has("include_package_data")) {
    const include = value("include_package_data");
    if (typeof include === "boolean") {
      setuptools.set("include-package-data", include);
      moved("include_package_data", "include-package-data");
    } else keep(["include_package_data"], "not-static");
  } else {
    // pyproject.toml turns it on by default; setup.py had it off.
    setuptools.set("include-package-data", false);
  }
  if (args.has("platforms")) {
    const platforms = listOf(value("platforms"), /[,\n]/);
    if (platforms) {
      setuptools.set("platforms", platforms);
      moved("platforms");
    } else keep(["platforms"], "not-static");
  }
  if (args.has("zip_safe"))
    changes.push({
      rule: "zip_safe: removed (setuptools no longer builds eggs)",
      line: line("zip_safe"),
    });

  // Everything else stays where it is.
  const handled = new Set([
    "name",
    "version",
    "description",
    "long_description",
    "long_description_content_type",
    "python_requires",
    "classifiers",
    "license",
    "license_file",
    "license_files",
    "author",
    "author_email",
    "maintainer",
    "maintainer_email",
    "keywords",
    "url",
    "download_url",
    "project_urls",
    "install_requires",
    "extras_require",
    "entry_points",
    "packages",
    "py_modules",
    "package_dir",
    "package_data",
    "exclude_package_data",
    "include_package_data",
    "platforms",
    "zip_safe",
  ]);
  for (const kw of args.keys()) {
    if (handled.has(kw)) continue;
    keep([kw], STAY[kw] ?? "no-pyproject-field");
  }

  if (dynamic.size)
    project.set(
      "dynamic",
      PROJECT_ORDER.filter((f) => dynamic.has(f)).concat(
        [...dynamic].filter((f) => !PROJECT_ORDER.includes(f)),
      ),
    );
  project.entries.sort(([a], [b]) => PROJECT_ORDER.indexOf(a) - PROJECT_ORDER.indexOf(b));

  const tables = [
    project,
    urls,
    scripts,
    guiScripts,
    ...entryPoints,
    optional,
    setuptools,
    packageDirTable,
    find,
    packageData,
    excludeData,
    dynamicTable,
  ];
  return { tables, setuptools: `${minimum}.0`, kept, changes };
}

/** A setup() that can't be moved at all. */
export class Skip extends Error {}

function entryPointsOf(value: Value | undefined): Map<string, [string, string][]> | undefined {
  const out = new Map<string, [string, string][]>();
  const parse = (group: string, specs: string[]) => {
    const entries = out.get(group) ?? [];
    for (const spec of specs) {
      const at = spec.indexOf("=");
      if (at < 0) return false;
      entries.push([spec.slice(0, at).trim(), spec.slice(at + 1).trim()]);
    }
    out.set(group, entries);
    return true;
  };
  const text = stringOf(value);
  if (text !== undefined) {
    // The INI form: [console_scripts]\nname = module:func
    let group: string | undefined;
    for (const line of lines(text)) {
      const header = /^\[(.+)\]$/.exec(line);
      if (header) group = header[1]!.trim();
      else if (!group || !parse(group, [line])) return undefined;
    }
    return out;
  }
  const dict = dictOf(value);
  if (!dict) return undefined;
  for (const [group, specs] of dict.entries) {
    const list = listOf(specs, /\r?\n/);
    if (!list || !parse(group, list)) return undefined;
  }
  return out;
}
