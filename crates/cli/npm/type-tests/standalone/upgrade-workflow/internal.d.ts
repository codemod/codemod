// `planUpgrade` is internal (crates/workflow/src/js/jssg_compat.ts): only the
// upgrade workflow the CLI embeds calls it, so the public types leave it out.
export {};

declare module "codemod/compat" {
  export interface UpgradePlan {
    package: string;
    create: { path: string; text: string }[];
    rewrite: { path: string; text: string }[];
    remove: string[];
    converted: { from: string; to: string }[];
    warnings: string[];
    notes: string[];
    problems: string[];
  }
  export function planUpgrade(path: string): UpgradePlan;
}
