import { Attr, Dict, FileText, Find, type Value } from "./values.ts";

/** One `key = value` of setup.cfg, with the lines it spans. */
export interface Entry {
  key: string;
  raw: string;
  start: number;
  end: number;
}

interface Section {
  name: string;
  start: number;
  entries: Entry[];
}

export interface SetupCfg {
  lines: string[];
  sections: Section[];
}

/** The setup() keyword a `[metadata]` or `[options]` key fills. */
const ALIASES: Record<string, string> = {
  home_page: "url",
  summary: "description",
  classifier: "classifiers",
  platform: "platforms",
  description_file: "long_description",
};

const METADATA = new Set([
  "name",
  "version",
  "url",
  "download_url",
  "project_urls",
  "author",
  "author_email",
  "maintainer",
  "maintainer_email",
  "classifiers",
  "license",
  "license_file",
  "license_files",
  "description",
  "long_description",
  "long_description_content_type",
  "keywords",
  "platforms",
  "provides",
  "requires",
  "obsoletes",
]);

const OPTIONS = new Set([
  "zip_safe",
  "include_package_data",
  "package_dir",
  "packages",
  "namespace_packages",
  "py_modules",
  "python_requires",
  "install_requires",
  "setup_requires",
  "tests_require",
  "scripts",
  "eager_resources",
  "dependency_links",
  "use_2to3",
]);

const LISTS = new Set([
  "classifiers",
  "keywords",
  "platforms",
  "license_files",
  "provides",
  "requires",
  "obsoletes",
  "py_modules",
  "namespace_packages",
  "scripts",
  "eager_resources",
  "dependency_links",
]);
const REQUIREMENTS = new Set(["install_requires", "setup_requires", "tests_require"]);
const DICTS = new Set(["project_urls", "package_dir"]);
const BOOLS = new Set(["zip_safe", "include_package_data", "use_2to3"]);

/** Sections whose keys are one setup() keyword's dict. */
const SECTION_DICTS: Record<string, string> = {
  "options.extras_require": "extras_require",
  "options.entry_points": "entry_points",
  "options.package_data": "package_data",
  "options.exclude_package_data": "exclude_package_data",
  "options.data_files": "data_files",
};

