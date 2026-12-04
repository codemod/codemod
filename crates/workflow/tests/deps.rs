//! `codemod/deps`: `dependencies()` on fixture repositories
//! (tests/fixtures/deps): manifest reads without lockfiles, manifest edits
//! through the step's files, and the lockfile graph read on first use.
//! `dependencyGraph` keeps its own tests in tasks.rs.

mod common;

use std::path::Path;

use common::{output, Harness};
use serde_json::{json, Value};

/// A harness whose target is a copy of `tests/fixtures/deps/<name>`.
fn fixture(name: &str) -> Harness {
    let h = Harness::new();
    let from = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/deps")
        .join(name);
    copy(&from, h.target.path());
    h
}

fn copy(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            std::fs::create_dir_all(&target).unwrap();
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// What `body` (statements, with `deps` = dependencies()) returns from one function step.
fn ask(h: &Harness, body: &str) -> Result<Value, String> {
    let source = format!(
        r#"
import {{ step }} from "codemod/workflow";
import {{ dependencies, semver }} from "codemod/deps";
export default async function main() {{
  return await step(() => {{
    const deps = dependencies();
    {body}
  }});
}}
"#
    );
    output(&h.start(&source, Value::Null))
}

fn value(h: &Harness, expression: &str) -> Value {
    ask(h, &format!("return {expression};")).unwrap()
}

// ── the evidence questions, one line each ─────────────────────────────────

#[test]
fn does_the_repo_use_x() {
    let h = fixture("npm-workspaces");
    assert_eq!(
        value(&h, r#"[deps.uses("moment"), deps.uses("left-pad")]"#),
        json!([true, false])
    );
}

#[test]
fn does_the_package_that_owns_this_file_use_x() {
    let h = fixture("no-lockfile");
    assert_eq!(
        value(
            &h,
            r#"deps.packageOf("apps/web/src/app/page.tsx")?.uses("next", { kinds: "prod" })"#
        ),
        json!(true)
    );
    // The same from a forEachFile callback, per file.
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() {
  const found = await step(forEachFile("apps/**/*.tsx", (file) =>
    dependencies().packageOf(file.path)?.uses("next", { kinds: "prod" })));
  return found.outputs;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([true]));
}

#[test]
fn bump_x_where_declared() {
    let h = fixture("npm-workspaces");
    let edits = value(&h, r#"deps.bump("moment", "^2.30.1")"#);
    assert_eq!(
        edits,
        json!([
            { "file": "packages/api/package.json", "package": "packages/api", "name": "moment", "kind": "prod", "from": "^2.29.4", "to": "^2.30.1" },
            { "file": "packages/shared/package.json", "package": "packages/shared", "name": "moment", "kind": "prod", "from": "^2.29.4", "to": "^2.30.1" },
        ])
    );
    assert_eq!(
        h.read("packages/shared/package.json"),
        "{\n  \"name\": \"@demo/shared\",\n  \"version\": \"1.0.0\",\n  \"dependencies\": {\n    \"moment\": \"^2.30.1\"\n  }\n}\n"
    );
}

#[test]
fn bump_through_a_pnpm_catalog() {
    let h = fixture("pnpm-catalogs");
    let edits = value(&h, r#"deps.bump("react", "^19.0.0")"#);
    // web declares react from the catalog; shared's peer range is skipped.
    assert_eq!(
        edits,
        json!([
            { "file": "pnpm-workspace.yaml", "package": null, "name": "react", "kind": "catalog", "from": "^18.2.0", "to": "^19.0.0" },
        ])
    );
    assert!(h
        .read("pnpm-workspace.yaml")
        .contains("catalog:\n  react: ^19.0.0\n"));
    assert!(h
        .read("packages/web/package.json")
        .contains("\"react\": \"catalog:\""));
}

#[test]
fn bump_only_some_kinds_or_with_a_function() {
    let h = fixture("pnpm-catalogs");
    let edits = value(
        &h,
        r#"deps.bump("lodash", (d) => semver.major(d.resolved) === 3 ? "^4.17.21" : undefined)"#,
    );
    assert_eq!(edits.as_array().unwrap().len(), 1);
    assert!(h
        .read("packages/shared/package.json")
        .contains("\"lodash\": \"^4.17.21\""));
    let edits = value(
        &h,
        r#"deps.bump("react", "^19.0.0", { kinds: ["prod", "dev"] })"#,
    );
    assert_eq!(edits[0]["kind"], json!("catalog"));
    assert!(h
        .read("packages/shared/package.json")
        .contains("\"react\": \">=17\""));
}

#[test]
fn edits_skip_peers_unless_kinds_names_them_and_say_what_they_skipped() {
    let h = fixture("pnpm-catalogs");
    assert_eq!(
        value(
            &h,
            r#"(({ length, skipped }) => ({ length, skipped }))(deps.bump("react", "^19.0.0"))"#
        ),
        json!({
            "length": 1,
            "skipped": [{ "file": "packages/shared/package.json", "package": "packages/shared", "name": "react", "kind": "peer", "range": ">=17", "reason": "peer" }],
        })
    );
    // Removing and renaming skip peers too.
    assert_eq!(
        value(
            &h,
            r#"[deps.remove("react").skipped.map((s) => s.reason), deps.rename("react", "preact").skipped.length]"#
        ),
        json!([["peer"], 1])
    );
    assert!(h
        .read("packages/shared/package.json")
        .contains("\"react\": \">=17\""));
    // Naming "peer" edits them, and nothing is skipped.
    assert_eq!(
        value(
            &h,
            r#"(({ skipped, ...edits }) => [edits[0], skipped])(deps.bump("react", "^19.0.0", { kinds: ["peer"] }))"#
        ),
        json!([
            { "file": "packages/shared/package.json", "package": "packages/shared", "name": "react", "kind": "peer", "from": ">=17", "to": "^19.0.0" },
            [],
        ])
    );
}

#[test]
fn edits_leave_workspace_refs_and_say_so() {
    let h = fixture("pnpm-catalogs");
    assert_eq!(
        value(
            &h,
            r#"(({ length, skipped }) => ({ length, skipped }))(deps.bump("@demo/shared", "^2.0.0"))"#
        ),
        json!({
            "length": 0,
            "skipped": [{ "file": "packages/web/package.json", "package": "packages/web", "name": "@demo/shared", "kind": "prod", "range": "workspace:^", "reason": "workspace" }],
        })
    );
    assert!(h
        .read("packages/web/package.json")
        .contains("\"@demo/shared\": \"workspace:^\""));
    // In a step's result, only the edits are recorded.
    assert_eq!(
        value(&h, r#"deps.bump("@demo/shared", "^2.0.0")"#),
        json!([])
    );
}

#[test]
fn without_workspaces_only_the_root_package_counts() {
    let h = fixture("single");
    h.write(
        "examples/demo/package.json",
        "{\n  \"name\": \"demo\",\n  \"dependencies\": {\n    \"left-pad\": \"^1.3.0\"\n  }\n}\n",
    );
    assert_eq!(
        value(
            &h,
            r#"({
              packages: deps.packages(),
              all: deps.packages({ all: true }),
              member: deps.packages({ all: true }).map((p) => p.member),
              uses: deps.uses("left-pad"),
              owner: deps.packageOf("examples/demo/index.js")?.dir,
              nearest: deps.packageOf("examples/demo/index.js", { all: true })?.dir,
            })"#
        ),
        json!({
            "packages": ["single@1.0.0"],
            "all": ["single@1.0.0", "demo"],
            "member": [true, false],
            "uses": false,
            "owner": ".",
            "nearest": "examples/demo",
        })
    );
    // A package found with { all: true } can still be edited, by itself or by dir.
    value(
        &h,
        r#"deps.packages({ all: true })[1].bump("left-pad", "^1.4.0")"#,
    );
    assert!(h
        .read("examples/demo/package.json")
        .contains("\"left-pad\": \"^1.4.0\""));
    let edits = value(&h, r#"deps.remove("left-pad", { in: "examples/demo" })"#);
    assert_eq!(edits[0]["from"], json!("^1.4.0"));
}

#[test]
fn bump_through_a_bun_catalog() {
    let h = fixture("bun-catalogs");
    let edits = value(&h, r#"deps.bump("react", "^19.0.0")"#);
    assert_eq!(
        edits,
        json!([{ "file": "package.json", "package": null, "name": "react", "kind": "catalog", "from": "^18.2.0", "to": "^19.0.0" }])
    );
    assert!(h
        .read("package.json")
        .contains("\"catalog\": {\n      \"react\": \"^19.0.0\"\n    }"));
    assert!(h
        .read("package.json")
        .contains("\"dependencies\": {\n    \"react\": \"catalog:\"\n  }"));
}

#[test]
fn add_remove_rename() {
    let h = fixture("single");
    value(&h, r#"deps.add("vitest", "^3.0.0", { kind: "dev" })"#);
    value(&h, r#"deps.remove("chalk")"#);
    assert_eq!(
        h.read("package.json"),
        "{\n  \"name\": \"single\",\n  \"version\": \"1.0.0\",\n  \"dependencies\": {},\n  \"devDependencies\": {\n    \"mocha\": \"^10.0.0\",\n    \"vitest\": \"^3.0.0\"\n  }\n}\n"
    );

    let h = fixture("yarn-berry");
    let edits = value(
        &h,
        r#"deps.rename("react-router-dom", "react-router", { range: "^7.0.0" })"#,
    );
    assert_eq!(
        edits,
        json!([{ "file": "packages/app/package.json", "package": "packages/app", "name": "react-router", "kind": "prod", "from": "^6.20.0", "to": "^7.0.0", "renamedFrom": "react-router-dom" }])
    );
    assert!(h
        .read("packages/app/package.json")
        .contains("\"express\": \"^4.18.0\",\n    \"react-router\": \"^7.0.0\"\n"));
}

#[test]
fn rename_onto_a_name_the_package_already_declares() {
    let h = fixture("yarn-berry");
    h.write(
        "packages/app/package.json",
        "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"react-router\": \"^6.20.0\",\n    \"react-router-dom\": \"^6.20.0\"\n  }\n}\n",
    );
    let edits = value(
        &h,
        r#"deps.rename("react-router-dom", "react-router", { range: "^7.0.0" })"#,
    );
    assert_eq!(edits[0]["to"], json!("^7.0.0"));
    assert_eq!(
        h.read("packages/app/package.json"),
        "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"react-router\": \"^7.0.0\"\n  }\n}\n"
    );
}

#[test]
fn bump_leaves_paths_links_and_git_ranges_and_says_so() {
    let h = fixture("single");
    h.write(
        "package.json",
        "{\n  \"name\": \"single\",\n  \"dependencies\": {\n    \"chalk\": \"file:./vendor/chalk\",\n    \"left-pad\": \"github:a/left-pad\",\n    \"sw\": \"npm:string-width@^4.2.0\"\n  }\n}\n",
    );
    let result = ask(
        &h,
        r#"const edits = [deps.bump("chalk", "^5.0.0"), deps.bump("left-pad", "^2.0.0"), deps.bump("sw", "^5.0.0")];
           return { edits: edits.flat().map((e) => e.to), skipped: edits.flatMap((e) => e.skipped).map((s) => [s.name, s.reason]) };"#,
    )
    .unwrap();
    assert_eq!(
        result,
        json!({
            "edits": ["npm:string-width@^5.0.0"],
            "skipped": [["chalk", "protocol"], ["left-pad", "protocol"]],
        })
    );
    assert!(h
        .read("package.json")
        .contains("\"chalk\": \"file:./vendor/chalk\""));
}

#[test]
fn bump_brings_the_root_overrides_along() {
    let h = fixture("single");
    h.write(
        "package.json",
        "{\n  \"name\": \"single\",\n  \"dependencies\": {\n    \"chalk\": \"^4.1.2\"\n  },\n  \"overrides\": {\n    \"chalk\": \"^4.1.2\",\n    \"x\": {\n      \"chalk\": \"4.0.0\"\n    }\n  }\n}\n",
    );
    let result = ask(
        &h,
        r#"const edits = deps.bump("chalk", "^5.0.0");
           return { edits: edits.map((e) => [e.kind, e.to]), skipped: edits.skipped.map((s) => [s.name, s.reason]) };"#,
    )
    .unwrap();
    assert_eq!(
        result,
        json!({
            "edits": [["prod", "^5.0.0"], ["override", "^5.0.0"]],
            "skipped": [["x>chalk", "override"]],
        })
    );
    assert!(h
        .read("package.json")
        .contains("\"overrides\": {\n    \"chalk\": \"^5.0.0\","));
    // Limited to some packages, the root's overrides are only reported.
    let skipped = value(
        &h,
        r#"deps.bump("chalk", "^5.1.0", { in: "." }).skipped.map((s) => s.name)"#,
    );
    assert_eq!(skipped, json!(["chalk", "x>chalk"]));
}

#[test]
fn bump_in_one_package_leaves_a_catalog_entry_others_share() {
    let h = fixture("bun-catalogs");
    let result = value(
        &h,
        r#"(({ length, skipped }) => ({ length, skipped: skipped.map((s) => [s.package, s.reason]) }))(deps.bump("react", "^19.0.0", { in: "packages/ui" }))"#,
    );
    assert_eq!(
        result,
        json!({ "length": 0, "skipped": [["packages/ui", "catalog"]] })
    );
    assert!(h.read("package.json").contains("\"react\": \"^18.2.0\""));
    // Every package that uses the entry is in scope: it is edited.
    let edits = value(
        &h,
        r#"deps.bump("react", "^19.0.0", { in: [".", "packages/ui"] })"#,
    );
    assert_eq!(edits[0]["kind"], json!("catalog"));
}

#[test]
fn bump_through_an_anchored_catalog_entry() {
    let h = fixture("pnpm-catalogs");
    h.write(
        "pnpm-workspace.yaml",
        "packages:\n  - packages/*\n\ncatalog:\n  react: &react ^18.2.0\n  react-dom: *react\n\ncatalogs:\n  legacy:\n    moment: 2.29.4\n",
    );
    h.write(
        "packages/web/package.json",
        "{\n  \"name\": \"@demo/web\",\n  \"version\": \"1.0.0\",\n  \"dependencies\": {\n    \"react\": \"catalog:\",\n    \"react-dom\": \"catalog:\"\n  }\n}\n",
    );
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("react", { kinds: "prod" }).concat(deps.declarations("react-dom")).map((d) => d.resolved)"#
        ),
        json!(["^18.2.0", "^18.2.0"])
    );
    let edits = value(
        &h,
        r#"deps.bump("react", "^19.0.0").map((e) => [e.name, e.from, e.to])"#,
    );
    assert_eq!(
        edits,
        json!([
            ["react", "^18.2.0", "^19.0.0"],
            ["react-dom", "^18.2.0", "^19.0.0"]
        ])
    );
    assert!(h
        .read("pnpm-workspace.yaml")
        .contains("catalog:\n  react: &react ^19.0.0\n  react-dom: *react\n"));
}

#[test]
fn a_package_json_with_a_byte_order_mark_is_read_and_unreadable_ones_are_listed() {
    let h = fixture("npm-workspaces");
    let api = h.read("packages/api/package.json");
    h.write("packages/api/package.json", &format!("\u{feff}{api}"));
    h.write("packages/web/package.json", "{ \"name\": ");
    assert_eq!(
        value(
            &h,
            r#"({ users: deps.declarations("moment").map((d) => d.package.dir), unreadable: deps.unreadable.map((u) => u.file) })"#
        ),
        json!({ "users": ["packages/api", "packages/shared"], "unreadable": ["packages/web/package.json"] })
    );
    value(&h, r#"deps.bump("moment", "^2.30.1")"#);
    let api = h.read("packages/api/package.json");
    assert!(api.starts_with('\u{feff}') && api.contains("\"moment\": \"^2.30.1\""));
}

#[test]
fn add_next_to_an_existing_dependency_in_the_same_section() {
    let h = fixture("yarn-berry");
    value(
        &h,
        r#"deps.declarations("express").flatMap((d) => d.package.add("mime-types", "^3.0.0", { kind: d.kind }))"#,
    );
    assert!(h.read("packages/app/package.json").contains(
        "\"express\": \"^4.18.0\",\n    \"mime-types\": \"^3.0.0\",\n    \"react-router-dom\""
    ));
}

#[test]
fn which_version_declared_and_installed() {
    let h = fixture("pnpm-catalogs");
    assert_eq!(
        value(&h, r#"deps.declarations("react").map((d) => d.resolved)"#),
        json!([">=17", "^18.2.0"])
    );
    assert_eq!(
        value(&h, r#"deps.installed("lodash")"#),
        json!(["3.10.1", "4.17.21"])
    );
    let h = fixture("npm-workspaces");
    assert_eq!(value(&h, r#"deps.installed("moment")"#), json!(["2.29.4"]));
    assert_eq!(
        value(
            &h,
            r#"deps.package("packages/api").declaration("moment").installed()"#
        ),
        json!("moment@2.29.4")
    );
}

#[test]
fn range_checks_without_hand_rolled_regexes() {
    let h = fixture("no-lockfile");
    assert_eq!(
        value(
            &h,
            r#"[
              deps.declarations("zod").some((d) => semver.major(d.resolved ?? "") === 3),
              deps.declarations("zod").map((d) => d.accepts("4.1.0")),
              semver.lt(deps.declarations("zod")[0].minVersion()!, "5.0.0"),
              semver.coerce("pnpm@10.1.3"),
              semver.maxSatisfying(["3.22.0", "3.23.8", "4.0.0"], "^3.22.0"),
            ]"#
        ),
        json!([true, [false, true, true], true, "10.1.3", "3.23.8"])
    );
}

#[test]
fn which_package_manager() {
    for (name, expected) in [
        (
            "npm-workspaces",
            json!(["npm", null, "package-lock.json", "lockfile"]),
        ),
        (
            "pnpm-catalogs",
            json!(["pnpm", "9.12.0", "pnpm-lock.yaml", "packageManager"]),
        ),
        (
            "yarn-berry",
            json!(["yarn", "4.5.0", "yarn.lock", "packageManager"]),
        ),
        ("bun-catalogs", json!(["bun", null, "bun.lock", "lockfile"])),
        (
            "single",
            json!(["npm", null, "package-lock.json", "lockfile"]),
        ),
        ("no-lockfile", json!(["npm", null, null, "default"])),
    ] {
        let h = fixture(name);
        let pm = value(&h, "deps.packageManager");
        assert_eq!(
            json!([
                pm["name"],
                pm["version"],
                pm["lockfile"],
                pm["detectedFrom"]
            ]),
            expected,
            "{name}"
        );
    }
    assert_eq!(
        value(&fixture("pnpm-catalogs"), "deps.packageManager?.name"),
        json!("pnpm")
    );
}

#[test]
fn which_of_my_packages_declare_x_and_in_which_section() {
    let h = fixture("npm-workspaces");
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("moment").map((d) => d.package.dir)"#
        ),
        json!(["packages/api", "packages/shared"])
    );
    let h = fixture("no-lockfile");
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("zod").filter((d) => d.kind !== "dev").map((d) => [d.package.dir, d.kind])"#
        ),
        json!([["apps/web", "prod"], ["packages/lib", "peer"]])
    );
}

#[test]
fn list_my_packages_and_find_the_owner_of_a_file() {
    let h = fixture("npm-workspaces");
    assert_eq!(
        value(&h, "deps.packages().map((p) => p.name)"),
        json!(["workflow-v2-demo", "@demo/api", "@demo/shared", "@demo/web"])
    );
    assert_eq!(
        value(&h, "deps.packages()"),
        json!([
            "workflow-v2-demo@0.0.0",
            "@demo/api@1.0.0",
            "@demo/shared@1.0.0",
            "@demo/web@1.0.0"
        ])
    );
    let h = fixture("no-lockfile");
    assert_eq!(
        value(&h, r#"deps.packageOf("apps/web/src/app/page.tsx")?.dir"#),
        json!("apps/web")
    );
    assert_eq!(value(&h, r#"deps.packageOf("README.md")?.dir"#), json!("."));
}

#[test]
fn what_catalog_and_workspace_refs_resolve_to() {
    let h = fixture("pnpm-catalogs");
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("react", { kinds: "prod" }).map((d) => [d.range, d.resolved, d.catalog])"#
        ),
        json!([["catalog:", "^18.2.0", { "name": "default", "file": "pnpm-workspace.yaml" }]])
    );
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("moment").map((d) => [d.range, d.resolved, d.catalog.name])"#
        ),
        json!([["catalog:legacy", "2.29.4", "legacy"]])
    );
    assert_eq!(
        value(
            &h,
            r#"(({ range, resolved, protocol, local }) => [range, resolved, protocol, local.dir])(deps.package("@demo/web").declaration("@demo/shared"))"#
        ),
        json!(["workspace:^", "^1.2.0", "workspace", "packages/shared"])
    );
    let h = fixture("bun-catalogs");
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("react").map((d) => [d.package.dir, d.resolved, d.catalog.file])"#
        ),
        json!([
            [".", "^18.2.0", "package.json"],
            ["packages/ui", "^18.2.0", "package.json"]
        ])
    );
}

#[test]
fn which_ranges_can_be_read() {
    let h = fixture("no-lockfile");
    assert_eq!(
        value(
            &h,
            r#"deps.package("apps/web").declarations().map((d) => [d.name, d.protocol, d.readable])"#
        ),
        json!([
            ["@acme/lib", "workspace", true],
            ["next", "registry", true],
            ["ui-kit", "other", false],
            ["zod", "registry", true],
        ])
    );
}

#[test]
fn needs_install_compares_the_manifests_with_the_lockfile() {
    for name in [
        "npm-workspaces",
        "pnpm-catalogs",
        "yarn-berry",
        "bun-catalogs",
        "single",
    ] {
        assert_eq!(
            value(&fixture(name), "deps.needsInstall()"),
            json!(false),
            "{name}"
        );
    }
    assert_eq!(
        value(&fixture("no-lockfile"), "deps.needsInstall()"),
        json!(true)
    );
    let h = fixture("single");
    assert_eq!(
        value(
            &h,
            r#"[deps.needsInstall(), deps.bump("chalk", "^5.0.0").length, deps.needsInstall()]"#
        ),
        json!([false, 1, true])
    );
    // The next step reads the edited manifest from disk: still behind the lockfile.
    assert_eq!(value(&h, "deps.needsInstall()"), json!(true));
}

#[test]
fn needs_install_after_a_catalog_bump() {
    for name in ["pnpm-catalogs", "bun-catalogs"] {
        let h = fixture(name);
        assert_eq!(
            value(
                &h,
                r#"[deps.needsInstall(), deps.bump("react", "^19.0.0").length, deps.needsInstall()]"#
            ),
            json!([false, 1, true]),
            "{name}"
        );
        // The lockfile recorded the catalog's old range: later steps see it too.
        assert_eq!(value(&h, "deps.needsInstall()"), json!(true), "{name}");
    }
}

#[test]
/// The documented limit on Yarn: yarn.lock keeps no workspace ranges, so the
/// graph takes them from package.json. The step that bumps sees the change;
/// a later step reads the bumped package.json and cannot.
fn needs_install_on_yarn_sees_a_bumped_range_only_in_the_step_that_bumped_it() {
    let h = fixture("yarn-berry");
    assert_eq!(
        value(
            &h,
            r#"[deps.needsInstall(), deps.bump("express", "^4.19.0").length, deps.needsInstall()]"#
        ),
        json!([false, 1, true])
    );
    assert_eq!(value(&h, "deps.needsInstall()"), json!(false));
    // Added and removed dependencies show in later steps too.
    assert_eq!(
        value(&h, r#"deps.add("zod", "^3.0.0", { to: "app" }).length"#),
        json!(1)
    );
    assert_eq!(value(&h, "deps.needsInstall()"), json!(true));
}

// ── graph ─────────────────────────────────────────────────────────────────

#[test]
fn chains_to_x() {
    let h = fixture("npm-workspaces");
    assert_eq!(
        value(
            &h,
            r#"deps.chains({ to: "moment" }).map((c) => c.join(" > "))"#
        ),
        json!([
            "@demo/api@1.0.0 > moment@2.29.4",
            "@demo/shared@1.0.0 > moment@2.29.4",
            "@demo/web@1.0.0 > @demo/shared@1.0.0 > moment@2.29.4",
        ])
    );
    // A name that is not installed reaches nothing; a package can start a chain.
    assert_eq!(value(&h, r#"deps.chains({ to: "left-pad" })"#), json!([]));
    assert_eq!(
        value(
            &h,
            r#"deps.chains({ from: deps.package("@demo/web"), to: "moment" })"#
        ),
        json!([["@demo/web@1.0.0", "@demo/shared@1.0.0", "moment@2.29.4"]])
    );
}

#[test]
fn why_is_x_installed() {
    let h = fixture("pnpm-catalogs");
    assert_eq!(
        value(
            &h,
            r#"deps.nodes("lodash").map((n) => [String(n), n.installedBy({ includeThirdParty: true }).map((e) => String(e.from))])"#
        ),
        json!([
            ["lodash@3.10.1", ["@demo/shared@1.2.0"]],
            ["lodash@4.17.21", ["@demo/web@1.0.0"]]
        ])
    );
}

#[test]
fn dependents_of_my_package() {
    let h = fixture("npm-workspaces");
    assert_eq!(
        value(
            &h,
            r#"deps.dependents("@demo/shared").map((e) => e.from.dir)"#
        ),
        json!(["packages/api", "packages/web"])
    );
    let h = fixture("no-lockfile");
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("@acme/lib").map((d) => d.package.dir)"#
        ),
        json!(["apps/web"])
    );
}

// ── semantics ─────────────────────────────────────────────────────────────

#[test]
fn the_graph_loads_on_first_use_and_stays_as_loaded_after_an_edit() {
    let h = fixture("single");
    assert_eq!(
        value(
            &h,
            r#"({
              before: deps.installed("chalk"),
              edited: deps.bump("chalk", "^5.0.0").map((e) => e.to),
              declared: deps.declarations("chalk").map((d) => d.range),
              installed: deps.installed("chalk"),
              lockfile: deps.lockfiles,
            })"#
        ),
        json!({ "before": ["4.1.2"], "edited": ["^5.0.0"], "declared": ["^5.0.0"], "installed": ["4.1.2"], "lockfile": ["package-lock.json"] })
    );
}

#[test]
fn reads_work_without_a_lockfile_and_the_graph_is_empty() {
    let h = fixture("no-lockfile");
    assert_eq!(
        value(
            &h,
            r#"[deps.packages().length, deps.lockfiles, deps.installed("zod"), deps.chains({ to: "zod" })]"#
        ),
        json!([3, [], [], []])
    );
}

#[test]
fn nodes_and_packages_in_a_step_result_are_recorded_as_text() {
    let h = fixture("npm-workspaces");
    assert_eq!(
        ask(&h, r#"return { nodes: deps.nodes("moment"), declaration: deps.declarations("moment")[0] };"#).unwrap(),
        json!({
            "nodes": ["moment@2.29.4"],
            "declaration": { "package": "packages/api", "name": "moment", "range": "^2.29.4", "kind": "prod", "resolved": "^2.29.4" },
        })
    );
}

#[test]
fn a_dry_run_shows_the_edit_to_later_steps_and_writes_nothing() {
    let h = fixture("single");
    let before = h.read("package.json");
    let report = h.dry_run(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() {
  const edits = await step(() => dependencies().bump("chalk", "^5.0.0"));
  const range = await step(() => dependencies().declarations("chalk")[0].range);
  return { edits: edits.map((e) => e.to), range };
}
"#,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "edits": ["^5.0.0"], "range": "^5.0.0" })
    );
    assert_eq!(h.read("package.json"), before);
}

#[test]
fn scripts_are_read_set_and_removed_with_other_edits_to_the_manifest() {
    let h = fixture("single");
    h.write(
        "package.json",
        "{\n  \"name\": \"single\",\n  \"scripts\": {\n    \"dev\": \"next dev\",\n    \"lint\": \"next lint\",\n    \"odd\": 1\n  },\n  \"dependencies\": {\n    \"chalk\": \"^4.1.2\"\n  }\n}\n",
    );
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() {
  return step("Scripts", () => {
    const deps = dependencies();
    const before = { ...deps.package(".").scripts };
    const set = deps.package(".").setScript("dev", "vite dev");
    deps.package(".").setScript("start", "vite preview");
    deps.package(".").removeScript("lint");
    const none = deps.package(".").removeScript("missing");
    deps.add("vite", "^7.0.0", { kind: "dev" });
    return { before, set, none, after: deps.package(".").scripts, kinds: deps.edits.map((e) => e.kind) };
  });
}
"#,
        Value::Null,
    );
    let result = output(&report).unwrap();
    assert_eq!(
        result["before"],
        json!({ "dev": "next dev", "lint": "next lint" })
    );
    assert_eq!(
        result["set"],
        json!([{ "file": "package.json", "package": ".", "name": "dev", "kind": "script", "from": "next dev", "to": "vite dev" }])
    );
    assert_eq!(result["none"], json!([]));
    assert_eq!(
        result["after"],
        json!({ "dev": "vite dev", "start": "vite preview" })
    );
    assert_eq!(
        result["kinds"],
        json!(["script", "script", "script", "dev"])
    );
    assert_eq!(
        h.read("package.json"),
        "{\n  \"name\": \"single\",\n  \"scripts\": {\n    \"dev\": \"vite dev\",\n    \"odd\": 1,\n    \"start\": \"vite preview\"\n  },\n  \"dependencies\": {\n    \"chalk\": \"^4.1.2\"\n  },\n  \"devDependencies\": {\n    \"vite\": \"^7.0.0\"\n  }\n}\n"
    );
}

#[test]
fn dependencies_runs_inside_steps_not_in_the_body() {
    let h = fixture("single");
    let report = h.start(
        r#"
import { dependencies } from "codemod/deps";
export default async function main() { return dependencies().packages(); }
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(
        error.contains("dependencies() must run inside a step"),
        "{error}"
    );
}

// ── manifest reads never need a lockfile ──────────────────────────────────

#[test]
fn a_malformed_root_lockfile_is_ignored_by_declaration_reads() {
    let h = fixture("no-lockfile");
    h.write("package-lock.json", "{ this is not json");
    h.write("pnpm-lock.yaml", ":\n  - [unclosed");
    assert_eq!(
        value(
            &h,
            r#"deps.declarations("next").map((d) => [d.package.dir, d.range])"#
        ),
        json!([["apps/web", "^14.0.0"]])
    );
    // Asked for, the lockfiles that cannot be read are skipped, not fatal.
    let graph = value(
        &h,
        r#"({ lockfiles: deps.lockfiles, skipped: deps.skipped.map((s) => s.lockfile).sort(), installed: deps.installed("next") })"#,
    );
    assert_eq!(
        graph,
        json!({ "lockfiles": [], "skipped": ["package-lock.json", "pnpm-lock.yaml"], "installed": [] })
    );
}

#[cfg(unix)]
#[test]
fn an_unreadable_root_lockfile_is_ignored_by_declaration_reads() {
    use std::os::unix::fs::PermissionsExt;
    let h = fixture("solid-catalogs");
    let lockfile = h.target.path().join("pnpm-lock.yaml");
    std::fs::set_permissions(&lockfile, std::fs::Permissions::from_mode(0o000)).unwrap();
    let read = ask(
        &h,
        r#"return {
          pm: deps.packageManager?.name,
          ranges: deps.declarations("solid-js").map((d) => [d.package.dir, d.kind, d.resolved]),
        };"#,
    );
    std::fs::set_permissions(&lockfile, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        read.unwrap(),
        json!({
            "pm": "pnpm",
            "ranges": [
                ["apps/web", "prod", "^1.9.0"],
                ["packages/ui", "prod", "^1.9.0"],
                ["packages/ui", "peer", "^1.8.0"],
            ],
        })
    );
}

// ── Solid: catalogs, workspace excludes, and the lockfile on request ──────

#[test]
fn solid_declarations_follow_the_catalog_and_the_workspace_excludes() {
    let h = fixture("solid-catalogs");
    assert_eq!(
        value(
            &h,
            r#"({
              members: deps.packages().map((p) => p.dir),
              all: deps.packages({ all: true }).map((p) => [p.dir, p.member]),
              solid: deps.declarations("solid-js", { kinds: ["prod", "dev"] }).map((d) => ({
                dir: d.package.dir, range: d.range, protocol: d.protocol, resolved: d.resolved,
                catalog: d.catalog, major: semver.major(d.resolved ?? ""),
              })),
              ui: deps.declarations("@demo/ui").map((d) => [d.protocol, d.resolved, d.local?.dir]),
              owner: deps.packageOf("apps/web/src/app.tsx")?.name,
              catalogs: deps.catalogs(),
            })"#
        ),
        json!({
            "members": [".", "apps/web", "packages/ui"],
            "all": [
                [".", true], ["apps/web", true], ["examples/counter", false],
                ["packages/legacy", false], ["packages/ui", true],
            ],
            "solid": [
                { "dir": "apps/web", "range": "catalog:", "protocol": "catalog", "resolved": "^1.9.0",
                  "catalog": { "name": "default", "file": "pnpm-workspace.yaml" }, "major": 1 },
                { "dir": "packages/ui", "range": "catalog:", "protocol": "catalog", "resolved": "^1.9.0",
                  "catalog": { "name": "default", "file": "pnpm-workspace.yaml" }, "major": 1 },
            ],
            "ui": [["workspace", "^0.3.0", "packages/ui"]],
            "owner": "@demo/web",
            "catalogs": [{ "name": "default", "file": "pnpm-workspace.yaml",
                           "entries": { "solid-js": "^1.9.0", "@solidjs/router": "^0.15.0" } }],
        })
    );
}

