// `codemod/deps`: the repository's dependencies (its package.json files, and
// its lockfiles when asked), edits to its manifests, package releases from
// the registries, and version comparison.

declare module "codemod:deps" {
  import type { Globs, Skippable, Task } from "codemod:workflow";

  /** @experimental */
  export type Ecosystem = "npm" | "cargo" | "pypi";
  /** @experimental */
  export type DependencyKind = "prod" | "dev" | "peer" | "optional" | "build";
  /** @experimental */
  export type KindsOption = { kinds?: DependencyKind | readonly DependencyKind[] };
  /**
   * Options of the methods that list dependents. They list the repository's
   * own packages only, unless `includeThirdParty` is true.
   * @experimental
   */
  export type DependentsOptions = KindsOption & { includeThirdParty?: boolean };

  /**
   * A `name@version` the lockfiles install, or one of the repository's own packages.
   * @experimental
   */
  export interface PackageNode {
    readonly ecosystem: Ecosystem;
    readonly name: string;
    readonly version: string;
    /** Directory of one of the repository's own packages, relative to the target; null for installed packages. */
    readonly dir: string | null;
    /** Whether this is one of the repository's own packages (`dir` is set). */
    readonly local: boolean;
    /** Edges this node declares. */
    dependencies(options?: KindsOption): DependencyEdge[];
    /**
     * Edges installed onto this exact node, from the repository's own
     * packages unless `includeThirdParty`. `g.dependents(name)` also has
     * declarations the lockfile does not resolve.
     */
    installedBy(options?: DependentsOptions): DependencyEdge[];
    /**
     * This package's releases from the registry, oldest first, each with
     * `breaking` relative to this node's version. Yanked releases are dropped.
     */
    releases(options?: {
      /** `{ react: "19.0.0" }` keeps releases whose ranges on react accept 19.0.0. Not for pypi packages. */
      accepting?: Record<string, string>;
      newerThanMine?: boolean;
      prereleases?: boolean;
    }): Promise<(Release & { breaking: boolean })[]>;
    /** `name@version`, which is also what the node becomes in a step's result. */
    toString(): string;
  }

  /**
   * One declared dependency.
   * @experimental
   */
  export interface DependencyEdge {
    readonly from: PackageNode;
    /** The installed node; null when the lockfile does not resolve it, as for most peer edges. */
    readonly to: PackageNode | null;
    readonly name: string;
    /** Declared range; null when the lockfile keeps none (third-party crates in Cargo.lock). */
    readonly range: string | null;
    readonly kind: DependencyKind;
    /** Whether the declared range accepts `version`; null when it cannot tell. */
    accepts(version: string): boolean | null;
  }

  /**
   * What an edge becomes in a step's result.
   * @experimental
   */
  export interface RecordedEdge {
    from: string;
    /** `name@version`, or the bare name when the edge does not resolve. */
    to: string;
    kind: DependencyKind;
    range: string | null;
  }

  /**
   * A `dependencyGraph` result as recorded: nodes become `name@version`, edges `RecordedEdge`.
   * @experimental
   */
  export type Recorded<T> = T extends PackageNode
    ? string
    : T extends DependencyEdge
      ? RecordedEdge
      : T extends (...args: never[]) => unknown
        ? T
        : T extends readonly (infer U)[]
          ? Recorded<U>[]
          : T extends object
            ? { [K in keyof T]: Recorded<T[K]> }
            : T;

  /**
   * The repository's lockfiles as a live graph. It is only valid inside the
   * `dependencyGraph` callback; only what the callback returns is recorded.
   * @experimental
   */
  export interface DependencyGraph {
    /**
     * Lockfiles read, relative to the target. Empty when the target has no
     * lockfile at its root, or none that can be read: the graph is empty.
     */
    readonly lockfiles: readonly string[];
    /**
     * Lockfiles found but not read, with why. Without a `lockfiles` option,
     * a root lockfile that cannot be read is left out instead of failing the
     * step.
     */
    readonly skipped: readonly { readonly lockfile: string; readonly error: string }[];
    /** The repository's own packages. */
    workspaces(): PackageNode[];
    /** Every node, or every installed version of `name`. */
    nodes(name?: string): PackageNode[];
    /**
     * One node by name, or by name and version. Throws when several versions
     * are installed and no version is given: use `nodes(name)` then.
     */
    node(name: string, version?: string): PackageNode | undefined;
    /**
     * Edges that declare a dependency on `name`, resolved or not (a peer edge
     * resolves only when pnpm records the installed peer), from the
     * repository's own packages unless `includeThirdParty`.
     */
    dependents(name: string, options?: DependentsOptions): DependencyEdge[];
    /**
     * The shortest chain from each `from` node (default: every one of the repository's own packages) to
     * any `to` node, `from` first and the reached node last. Chains pass
     * through the repository's own packages, so web reaches moment through
     * `web > @demo/shared > moment`. A `from` that reaches none has no chain.
     */
    chains(options: {
      from?: PackageNode | readonly PackageNode[];
      to: PackageNode | readonly PackageNode[];
      kinds?: DependencyKind | readonly DependencyKind[];
    }): [from: PackageNode, ...rest: PackageNode[]][];
  }

