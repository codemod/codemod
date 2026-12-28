//! `planUpgrade()` of `codemod/compat`: what `codemod workflow upgrade`
//! would change in one 1.x package, read through the run's view of the
//! target and written nowhere. The upgrade workflow the CLI embeds makes the
//! changes with `forEachFile` and `files.create`, so they go through the
//! engine (dry-run diff, approval, one commit).
//!
//! A package that cannot be upgraded comes back with `problems` and no
//! files, so the workflow can report every blocked package before it writes
//! anything.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde::Serialize;

use super::reader::{lexical, Reader};
use super::{upgrade_file_with, Translated};

/// What upgrading one package changes. Paths are relative to the target,
/// with `/`.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct UpgradePlan {
    /// The package directory (`.` for the target itself).
    pub package: String,
    /// New files: each workflow.ts, and support files under `__codemod_v1/`.
    pub create: Vec<PlannedFile>,
    /// Files changed in place: transforms with rewritten imports, and
    /// codemod.yaml pointing at the new workflow files.
    pub rewrite: Vec<PlannedFile>,
    /// The YAML workflow files the TypeScript replaces.
    pub remove: Vec<String>,
    /// Each YAML workflow and the workflow.ts it becomes.
    pub converted: Vec<Converted>,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
    /// Why the package cannot be upgraded; with any, the plan has no files.
    pub problems: Vec<String>,
}

