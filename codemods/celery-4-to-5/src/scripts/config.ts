import { CELERY_PREFIX, dirOf, type ConfigCall, type ScannedFile } from "./scan.ts";
import { NEW_NAME, REMOVED, SETTINGS } from "./settings-table.ts";

/** What to do with the setting names in one file. */
export interface FileConfig {
  /** `""` renames `CELERY_ALWAYS_EAGER` to `task_always_eager`; `"CELERY_"` to `CELERY_TASK_ALWAYS_EAGER`. */
  readonly prefix?: string;
  /** Why the file's setting names are left as they are. */
  readonly blocked?: string;
  /** The names that caused `blocked`, reported at their own lines. */
  readonly culprits?: readonly string[];
  /** `config_from_object` calls in this file that couldn't be followed, with why. */
  readonly calls?: readonly { line: number; reason: string }[];
}

export interface Configs {
  readonly files: Record<string, FileConfig>;
  /** A Django settings module was renamed, so `settings.BROKER_URL` reads have to follow. */
  readonly djangoRenamed: boolean;
}

// Backend options a Django settings module may hold for another library, like django-storages'
// S3_BUCKET; Celery 4 had none of them, so they're left alone there.
const OTHER_LIBRARY = /^(S3|GCS|AZUREBLOCKBLOB|COSMOSDBSQL|CASSANDRA|DATABASE)_/;

export function renamable(name: string, prefix: string): boolean {
  return Object.hasOwn(NEW_NAME, name) && (prefix === "" || !OTHER_LIBRARY.test(name));
}

export function target(name: string, prefix: string): string {
  const next = NEW_NAME[name]!;
  return prefix ? `${prefix}${next.toUpperCase()}` : next;
}

/** A Celery-looking name that is neither an old name nor the new name for this prefix. */
function unknown(name: string, prefix: string): boolean {
  if (!CELERY_PREFIX.test(name) || Object.hasOwn(NEW_NAME, name)) return false;
  return !(
    prefix &&
    name.startsWith(prefix) &&
    SETTINGS.has(name.slice(prefix.length).toLowerCase())
  );
}

interface Unit {
  prefix?: string;
  django?: boolean;
  /** Set when the module is Django's settings without `namespace="CELERY"` and the like. */
  unsupported?: string;
  files: ScannedFile[];
}

/** Files that are the module, `a/b.py`, or the package `a/b/`, matched as a path suffix. */
function moduleFiles(scanned: readonly ScannedFile[], module: string): ScannedFile[] {
  const matches = (path: string) => path === module || path.endsWith(`/${module}`);
  const files = scanned.filter(
    (f) => matches(f.path.replace(/\.py$/, "")) || matches(dirOf(f.path)),
  );
  // `from .base import *` in a settings module makes base.py part of the same settings.
  for (let i = 0; i < files.length; i++) {
    for (const star of files[i]!.starImports) {
      const more = scanned.filter(
        (f) =>
          !files.includes(f) &&
          [f.path.replace(/\.py$/, ""), dirOf(f.path)].some(
            (p) => p === star || p.endsWith(`/${star}`),
          ),
      );
      files.push(...more);
    }
  }
  return files;
}

export function resolveConfigs(scanned: readonly ScannedFile[]): Configs {
  const units = new Map<string, Unit>();
  const callReports = new Map<string, { line: number; reason: string }[]>();
  const report = (call: ConfigCall, reason: string) => {
    const list = callReports.get(call.path) ?? [];
    list.push({ line: call.line, reason });
    callReports.set(call.path, list);
  };
  const addUnit = (key: string, unit: Unit) => {
    const existing = units.get(key);
    if (!existing) units.set(key, unit);
    else if (existing.prefix !== unit.prefix || existing.unsupported !== unit.unsupported)
      units.set(key, { files: unit.files, unsupported: "loaded-in-two-ways" });
  };

  for (const call of scanned.flatMap((f) => f.calls)) {
    if (call.kind === "object") {
      report(call, "config-object-not-followed");
      continue;
    }
    if (!call.module) {
      report(call, "django-settings-module-not-found");
      continue;
    }
    const files = moduleFiles(scanned, call.module);
    const django = call.kind === "django";
    let unit: Unit;
    if (call.namespace === undefined) unit = { files, unsupported: "namespace-not-a-string" };
    else if (call.namespace === "CELERY") unit = { files, prefix: "CELERY_" };
    else if (call.namespace !== null) unit = { files, unsupported: "namespace-not-CELERY" };
    // Django settings only reach Celery in upper case, and only the old names are upper case.
    else if (django) unit = { files, unsupported: "django-settings-without-namespace" };
    else unit = { files, prefix: "" };
    if (django) unit.django = true;
    // Settings can live where the scan can't see them, such as class attributes.
    if (unit.unsupported) report(call, unit.unsupported);
    addUnit(call.module, unit);
  }
  // The default loader reads `celeryconfig` when nothing else is configured.
  const named = scanned.filter((f) => /(^|\/)celeryconfig\.py$/.test(f.path));
  for (const file of named) {
    const key = file.path.replace(/\.py$/, "");
    if (![...units.values()].some((u) => u.files.includes(file)))
      addUnit(key, { files: [file], prefix: "" });
  }

  const files: Record<string, FileConfig> = {};
  const set = (path: string, config: FileConfig) => {
    const existing = files[path];
    if (existing && (existing.prefix !== config.prefix || existing.blocked !== config.blocked)) {
      files[path] = { blocked: "loaded-in-two-ways" };
    } else files[path] = config;
  };
  let djangoRenamed = false;
  for (const unit of units.values()) {
    if (unit.unsupported) {
      for (const file of unit.files) set(file.path, { blocked: unit.unsupported });
      continue;
    }
    const prefix = unit.prefix!;
    const assigned = new Set(unit.files.flatMap((f) => f.assigned));
    const culprits = new Map<string, string[]>();
    let reason: string | undefined;
    for (const file of unit.files) {
      const blame = (name: string, why: string) => {
        reason ??= why;
        culprits.set(file.path, [...(culprits.get(file.path) ?? []), name]);
      };
      for (const name of file.assigned) {
        if (REMOVED.has(name)) blame(name, "removed-in-5.0");
        else if (renamable(name, prefix)) {
          const next = target(name, prefix);
          if (next !== name && assigned.has(next)) blame(name, "new-name-already-set");
        } else if (unknown(name, prefix)) blame(name, "unknown-setting");
      }
      for (const name of file.imported) blame(name, "imported-by-name");
    }
    for (const file of unit.files) {
      if (reason) set(file.path, { blocked: reason, culprits: culprits.get(file.path) ?? [] });
      else set(file.path, { prefix });
    }
    if (
      !reason &&
      unit.django &&
      unit.files.some((f) =>
        f.assigned.some((n) => renamable(n, prefix) && target(n, prefix) !== n),
      )
    )
      djangoRenamed = true;
  }
  for (const [path, calls] of callReports) files[path] = { ...files[path], calls };
  return { files, djangoRenamed };
}