  /**
   * Reads the target's lockfiles (yarn.lock, pnpm-lock.yaml, package-lock.json,
   * npm-shrinkwrap.json, bun.lock, Cargo.lock, uv.lock, poetry.lock,
   * Pipfile.lock; default: those at the target's root, so nested ones need a
   * `lockfiles` glob, which fails the step when it matches none) into a graph and runs `callback` on it in
   * its own isolate, where it may await `registry` lookups. Nodes and edges in
   * the result are recorded as `name@version` text and `RecordedEdge`.
   * Write `callback` inline, as an arrow or function expression: the build
   * extracts it, and a callback passed by name is a build error.
   *
   * @example
   * ```ts
   * const muiUsers = await step(dependencyGraph((g) =>
   *   g.dependents("@material-ui/core", { kinds: "prod" }).map((edge) => edge.from.dir),
   * ));
   * ```
   * @experimental
   */
  export function dependencyGraph<Output>(
    callback: (graph: DependencyGraph) => Output | PromiseLike<Output>,
  ): Task<Recorded<Awaited<Output>>>;
  /** @experimental */
  export function dependencyGraph<Output>(
    options: { lockfiles?: Globs },
    callback: (graph: DependencyGraph) => Output | PromiseLike<Output>,
  ): Task<Recorded<Awaited<Output>>>;

  // ------------------------------------------------------- dependencies() ---

  /** @experimental */
  export type PackageManagerName = "npm" | "pnpm" | "yarn" | "bun";

  /** @experimental */
  export interface PackageManager {
    readonly name: PackageManagerName;
    /** From `packageManager` in the root package.json ("pnpm@9.12.0" gives "9.12.0"); null without it. */
    readonly version: string | null;
    /** The root lockfile it keeps, relative to the target; null when there is none. Only its presence is checked. */
    readonly lockfile: string | null;
    /** What told: the packageManager field, a lockfile's presence, pnpm-workspace.yaml, or nothing (npm). */
    readonly detectedFrom: "packageManager" | "lockfile" | "pnpm-workspace.yaml" | "default";
  }

  /**
   * One of the repository's packages, its directory ("." for the root), or its name.
   * @experimental
   */
  export type PackageRef = Package | string;
  /**
   * Which packages an edit or a lookup covers: kinds, and packages (default: the repository's packages).
   * @experimental
   */
  export type EditScope = KindsOption & { in?: PackageRef | readonly PackageRef[] };
  /**
   * A new range, or a function of the current declaration (undefined leaves it).
   * @experimental
   */
  export type RangeOrUpdate = string | ((current: Declaration) => string | undefined);