impl UpgradePlan {
    /// With problems, the plan changes nothing.
    pub(crate) fn blocked(&mut self) {
        self.create.clear();
        self.rewrite.clear();
        self.remove.clear();
        self.converted.clear();
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PlannedFile {
    pub path: String,
    pub text: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Converted {
    pub from: String,
    pub to: String,
}

/// One workflow file to convert.
struct Conversion {
    yaml: PathBuf,
    typescript: PathBuf,
    /// The path as written in codemod.yaml, relative to the package.
    manifest_path: Option<String>,
}

/// Plan the upgrade of `input`, relative to `root` (the target, links
/// resolved): a package directory, or one workflow file of a package.
/// An error is a path that is not there or leaves the target; what stops
/// the package itself is in `problems`.
pub fn plan_upgrade(
    reader: Rc<dyn Reader>,
    root: &Path,
    input: &str,
) -> Result<UpgradePlan, String> {
    let path = lexical(&root.join(input.replace('\\', "/")));
    if !path.starts_with(root) {
        return Err(format!(
            "planUpgrade('{input}'): the path leaves the target"
        ));
    }
    let (package_dir, conversions) = locate(reader.as_ref(), root, &path)?;
    let mut plan = UpgradePlan {
        package: relative(root, &package_dir),
        ..UpgradePlan::default()
    };
    let mut translated = Vec::new();
    for conversion in &conversions {
        for path in [&conversion.yaml, &conversion.typescript] {
            if !inside(reader.as_ref(), &package_dir, path) {
                plan.problems
                    .push(format!("{} leaves the package", relative(root, path)));
            }
        }
        match upgrade_file_with(&conversion.yaml, Rc::clone(&reader)) {
            Ok(translation) => {
                for (path, _) in &translation.files {
                    if !inside(reader.as_ref(), &package_dir, path) {
                        plan.problems
                            .push(format!("{} leaves the package", relative(root, path)));
                    }
                }
                translated.push(translation);
            }
            // The translator names the file by its absolute path.
            Err(problem) => plan
                .problems
                .push(problem.replace(&format!("{}/", root.display()), "")),
        }
    }
    if !plan.problems.is_empty() {
        return Ok(plan);
    }
    plan.problems = check_outputs(reader.as_ref(), root, &conversions, &translated);
    if !plan.problems.is_empty() {
        return Ok(plan);
    }

    let manifest_path = package_dir.join("codemod.yaml");
    let manifest = reader.read(&manifest_path);
    let mut updated = manifest.clone();
    for (conversion, translation) in conversions.iter().zip(translated) {
        let added: BTreeSet<PathBuf> = translation.added.iter().map(|p| lexical(p)).collect();
        for (path, text) in translation.files {
            let file = PlannedFile {
                path: relative(root, &path),
                text,
            };
            if !added.contains(&lexical(&path)) {
                plan.rewrite.push(file);
            } else if reader.read(&path).as_deref() != Some(file.text.as_str())
                && !plan.create.contains(&file)
            {
                // A support file already there with this text stays.
                plan.create.push(file);
            }
        }
        plan.create.push(PlannedFile {
            path: relative(root, &conversion.typescript),
            text: translation.source,
        });
        plan.remove.push(relative(root, &conversion.yaml));
        plan.converted.push(Converted {
            from: relative(&package_dir, &conversion.yaml),
            to: relative(&package_dir, &conversion.typescript),
        });
        plan.warnings.extend(translation.warnings);
        plan.notes.extend(translation.notes);
        if let (Some(text), Some(old)) = (updated.as_mut(), &conversion.manifest_path) {
            *text = point_manifest_at(text, old, &file_name(&conversion.typescript));
        }
    }
    if let Some(text) = updated.filter(|text| Some(text) != manifest.as_ref()) {
        plan.rewrite.push(PlannedFile {
            path: relative(root, &manifest_path),
            text,
        });
    }
    Ok(plan)
}

/// The package directory and the workflow files to convert, as
/// `codemod workflow upgrade <path>` finds them.
fn locate(
    reader: &dyn Reader,
    root: &Path,
    path: &Path,
) -> Result<(PathBuf, Vec<Conversion>), String> {
    let refused = |file: &Path| {
        format!(
            "{} is a symbolic link: upgrade the file it points to",
            relative(root, file)
        )
    };
    if reader.refuses(path) {
        return Err(refused(path));
    }
    if reader.is_file(path) {
        // One workflow of a package: its codemod.yaml entry, if it has one,
        // moves with it.
        let parent = path.parent().unwrap_or(root);
        let package = parent
            .ancestors()
            .take_while(|dir| dir.starts_with(root))
            .find(|dir| reader.is_file(&dir.join("codemod.yaml")));
        // A named TypeScript/JavaScript workflow only needs module layout
        // upgrades. Do not select another workflow in its place.
        if crate::engine::is_typescript(path) {
            return Ok((package.unwrap_or(parent).to_path_buf(), Vec::new()));
        }
        if let Some(package_dir) = package {
            let entry = manifest_entries(reader, package_dir)?
                .unwrap_or_default()
                .into_iter()
                .find(|entry| lexical(&package_dir.join(entry)) == path);
            return Ok((package_dir.to_path_buf(), vec![conversion(path, entry)]));
        }
        return Ok((parent.to_path_buf(), vec![conversion(path, None)]));
    }
    if !reader.exists(path) {
        return Err(format!("{} does not exist", relative(root, path)));
    }
    if let Some(entries) = manifest_entries(reader, path)? {
        if let Some(file) = entries
            .iter()
            .map(|entry| path.join(entry))
            .find(|file| is_yaml(file) && reader.refuses(file))
        {
            return Err(refused(&file));
        }
        let conversions = entries
            .into_iter()
            .map(|entry| (path.join(&entry), entry))
            .filter(|(file, _)| is_yaml(file) && reader.is_file(file))
            .map(|(file, entry)| conversion(&file, Some(entry)))
            .collect();
        return Ok((path.to_path_buf(), conversions));
    }
    // No codemod.yaml: the workflow a run would pick, if it is YAML.
    let conversions = butterflow_core::package_workflows::DEFAULT_WORKFLOW_FILES
        .iter()
        .map(|name| path.join(name))
        .find(|file| reader.is_file(file))
        .filter(|file| is_yaml(file))
        .map(|file| conversion(&file, None))
        .into_iter()
        .collect();
    Ok((path.to_path_buf(), conversions))
}

/// The workflow paths a package's codemod.yaml lists, as written there
/// (as `codemod workflow run` resolves them); `None` without a codemod.yaml.
fn manifest_entries(
    reader: &dyn Reader,
    package_dir: &Path,
) -> Result<Option<Vec<String>>, String> {
    let manifest_path = package_dir.join("codemod.yaml");
    let Some(text) = reader.read(&manifest_path) else {
        return Ok(None);
    };
    let manifest: serde_yaml::Value = serde_yaml::from_str(&text)
        .map_err(|e| format!("cannot parse {}: {e}", manifest_path.display()))?;
    let safe = |path: &str| {
        let path = Path::new(path);
        !path.is_absolute()
            && path
                .components()
                .all(|part| !matches!(part, std::path::Component::ParentDir))
    };
    let mut listed = Vec::new();
    let mut seen = (BTreeSet::new(), BTreeSet::new());
    for entry in manifest
        .get("workflows")
        .and_then(|value| value.as_sequence())
        .into_iter()
        .flatten()
    {
        let text = |key: &str| entry.get(key).and_then(|v| v.as_str()).map(str::trim);
        let (Some(name), Some(path)) = (text("name"), text("path")) else {
            continue;
        };
        if name.is_empty() || path.is_empty() || !safe(path) {
            continue;
        }
        if seen.0.insert(name.to_string()) && seen.1.insert(path.to_string()) {
            listed.push(path.to_string());
        }
    }
    if !listed.is_empty() {
        return Ok(Some(listed));
    }
    let path = match manifest
        .get("workflow")
        .and_then(|v| v.as_str())
        .map(str::trim)
    {
        Some(path) if !path.is_empty() && safe(path) => path.to_string(),
        _ => "workflow.yaml".to_string(),
    };
    Ok(Some(vec![path]))
}

/// No two inputs may produce one file (`build.yaml` and `build.yml` both
/// becoming `build.ts`, or two texts for one support file), and no new
/// file may replace one that is already there (a support file with the
/// same text aside).
fn check_outputs(
    reader: &dyn Reader,
    root: &Path,
    conversions: &[Conversion],
    translated: &[Translated],
) -> Vec<String> {
    struct Planned<'a> {
        text: &'a str,
        from: &'a Path,
        new: bool,
        workflow: bool,
    }
    let mut problems = Vec::new();
    let mut outputs: BTreeMap<PathBuf, Planned> = BTreeMap::new();
    for (conversion, translation) in conversions.iter().zip(translated) {
        let added: BTreeSet<PathBuf> = translation.added.iter().map(|p| lexical(p)).collect();
        let files = std::iter::once((&conversion.typescript, &translation.source, true)).chain(
            translation
                .files
                .iter()
                .map(|(path, text)| (path, text, false)),
        );
        for (path, text, workflow) in files {
            let key = lexical(path);
            let new = workflow || added.contains(&key);
            match outputs.get(&key) {
                Some(other) if workflow || other.workflow || other.text != text.as_str() => {
                    problems.push(format!(
                        "{} and {} would both write {}. Rename one of them (or upgrade them one at a time) first",
                        relative(root, other.from),
                        relative(root, &conversion.yaml),
                        relative(root, path)
                    ));
                }
                Some(_) => {}
                None => {
                    outputs.insert(
                        key,
                        Planned {
                            text,
                            from: &conversion.yaml,
                            new,
                            workflow,
                        },
                    );
                }
            }
        }
    }
    for (path, planned) in &outputs {
        if !planned.new || !reader.exists(path) {
            continue;
        }
        let same = !planned.workflow && reader.read(path).as_deref() == Some(planned.text);
        if !same {
            problems.push(format!(
                "{} already exists (upgrading {} would replace it). Remove it or move it before upgrading",
                relative(root, path),
                relative(root, planned.from)
            ));
        }
    }
    problems
}

fn inside(reader: &dyn Reader, package: &Path, path: &Path) -> bool {
    lexical(path).starts_with(package) && reader.contains(package, path).unwrap_or(false)
}

fn conversion(yaml: &Path, manifest_path: Option<String>) -> Conversion {
    Conversion {
        typescript: yaml.with_extension("ts"),
        yaml: yaml.to_path_buf(),
        manifest_path,
    }
}

fn is_yaml(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("yaml" | "yml" | "json")
    )
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `path` relative to `base`, with `/`; `.` for `base` itself.
fn relative(base: &Path, path: &Path) -> String {
    let relative = path
        .strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    if relative.is_empty() {
        ".".to_string()
    } else {
        relative
    }
}

/// Point codemod.yaml at the new file, keeping the rest of the file as is.
/// A manifest without a workflow entry gets `workflow: <new>`.
pub fn point_manifest_at(text: &str, old: &str, new: &str) -> String {
    let plain = |path: &str| path.trim().trim_start_matches("./").to_string();
    let old_name = plain(old);
    let new_path = match Path::new(&old_name).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => format!("{}/{new}", parent.display()),
        _ => new.to_string(),
    };
    let mut replaced = false;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            // `workflow: <path>` or, in a `workflows:` list, `path: <path>`.
            let key = line.trim_start().trim_start_matches("- ");
            let Some(value) = key
                .strip_prefix("workflow:")
                .or_else(|| key.strip_prefix("path:"))
            else {
                return line.to_string();
            };
            // The value up to a comment, without quotes: only this exact
            // path is the entry, not one that merely contains it.
            let written = value.split(" #").next().unwrap_or(value).trim();
            let unquoted = written.trim_matches(|c| c == '"' || c == '\'');
            if written.is_empty() || plain(unquoted) != old_name {
                return line.to_string();
            }
            replaced = true;
            let quote = written
                .chars()
                .next()
                .filter(|c| *c == '"' || *c == '\'')
                .map(String::from)
                .unwrap_or_default();
            let at = line.len() - value.len();
            format!(
                "{}{}",
                &line[..at],
                value.replacen(written, &format!("{quote}{new_path}{quote}"), 1)
            )
        })
        .collect();
    let mut result = lines.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    if !replaced
        && !text
            .lines()
            .any(|l| l.starts_with("workflow:") || l.starts_with("workflows:"))
    {
        if !result.ends_with('\n') {
            result.push('\n');
        }
        result.push_str(&format!("workflow: {new}\n"));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::reader::Target;
    use codemod_sandbox::sandbox::engine::target_files::TargetFiles;
    use codemod_sandbox::sandbox::engine::PendingFiles;

    const MANIFEST: &str = "name: demo\nversion: 0.1.0\nworkflow: workflow.yaml\n";
    const WORKFLOW: &str =
        "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hi\n        run: echo hi\n";

    /// Plan `input` the way a step does: through the run's view of `dir`.
    fn plan(dir: &Path, pending: PendingFiles, input: &str) -> UpgradePlan {
        let root = dir.canonicalize().unwrap();
        let reader = Rc::new(Target(TargetFiles::new(root.clone(), pending)));
        plan_upgrade(reader, &root, input).unwrap()
    }

    #[test]
    fn a_package_plan_creates_workflow_ts_points_the_manifest_at_it_and_removes_the_yaml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("codemod.yaml"), MANIFEST).unwrap();
        std::fs::write(dir.path().join("workflow.yaml"), WORKFLOW).unwrap();
        let plan = plan(dir.path(), PendingFiles::default(), ".");
        assert_eq!(plan.problems, Vec::<String>::new());
        assert_eq!(
            plan.create
                .iter()
                .map(|f| f.path.as_str())
                .collect::<Vec<_>>(),
            ["workflow.ts"]
        );
        assert!(plan.create[0]
            .text
            .contains("await step(\"Hi\", shell(\"echo hi\"));"));
        assert_eq!(plan.rewrite.len(), 1);
        assert!(plan.rewrite[0].text.ends_with("workflow: workflow.ts\n"));
        assert_eq!(plan.remove, ["workflow.yaml"]);
    }

    /// Files an earlier step of the run created, not yet on disk, are part
    /// of the package.
    #[test]
    fn the_plan_sees_what_earlier_steps_of_the_run_wrote() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("codemod.yaml"), MANIFEST).unwrap();
        let pending = PendingFiles::default();
        pending
            .create(
                dir.path().canonicalize().unwrap().join("workflow.yaml"),
                WORKFLOW.into(),
            )
            .unwrap();
        assert_eq!(plan(dir.path(), pending, ".").remove, ["workflow.yaml"]);
    }

    /// The run's view does not follow links, so a linked workflow is a
    /// problem, never a package with nothing to upgrade.
    #[cfg(unix)]
    #[test]
    fn a_linked_workflow_is_refused_rather_than_skipped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("codemod.yaml"), "workflow: alias.yaml\n").unwrap();
        std::fs::write(dir.path().join("main.yaml"), WORKFLOW).unwrap();
        std::os::unix::fs::symlink("main.yaml", dir.path().join("alias.yaml")).unwrap();
        let root = dir.path().canonicalize().unwrap();
        let reader = Rc::new(Target(TargetFiles::new(
            root.clone(),
            PendingFiles::default(),
        )));
        assert_eq!(
            plan_upgrade(reader, &root, ".").unwrap_err(),
            "alias.yaml is a symbolic link: upgrade the file it points to"
        );
    }

    /// A linked transform is named as a link, not as a missing file.
    #[cfg(unix)]
    #[test]
    fn a_linked_transform_is_named_as_a_link() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("codemod.yaml"), MANIFEST).unwrap();
        std::fs::write(
            dir.path().join("workflow.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: T\n        js-ast-grep:\n          js_file: scripts/codemod.ts\n",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("scripts")).unwrap();
        std::fs::write(dir.path().join("real.ts"), "export default () => null;\n").unwrap();
        std::os::unix::fs::symlink("../real.ts", dir.path().join("scripts/codemod.ts")).unwrap();
        let plan = plan(dir.path(), PendingFiles::default(), ".");
        assert_eq!(plan.problems.len(), 1, "{:?}", plan.problems);
        assert!(
            plan.problems[0].contains("scripts/codemod.ts is a symbolic link"),
            "{:?}",
            plan.problems
        );
        assert!(
            !plan.problems[0].contains("not found"),
            "{:?}",
            plan.problems
        );
    }

    #[test]
    fn manifest_paths_are_rewritten_in_place() {
        let text =
            "name: demo\nworkflows:\n  - name: main\n    default: true\n    path: workflow.yaml\n";
        assert_eq!(
            point_manifest_at(text, "workflow.yaml", "workflow.ts"),
            "name: demo\nworkflows:\n  - name: main\n    default: true\n    path: workflow.ts\n"
        );
        assert_eq!(
            point_manifest_at("workflow: \"flows/a.yaml\"\n", "flows/a.yaml", "a.ts"),
            "workflow: \"flows/a.ts\"\n"
        );
    }

    #[test]
    fn a_manifest_without_a_workflow_entry_gains_one() {
        assert_eq!(
            point_manifest_at("name: demo\n", "workflow.yaml", "workflow.ts"),
            "name: demo\nworkflow: workflow.ts\n"
        );
    }

    #[test]
    fn the_manifest_entry_is_matched_exactly() {
        let manifest = "workflows:\n  - name: main\n    path: \"./workflow.yaml\" # the default\n  - name: other\n    path: my-workflow.yaml\n";
        let updated = point_manifest_at(manifest, "./workflow.yaml", "workflow.ts");
        assert_eq!(
            updated,
            "workflows:\n  - name: main\n    path: \"workflow.ts\" # the default\n  - name: other\n    path: my-workflow.yaml\n"
        );
    }
}
