// Type tests for `codemod/deps`. Checked with `pnpm --filter codemod typecheck`;
// nothing here runs.

import { dependencies, dependencyGraph, semver } from "codemod/deps";
import type {
  Declaration,
  DependencyEdge,
  Edit,
  EditResult,
  Package,
  PackageNode,
  SkippedEdit,
} from "codemod/deps";
import { step } from "codemod/workflow";

type Equal<A, B> =
  (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
function expectType<T extends true>(_: T) {}

export default async function main() {
  // Options are optional; nodes are recorded as `name@version`.
  const chains = await step(dependencyGraph((g) => g.chains({ to: g.nodes("moment") })));
  expectType<Equal<typeof chains, readonly (readonly string[])[]>>(true);

  const users = await step(
    dependencyGraph({ lockfiles: "package-lock.json" }, (g) =>
      g.chains({ to: g.nodes("moment") }).map((chain) => ({
        dir: chain[0].dir,
        local: chain[0].local,
        via: chain.slice(1, -1).map((node) => node.name),
      })),
    ),
  );
  expectType<Equal<(typeof users)[number]["dir"], string | null>>(true);
  expectType<Equal<(typeof users)[number]["local"], boolean>>(true);

  await step(
    dependencyGraph((g) => {
      const moment = g.node("moment", "2.29.4");
      expectType<Equal<typeof moment, PackageNode | undefined>>(true);
      // @ts-expect-error renamed to installedBy
      moment?.dependents();
      // @ts-expect-error folded into g.chains({ to })
      moment?.workspacesReaching();
      // @ts-expect-error renamed to dir
      const _workspace = moment?.workspace;
      // @ts-expect-error renamed to local
      const _isWorkspace = moment?.isWorkspace;
      // @ts-expect-error includeThirdParty is a boolean
      g.dependents("moment", { includeThirdParty: "yes" });
      const declared = g.dependents("moment", { kinds: "prod", includeThirdParty: true });
      expectType<Equal<typeof declared, DependencyEdge[]>>(true);
      if (moment) {
        // @ts-expect-error includeThirdParty is a boolean
        moment.installedBy({ includeThirdParty: "yes" });
        const installed = moment.installedBy({ kinds: "dev" });
        expectType<Equal<typeof installed, DependencyEdge[]>>(true);
      }
      return moment
        ?.installedBy({ kinds: "prod", includeThirdParty: false })
        .map((edge) => edge.from);
    }),
  );

  // dependencies(): manifest reads, no lockfile.
  const solid = await step(() =>
    dependencies()
      .declarations("solid-js", { kinds: ["prod", "dev"] })
      .map((d) => ({
        dir: d.package.dir,
        range: d.resolved,
        major: semver.major(d.resolved ?? ""),
      })),
  );
  expectType<Equal<(typeof solid)[number]["dir"], string>>(true);
  expectType<Equal<(typeof solid)[number]["range"], string | null>>(true);
  expectType<Equal<(typeof solid)[number]["major"], number | null>>(true);

  await step(() => {
    const deps = dependencies({ lockfiles: "pnpm-lock.yaml" });
    const web = deps.package("apps/web");
    expectType<Equal<typeof web, Package | undefined>>(true);
    const declared = web?.declaration("solid-js");
    expectType<Equal<typeof declared, Declaration | undefined>>(true);
    // Lock queries return graph nodes.
    const installed = declared?.installed();
    expectType<Equal<typeof installed, PackageNode | null | undefined>>(true);
    const chains = deps.chains({ to: "solid-js", from: web ?? "apps/web" });
    expectType<Equal<(typeof chains)[number][0], PackageNode>>(true);
    // @ts-expect-error kinds are dependency kinds
    deps.declarations("solid-js", { kinds: "runtime" });
    const bumped = deps.bump("solid-js", (current) =>
      current.protocol === "catalog" ? "^1.9.5" : undefined,
    );
    expectType<Equal<typeof bumped, EditResult>>(true);
    const first: Edit | undefined = bumped[0];
    const skipped: readonly SkippedEdit[] = bumped.skipped;
    deps.add("@solidjs/meta", "^0.29.0", { to: "apps/web", kind: "prod" });
    deps.rename("solid-app-router", "@solidjs/router", { range: "^0.15.0" });
    deps.remove("solid-testing-library", { kinds: "dev", in: ["apps/web", "packages/ui"] });
    return { first, skipped, needsInstall: deps.needsInstall() };
  });

  // install() is a step of the workflow body.
  const installed = await step("Refresh the lockfile", dependencies().install());
  if (!installed.skipped) {
    expectType<Equal<typeof installed.manager, "npm" | "pnpm" | "yarn" | "bun">>(true);
    expectType<Equal<(typeof installed.configChanges)[number]["added"], readonly string[]>>(true);
  }
  await step(dependencies().install({ frozen: true, allowConfigChanges: false }));
  // @ts-expect-error install takes frozen and allowConfigChanges
  dependencies().install({ force: true });
}
