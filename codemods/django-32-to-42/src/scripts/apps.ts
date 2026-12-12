import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback } from "codemod/workflow";
import { importBindings, namedChildren, type Node } from "./python.ts";

export interface ScannedClass {
  readonly name: string;
  /** Whether a base is `django.apps.AppConfig` itself. */
  readonly appConfig: boolean;
  /** Whether a base could be an `AppConfig` subclass from somewhere else. */
  readonly maybeAppConfig: boolean;
  /** `default = True` or `default = False` in the class body, as written. */
  readonly default?: string;
}

export interface ScannedApps {
  /** The directory holding `apps.py`, as the workflow reports paths. */
  readonly dir: string;
  readonly classes: readonly ScannedClass[];
  /** Names imported into `apps.py` that may be `AppConfig` subclasses Django would also count. */
  readonly importedConfigs: readonly string[];
}

export const dirOf = (path: string) =>
  path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "";

/** The classes in each `apps.py`, so `default_app_config` can be checked against what Django picks. */
const scanApps: FileCallback<ScannedApps> = (file) => {
  const root = parse<Python>(file).root();
  const imports = importBindings(root);
  const appConfigNames = new Set(
    imports.filter((i) => i.source === "django.apps:AppConfig").map((i) => i.local),
  );
  const appsModules = new Set(
    imports.filter((i) => i.source === "django:apps").map((i) => i.local),
  );
  const isAppConfig = (base: Node) =>
    appConfigNames.has(base.text()) ||
    [...appsModules].some((m) => base.text() === `${m}.AppConfig`) ||
    base.text() === "django.apps.AppConfig";
  const classes = root
    .children()
    .filter((s) => s.kind() === "class_definition")
    .map((c) => {
      const bases = namedChildren(c.field("superclasses")).filter(
        (b) => b.kind() !== "keyword_argument",
      );
      const defaultLine = namedChildren(c.field("body")).find((s) =>
        /^default\s*=\s*(True|False)\s*$/.test(s.text()),
      );
      return {
        name: c.field("name")!.text(),
        appConfig: bases.some(isAppConfig),
        maybeAppConfig: bases.some((b) => !isAppConfig(b) && /Config\b/.test(b.text())),
        ...(defaultLine
          ? {
              default: defaultLine
                .text()
                .replace(/^default\s*=\s*/, "")
                .trim(),
            }
          : {}),
      };
    });
  // Django counts every AppConfig subclass in the module's namespace, imported ones too.
  const importedConfigs = imports
    .filter((i) => i.local.endsWith("Config") && !appConfigNames.has(i.local))
    .map((i) => i.local);
  return { dir: dirOf(file.path), classes, importedConfigs };
};

export default scanApps;