  /**
   * A package.json under the target, read from the manifest (no lockfile).
   * @experimental
   */
  export interface Package {
    readonly ecosystem: "npm";
    /** `name` from package.json; null when it has none. */
    readonly name: string | null;
    readonly version: string | null;
    /** Directory relative to the target: "." for the root. */
    readonly dir: string;
    /** Its package.json, relative to the target. */
    readonly manifest: string;
    /**
     * Whether it is one of the repository's packages: the root, or a
     * workspace the root declares (`workspaces`, or pnpm-workspace.yaml's
     * `packages`, `!` excludes honored). Only `packages({ all: true })` and
     * `packageOf(file, { all: true })` give packages that are not.
     */
    readonly member: boolean;
    /** Every declaration, in manifest order (dependencies, devDependencies, peerDependencies, optionalDependencies). */
    declarations(options?: KindsOption): Declaration[];
    /** The declaration of `name`: a runtime one (prod, optional, peer) before dev. */
    declaration(name: string, options?: KindsOption): Declaration | undefined;
    uses(name: string, options?: KindsOption): boolean;
    /** `dependencies().add(name, range, { to: this, kind })`. */
    add(name: string, range: string, options?: { kind?: DependencyKind }): EditResult;
    /** `dependencies().bump(name, range, { in: this, kinds })`. */
    bump(name: string, range: RangeOrUpdate, options?: KindsOption): EditResult;
    remove(name: string, options?: KindsOption): EditResult;
    rename(from: string, to: string, options?: KindsOption & { range?: string }): EditResult;
    /**
     * The tasks the package defines, by name: package.json `scripts` (those
     * whose command is a string). It maps npm-style `scripts` now, and is
     * where other managers' task tables (deno.json `tasks`, pyproject
     * scripts) would go later.
     * @experimental
     */
    readonly scripts: Readonly<Record<string, string>>;
    /**
     * Set a script's command (adds it when missing). An edit like `add`:
     * the step's file change, formatting kept, listed in `edits` with kind
     * `"script"`.
     * @experimental
     */
    setScript(name: string, command: string): EditResult;
    /**
     * Remove a script; no edit when it isn't there.
     * @experimental
     */
    removeScript(name: string): EditResult;
    /** `name@version`, the name, or the dir when it has no name: what it becomes in a step's result. */
    toString(): string;
    toJSON(): string;
  }

  /** @experimental */
  export type Protocol = "registry" | "catalog" | "workspace" | "alias" | "other";

  /**
   * One dependency as a package.json declares it.
   * @experimental
   */
  export interface Declaration {
    readonly package: Package;
    readonly name: string;
    /** As written: "^18.2.0", "catalog:", "workspace:^", "npm:other@^1", "github:a/b". */
    readonly range: string;
    readonly kind: DependencyKind;
    /** "catalog" and "workspace" refs, "alias" (npm:), "registry" ranges, or "other" (git, file, url, tags). */
    readonly protocol: Protocol;
    /**
     * The range it means: a catalog ref gives its catalog entry, a workspace
     * ref the local package's version ("workspace:^" with 1.2.0 gives
     * "^1.2.0"), an alias its range; null when it cannot be resolved.
     */
    readonly resolved: string | null;
    /** The catalog a catalog ref points to; null otherwise. */
    readonly catalog: { readonly name: string; readonly file: string } | null;
    /** The package a workspace ref points to; null otherwise. */
    readonly local: Package | null;
    /** Whether `resolved` is a range `semver` can read (not git, file, a url, or a tag such as "latest"). */
    readonly readable: boolean;
    /** Whether `resolved` accepts `version`: true, false, or null when it cannot tell. */
    accepts(version: string): boolean | null;
    /** The lowest version `resolved` accepts ("^18.2.0" gives "18.2.0"); null when unreadable. */
    minVersion(): string | null;
    /** What the lockfile installs for it (reads the lockfiles); null when it does not resolve it. */
    installed(): PackageNode | null;
    toJSON(): RecordedDeclaration;
  }

  /**
   * What a declaration becomes in a step's result.
   * @experimental
   */
  export interface RecordedDeclaration {
    package: string;
    name: string;
    range: string;
    kind: DependencyKind;
    resolved: string | null;
  }

  /**
   * A declaration an edit left alone.
   * @experimental
   */
  export interface SkippedEdit {
    /** Its package.json, or for an override the file that keeps it (package.json or pnpm-workspace.yaml). */
    readonly file: string;
    /** Its package's dir; "." for an override. */
    readonly package: string;
    /** The dependency, or for an override its key ("react@<18", "foo>react", "bar/react"). */
    readonly name: string;
    readonly kind: DependencyKind | "override";
    readonly range: string;
    /**
     * "peer": a peer dependency, which edits change only when `kinds` names
     * "peer". "workspace": a `workspace:` ref, which points at one of the
     * repository's own packages and is not bumped, renamed, or overwritten by `add`.
     * "protocol": a range that does not come from the registry (`file:`,
     * `link:`, git, a URL, `jsr:`), which is not bumped or overwritten by `add`.
     * "catalog": with `in`, a catalog entry that packages outside `in` share,
     * which is left so they keep their range. "override": a root override of
     * the package that is not edited: a nested or selector key, a `$name`
     * reference the edit leaves dangling, a non-registry value, or any
     * override when the edit has `in`.
     */
    readonly reason: "peer" | "workspace" | "protocol" | "catalog" | "override";
  }