export function parseCfg(text: string): SetupCfg {
  const lines = text.split("\n");
  const sections: Section[] = [];
  let section: Section | undefined;
  let entry: Entry | undefined;
  lines.forEach((line, i) => {
    const header = /^\[([^\]]+)\]\s*$/.exec(line);
    if (header) {
      section = { name: header[1]!.trim(), start: i, entries: [] };
      sections.push(section);
      entry = undefined;
      return;
    }
    if (!section || /^\s*([#;].*)?$/.test(line)) return;
    if (/^\s/.test(line) && entry) {
      entry.raw += `\n${line.trim()}`;
      entry.end = i;
      return;
    }
    const match = /^([^=:]+?)\s*[=:]\s?(.*)$/.exec(line);
    if (!match) return;
    entry = { key: match[1]!.trim().toLowerCase(), raw: match[2]!.trim(), start: i, end: i };
    section.entries.push(entry);
  });
  return { lines, sections };
}

/** setuptools' list: one per line when multi-line, else split on the separator. */
function list(raw: string, separator: string): string[] {
  return (raw.includes("\n") ? raw.split("\n") : raw.split(separator))
    .map((s) => s.trim())
    .filter(Boolean);
}

function requirements(raw: string): Value {
  if (raw.startsWith("file:")) return files(raw);
  return list(raw, ";").filter((line) => !line.startsWith("#"));
}

function files(raw: string): FileText {
  return new FileText(
    raw
      .slice("file:".length)
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean),
  );
}

function dict(raw: string): Dict {
  const entries: [string, Value][] = [];
  for (const line of list(raw, "\n")) {
    const at = line.indexOf("=");
    if (at < 0) continue;
    entries.push([line.slice(0, at).trim(), line.slice(at + 1).trim()]);
  }
  return new Dict(entries);
}

function scalar(key: string, raw: string, cfg: SetupCfg): Value | undefined {
  if (raw.startsWith("file:")) return files(raw);
  if (raw.startsWith("attr:"))
    return key === "version" ? new Attr(raw.slice("attr:".length).trim()) : undefined;
  if (REQUIREMENTS.has(key)) return requirements(raw);
  if (LISTS.has(key)) return list(raw, ",");
  if (DICTS.has(key)) return dict(raw);
  if (BOOLS.has(key)) return ["1", "true", "yes"].includes(raw.toLowerCase());
  if (key === "packages" && /^find(_namespace)?:$/.test(raw)) {
    const options = cfg.sections.find((s) => s.name === "options.packages.find");
    const get = (name: string) => options?.entries.find((e) => e.key === name)?.raw;
    const where = get("where");
    const include = get("include");
    const exclude = get("exclude");
    return new Find(
      where === undefined ? undefined : list(where, ",")[0],
      include === undefined ? undefined : list(include, ","),
      exclude === undefined ? undefined : list(exclude, ","),
      raw === "find_namespace:",
    );
  }
  if (key === "packages") return list(raw, ",");
  return raw;
}

export interface CfgArg {
  value: Value | undefined;
  line: number;
  /** The entries (and whole sections) it came from, removed once it moves. */
  entries: Entry[];
  sections: string[];
}

/** setup() keywords that setup.cfg's `[metadata]` and `[options]` sections give. */
export function cfgArgs(cfg: SetupCfg): { args: Map<string, CfgArg>; unknown: Entry[] } {
  const args = new Map<string, CfgArg>();
  const unknown: Entry[] = [];
  for (const section of cfg.sections) {
    if (section.name === "metadata" || section.name === "options") {
      const known = section.name === "metadata" ? METADATA : OPTIONS;
      for (const entry of section.entries) {
        const normal = entry.key.replaceAll("-", "_");
        const key = ALIASES[normal] ?? normal;
        if (!known.has(key) || args.has(key)) {
          unknown.push(entry);
          continue;
        }
        const arg: CfgArg = {
          value: scalar(key, entry.raw, cfg),
          line: entry.start + 1,
          entries: [entry],
          sections: [],
        };
        if (arg.value instanceof Find) arg.sections.push("options.packages.find");
        args.set(key, arg);
      }
    } else if (section.name in SECTION_DICTS) {
      const key = SECTION_DICTS[section.name]!;
      const entries: [string, Value][] = section.entries.map((entry) => [
        key === "package_data" || key === "exclude_package_data"
          ? entry.key === "*"
            ? ""
            : entry.key
          : entry.key,
        key === "extras_require"
          ? requirements(entry.raw)
          : key === "entry_points"
            ? list(entry.raw, "\n")
            : list(entry.raw, ","),
      ]);
      args.set(key, {
        value: new Dict(entries),
        line: section.start + 1,
        entries: [],
        sections: [section.name],
      });
    }
  }
  return { args, unknown };
}

/** setup.cfg without the given entries and sections, dropping sections left empty. Empty when nothing is left. */
export function removeFromCfg(cfg: SetupCfg, entries: Entry[], sections: string[]): string {
  const drop = new Set<number>();
  const gone = new Set(entries);
  for (const entry of entries) for (let i = entry.start; i <= entry.end; i++) drop.add(i);
  cfg.sections.forEach((section, index) => {
    const end = index + 1 < cfg.sections.length ? cfg.sections[index + 1]!.start : cfg.lines.length;
    const empty =
      sections.includes(section.name) || section.entries.every((entry) => gone.has(entry));
    if (!empty) return;
    for (let i = section.start; i < end; i++) {
      drop.add(i);
    }
  });
  const kept = cfg.lines.filter((_, i) => !drop.has(i));
  const text = kept
    .join("\n")
    .replace(/\n{3,}/g, "\n\n")
    .replace(/^\n+/, "");
  return /\S/.test(text) ? `${text.trimEnd()}\n` : "";
}