#[test]
fn solid_lock_queries_resolve_installed_and_transitive_versions() {
    let h = fixture("solid-catalogs");
    assert_eq!(
        value(
            &h,
            r#"({
              installed: deps.installed("solid-js"),
              web: deps.package("apps/web").declaration("solid-js").installed()?.toString(),
              transitive: deps.chains({ to: deps.node("solid-js", "1.8.22") }).map((c) => c.join(" > ")),
              direct: deps.chains({ from: deps.package("apps/web"), to: deps.node("solid-js", "1.9.5") }).map((c) => c.join(" > ")),
              byName: deps.chains({ to: "solid-js" }).map((c) => c.join(" > ")),
              lockfiles: deps.lockfiles,
              needsInstall: deps.needsInstall(),
            })"#
        ),
        json!({
            "installed": ["1.8.22", "1.9.5"],
            "web": "solid-js@1.9.5",
            "transitive": ["@demo/web@1.0.0 > vite-plugin-solid@2.11.6 > solid-refresh@0.6.3 > solid-js@1.8.22"],
            "direct": ["@demo/web@1.0.0 > solid-js@1.9.5"],
            "byName": ["@demo/web@1.0.0 > solid-js@1.9.5", "@demo/ui@0.3.0 > solid-js@1.9.5"],
            "lockfiles": ["pnpm-lock.yaml"],
            "needsInstall": false,
        })
    );
}