  /**
   * What an edit changed, as an array of `Edit`s, with what it left alone as
   * `skipped`. In a step's result it is recorded as its edits (`toJSON`):
   * return `result.skipped` to keep that too.
   * @experimental
   */
  export type EditResult = readonly Edit[] & {
    readonly skipped: readonly SkippedEdit[];
    toJSON(): Edit[];
  };

  /** @experimental */
  export interface Edit {
    /** The file: a package.json, pnpm-workspace.yaml or .yarnrc.yml. */
    readonly file: string;
    /** The package's dir; null for a catalog entry or an override. */
    readonly package: string | null;
    /** The dependency, for an override its key, or for a script its name. */
    readonly name: string;
    /** The section, "catalog" for a catalog entry, "override" for a root override, or "script" for a script. */
    readonly kind: DependencyKind | "catalog" | "override" | "script";
    /** The range (a script's command) before; null when added. */
    readonly from: string | null;
    /** The range (a script's command) after; null when removed. */
    readonly to: string | null;
    /** For a rename: the old name. */
    readonly renamedFrom?: string;
  }

  /** @experimental */
  export interface Catalog {
    /** "default" for `catalog:`. */
    readonly name: string;
    readonly file: string;
    readonly entries: Readonly<Record<string, string>>;
  }

  /**
   * A node, one of the repository's packages, or a package name (every installed version of it).
   * @experimental
   */
  export type NodeRef = PackageNode | Package | string;

  /**
   * The repository's dependencies. Manifest members read package.json files,
   * pnpm-workspace.yaml and .yarnrc.yml, and never a lockfile. Graph members
   * (`lockfiles`, `skipped`, `installed`, `workspaces`, `nodes`, `node`,
   * `dependents`, `chains`, `needsInstall`, and `Declaration.installed`)
   * read the lockfiles the first time one is used, and keep what they read:
   * an edit changes the manifests, not what is installed.
   * @experimental
   */
  export interface Dependencies {
    /** The repository's package manager; null without a root package.json. */
    readonly packageManager: PackageManager | null;
    /**
     * The repository's packages: the root, then the workspaces it declares,
     * by dir. Without a workspace declaration, only the root. `{ all: true }`:
     * every package.json under the target (`.gitignore` respected,
     * `node_modules` skipped).
     */
    packages(options?: { all?: boolean }): Package[];
    /** A package by dir or by name, the repository's packages first; any package.json counts. */
    package(ref: string): Package | undefined;
    /**
     * The package that owns a file: the nearest of the repository's packages
     * at or above it; with `{ all: true }`, the nearest package.json.
     */
    packageOf(file: string, options?: { all?: boolean }): Package | undefined;
    /** Whether any of the repository's packages declares `name`. */
    uses(name: string, options?: KindsOption): boolean;
    /** Every declaration of `name` across the repository's packages (or those `in`), by package dir. */
    declarations(name: string, options?: EditScope): Declaration[];
    /** Catalogs: pnpm-workspace.yaml, bun's package.json, yarn's .yarnrc.yml. */
    catalogs(): Catalog[];