#[test]
fn solid_bump_edits_the_catalog_once_and_leaves_the_peer() {
    let h = fixture("solid-catalogs");
    let result = ask(
        &h,
        r#"const edits = deps.bump("solid-js", "^1.9.5");
           return { edits, skipped: edits.skipped.map((s) => [s.package, s.reason]) };"#,
    )
    .unwrap();
    assert_eq!(
        result,
        json!({
            "edits": [
                { "file": "pnpm-workspace.yaml", "package": null, "name": "solid-js", "kind": "catalog", "from": "^1.9.0", "to": "^1.9.5" },
            ],
            "skipped": [["packages/ui", "peer"]],
        })
    );
    assert!(h
        .read("pnpm-workspace.yaml")
        .contains("  solid-js: ^1.9.5\n  \"@solidjs/router\": ^0.15.0\n"));
    // Excluded and example packages are not members, so they are not edited.
    assert!(h
        .read("packages/legacy/package.json")
        .contains("\"solid-js\": \"^1.6.0\""));
    assert!(h
        .read("examples/counter/package.json")
        .contains("\"solid-js\": \"^1.7.0\""));
}

#[test]
fn dependency_graph_still_works_beside_dependencies() {
    let h = fixture("solid-catalogs");
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies, dependencyGraph } from "codemod/deps";
export default async function main() {
  const graph = await step(dependencyGraph((g) => g.nodes("solid-js").map(String)));
  const declared = await step(() => dependencies().declarations("solid-js").map((d) => d.package.dir));
  return { graph, declared };
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "graph": ["solid-js@1.8.22", "solid-js@1.9.5"], "declared": ["apps/web", "packages/ui", "packages/ui"] })
    );
}