    /**
     * Set the range of `name` everywhere it is declared (or `in`, of
     * `kinds`). Peer dependencies change only when `kinds` names "peer". A
     * catalog ref edits its catalog entry once (with `in`, only when no
     * package outside `in` uses the entry); a workspace ref, and a range
     * not from the registry (`file:`, `link:`, git, a URL), are left alone;
     * an npm: alias keeps its target. The root's overrides that pin `name`
     * (`overrides`, `resolutions`, `pnpm.overrides`, pnpm-workspace.yaml's
     * `overrides`) get the range too; with `in` they are only reported.
     * What it leaves is in the result's `skipped`. The edits are the step's
     * file changes: shown in a dry run, written when the step ends.
     */
    bump(name: string, range: RangeOrUpdate, options?: EditScope): EditResult;
    /** Declare `name` in a package (default: the root) and section (default: prod); already there, its range is set. */
    add(
      name: string,
      range: string,
      options?: { to?: PackageRef; kind?: DependencyKind },
    ): EditResult;
    /**
     * Remove `name` from every section that declares it (or those in `kinds`,
     * `in`); peers only when `kinds` names "peer". Without `in`, the root's
     * overrides of `name` go too.
     */
    remove(name: string, options?: EditScope): EditResult;
    /**
     * Rename `from` to `to` where declared, keeping the section, and the
     * range unless `range` is given; peers only when `kinds` names "peer",
     * and never a workspace ref. Where `to` is already declared, the `from`
     * declaration is removed and `to` keeps its range (or gets `range`).
     * Without `in`, the root's overrides of `from` are renamed too.
     */
    rename(from: string, to: string, options?: EditScope & { range?: string }): EditResult;
    /** Every edit made through this object, in order. */
    readonly edits: readonly Edit[];
    /** package.json files that could not be read (not JSON, not UTF-8), with why: they are not in `packages`. */
    readonly unreadable: readonly { readonly file: string; readonly error: string }[];
    /**
     * Whether the lockfile is behind the manifests (reads the lockfiles).
     * yarn.lock keeps no workspace ranges, so on Yarn a changed range shows
     * only in the step that changed it.
     */
    needsInstall(): boolean;

    /** Lockfiles read, relative to the target; empty when there is none. Reads the lockfiles. */
    readonly lockfiles: readonly string[];
    /** Lockfiles found but not read, with why: a root lockfile that cannot be read is left out, not an error. */
    readonly skipped: readonly { readonly lockfile: string; readonly error: string }[];
    /** Installed versions of `name`, lowest first. */
    installed(name: string): string[];
    /** The repository's own packages as the lockfiles have them. */
    workspaces(): PackageNode[];
    /** Every node, or every installed version of `name`. */
    nodes(name?: string): PackageNode[];
    /** One node by name, or by name and version. Throws when several versions are installed and no version is given. */
    node(name: string, version?: string): PackageNode | undefined;
    /** Edges that declare a dependency on `name`, resolved or not, from the repository's own packages unless `includeThirdParty`. */
    dependents(name: string, options?: DependentsOptions): DependencyEdge[];
    /**
     * The shortest chain from each `from` (default: every one of the
     * repository's own packages) to any `to`, `from` first. A name means every
     * installed version of it; one that is not installed reaches nothing.
     * Chains pass through the repository's own packages.
     *
     * @example
     * ```ts
     * deps.chains({ to: "solid-js" }).map((chain) => chain.join(" > "))
     * // ["web@1.0.0 > @solidjs/router@0.15.3 > solid-js@1.9.5", ...]
     * ```
     */
    chains(options: {
      from?: NodeRef | readonly NodeRef[];
      to: NodeRef | readonly NodeRef[];
      kinds?: DependencyKind | readonly DependencyKind[];
    }): [from: PackageNode, ...rest: PackageNode[]][];

    /**
     * Install with the repository's package manager at the target's root, as
     * a step of the workflow body (the one member that works there; inside a
     * step it throws). The manager is the one `packageManager` names; the
     * root package.json and its lockfile must exist, and when `packageManager`
     * declares a version the installed manager must be that version. Nothing
     * else is overridden, so the repository's own settings apply (pnpm's
     * `minimumReleaseAge`, build approvals). A change the install makes to the
     * manager's config files (package.json, pnpm-workspace.yaml, .npmrc,
     * .yarnrc.yml, .yarnrc, bunfig.toml) fails the step with the change,
     * unless `allowConfigChanges` is set. It asks for approval as a shell
     * command does (`--approve=shell`); a dry run skips it. It is meant for
     * every ecosystem `codemod/deps` reads; npm, pnpm, Yarn and Bun for now.
     *
     * @example
     * ```ts
     * await step("Refresh the lockfile", dependencies().install());
     * await step("Check a frozen install", dependencies().install({ frozen: true }));
     * ```
     * @experimental
     */
    install(options?: InstallOptions): Task<Skippable<InstallResult>>;
  }

  /** @experimental */
  export interface InstallOptions {
    /** The install CI runs: fails when the lockfile is behind the manifests, and changes nothing. */
    frozen?: boolean;
    /** Keep changes the package manager makes to its own config files instead of failing the step. */
    allowConfigChanges?: boolean;
  }

  /**
   * What `dependencies().install()` did. In a dry run the step's result is
   * `{ skipped: true }`: nothing was installed.
   * @experimental
   */
  export interface InstallResult {
    manager: PackageManagerName;
    /** What `<manager> --version` printed. */
    version: string;
    /** The lockfile, relative to the target. */
    lockfile: string;
    /** The command that ran. */
    command: string;
    frozen: boolean;
    /** Lines the install added to and removed from the manager's config files (kept with `allowConfigChanges`). */
    configChanges: { file: string; added: string[]; removed: string[] }[];
  }

  /**
   * The repository's dependencies, inside a step (a function step, a
   * `forEachFile` callback, or a file they import). Reads its package.json
   * files now; its lockfiles (the root ones, or those `lockfiles` matches)
   * only when a graph member is first used. One object per step and options.
   * In the workflow body only `install()` works; the rest throws: read in a
   * step, so the answer is recorded. Not available on the Node.js host yet,
   * except `install()`.
   *
   * @example
   * ```ts
   * const users = await step(() => dependencies().declarations("solid-js").map((d) => d.package.dir));
   * await step(() => dependencies().bump("solid-js", "^1.9.0"));
   * ```
   * @experimental
   */
  export function dependencies(options?: { lockfiles?: Globs }): Dependencies;

  /** @experimental */
  export interface Release {
    version: string;
    yanked: boolean;
    prerelease: boolean;
    dependencies: Record<string, string>;
    peerDependencies: Record<string, string>;
    optionalDependencies: Record<string, string>;
    /** cargo only. */
    buildDependencies?: Record<string, string>;
    /** cargo only. */
    devDependencies?: Record<string, string>;
  }

  /** @experimental */
  export interface PackageReleases {
    ecosystem: Ecosystem;
    name: string;
    /** Oldest first. Empty when the registry does not know the package. */
    versions: Release[];
  }

  /**
   * Release metadata from npm, crates.io and PyPI. Usable inside a function step or
   * a `forEachFile` / `dependencyGraph` callback, so the answer is recorded
   * with the step; in the workflow body it rejects. Lookups are cached for the
   * run and asked once per package.
   * @experimental
   */
  export const registry: {
    npm(name: string): Promise<PackageReleases>;
    cargo(name: string): Promise<PackageReleases>;
    /** Releases carry no dependencies: PyPI lists them per file, not per release. */
    pypi(name: string): Promise<PackageReleases>;
  };

  type EcosystemOption = { ecosystem?: Ecosystem };
  /**
   * Version comparison with npm rules, Cargo's with `{ ecosystem: "cargo" }`, or PEP 440 with `{ ecosystem: "pypi" }`.
   * @experimental
   */
  export const semver: {
    /** true, false, or null when the range cannot be read (`workspace:`, `git:` ...). */
    satisfies(version: string, range: string, options?: EcosystemOption): boolean | null;
    compare(a: string, b: string, options?: EcosystemOption): -1 | 0 | 1;
    gt(a: string, b: string, options?: EcosystemOption): boolean;
    gte(a: string, b: string, options?: EcosystemOption): boolean;
    lt(a: string, b: string, options?: EcosystemOption): boolean;
    lte(a: string, b: string, options?: EcosystemOption): boolean;
    /** Whether `from` to `to` changes the left-most non-zero component (0.29 to 0.30 is breaking). */
    isBreaking(from: string, to: string, options?: EcosystemOption): boolean;
    isPrerelease(version: string, options?: EcosystemOption): boolean;
    /** The lowest version a range accepts: "^18.2.0" gives "18.2.0"; null when it cannot be read. */
    minVersion(range: string, options?: EcosystemOption): string | null;
    /** The major of a version, or of a range's lowest version: major("^18.2.0") is 18; null when unreadable. */
    major(versionOrRange: string, options?: EcosystemOption): number | null;
    /** The first version in a text, padded to three parts: "v1.2" gives "1.2.0", "pnpm@10.1.3" "10.1.3"; null when none. */
    coerce(text: string): string | null;
    /** The highest of `versions` the range accepts; null when none does. */
    maxSatisfying(
      versions: readonly string[],
      range: string,
      options?: EcosystemOption,
    ): string | null;
    /** Whether a range can be read (not git, file, a url, or a tag such as "latest"). */
    validRange(range: string, options?: EcosystemOption): boolean;
  };
}
