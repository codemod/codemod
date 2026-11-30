//! `codemod workflow upgrade`: convert workflow.yaml files to workflow.ts.
//!
//! PATH may be a package (a directory with codemod.yaml or workflow.yaml), a
//! workflow file, or a directory of packages such as a monorepo: then every
//! package below it is upgraded.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use clap::Args;
use codemod_workflow::compat::{upgrade_file, Translated};
use console::style;

use crate::utils::manifest::CodemodManifest;

#[derive(Args, Debug)]
pub struct Command {
    /// Package directory or workflow file to upgrade (default: current directory)
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,

    /// Keep the YAML files next to the new workflow.ts files
    #[arg(long)]
    keep_yaml: bool,

    /// Print the generated TypeScript instead of writing files
    #[arg(long)]
    dry_run: bool,
}

/// One workflow file to convert.
struct Conversion {
    yaml: PathBuf,
    typescript: PathBuf,
    /// The path as written in codemod.yaml, relative to the package.
    manifest_path: Option<String>,
}

pub fn handler(args: &Command) -> Result<()> {
    let path = match &args.path {
        Some(path) => path.clone(),
        None => std::env::current_dir()?,
    };
    let (package_dir, conversions) = plan(&path)?;
    if !conversions.is_empty() {
        let prepared = vec![prepare(package_dir.clone(), conversions)?];
        finish(&prepared, args, None)?;
        if !args.dry_run {
            println!(
                "\nCheck the result with: codemod workflow validate -w {}",
                package_dir.display()
            );
            types_hint(&package_dir);
        }
        return Ok(());
    }

    // Not a package with YAML to convert: look for packages below it.
    let packages = if path.is_dir() && !is_package(&path) {
        find_packages(&path)?
    } else {
        Vec::new()
    };
    // Translate and check every package before any is written.
    let mut prepared = Vec::new();
    for package in &packages {
        let (package_dir, conversions) = plan(package)?;
        if conversions.is_empty() {
            continue;
        }
        prepared.push(prepare(package_dir, conversions)?);
    }
    let upgraded = prepared.len();
    if upgraded > 0 {
        finish(&prepared, args, Some(&path))?;
    }
    if upgraded == 0 {
        println!(
            "Nothing to upgrade: no workflow.yaml found in {}",
            path.display()
        );
    } else if !args.dry_run {
        println!(
            "\nUpgraded {upgraded} package{}. Check each with: codemod workflow validate -w <package>",
            if upgraded == 1 { "" } else { "s" }
        );
        types_hint(&path);
    }
    Ok(())
}

/// The generated files reference `codemod/workflow`, which ships with the
/// `codemod` package; suggest depending on it when no package.json from
/// `dir` up to its workspace root does. In a workspace, the hint names the
/// root, so a monorepo of recipes gets it once, not once per recipe.
fn types_hint(dir: &Path) {
    if let Some(manifest) = missing_codemod(dir) {
        println!("{} {}", style("i").cyan(), types_hint_text(&manifest));
    }
}

/// Names the running version, not bare `codemod`: npm's `latest` tag can
/// still be an older major, whose CLI can't run the generated workflow.
fn types_hint_text(manifest: &Path) -> String {
    format!(
        "Add codemod to {}, so its scripts run that CLI and editors get the workflow types: npm install --save-dev {}",
        shown(manifest).display(),
        crate::utils::cli_command::codemod_package()
    )
}

/// The package.json to add `codemod` to: the workspace root's, else the
/// nearest one; `None` when one of them has it already, or there is none.
fn missing_codemod(dir: &Path) -> Option<PathBuf> {
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let mut manifests = Vec::new();
    let mut workspace_root = None;
    for ancestor in dir.ancestors() {
        let manifest = ancestor.join("package.json");
        if manifest.is_file() {
            let json = std::fs::read_to_string(&manifest)
                .ok()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                .unwrap_or_default();
            if ["dependencies", "devDependencies"]
                .iter()
                .any(|field| json[field].get("codemod").is_some())
            {
                return None;
            }
            let is_root =
                json.get("workspaces").is_some() || ancestor.join("pnpm-workspace.yaml").is_file();
            manifests.push(manifest.clone());
            if is_root {
                workspace_root = Some(manifest);
                break;
            }
        }
        if ancestor.join(".git").exists() {
            break;
        }
    }
    workspace_root.or_else(|| manifests.into_iter().next())
}

/// `path` relative to the current directory, when that is at most a few
/// levels up (`../../package.json`).
fn shown(path: &Path) -> PathBuf {
    std::env::current_dir()
        .ok()
        .and_then(|cwd| cwd.canonicalize().ok())
        .and_then(|cwd| relative_to(path, &cwd))
        .unwrap_or_else(|| path.to_path_buf())
}

fn relative_to(path: &Path, base: &Path) -> Option<PathBuf> {
    let common = base
        .ancestors()
        .enumerate()
        .find(|(_, ancestor)| path.starts_with(ancestor))?;
    let (up, ancestor) = common;
    if up > 3 || ancestor.parent().is_none() {
        return None;
    }
    let mut relative: PathBuf = (0..up).map(|_| "..").collect();
    relative.push(path.strip_prefix(ancestor).ok()?);
    Some(relative)
}

fn is_package(dir: &Path) -> bool {
    dir.join("codemod.yaml").is_file()
        || butterflow_core::package_workflows::DEFAULT_WORKFLOW_FILES
            .iter()
            .any(|name| dir.join(name).is_file())
}

/// Directories below `root` with a codemod.yaml, skipping dependencies,
/// build output and hidden directories.
fn find_packages(root: &Path) -> Result<Vec<PathBuf>> {
    let mut packages = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .min_depth(1)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            !(entry.file_type().is_dir()
                && (name.starts_with('.')
                    || matches!(name.as_ref(), "node_modules" | "target" | "dist")))
        });
    for entry in walker {
        let entry = entry?;
        if entry.file_type().is_file() && entry.file_name() == "codemod.yaml" {
            if let Some(parent) = entry.path().parent() {
                packages.push(parent.to_path_buf());
            }
        }
    }
    Ok(packages)
}

/// Check the nearest existing ancestor as well as the final component. A
/// dangling link is not an unused filename.
fn require_package_path(root: &Path, path: &Path) -> Result<()> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    if absolute
        .components()
        .any(|c| c == std::path::Component::ParentDir)
    {
        anyhow::bail!("upgrade path must not contain '..': {}", path.display());
    }
    for ancestor in absolute.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(_) if ancestor.canonicalize()?.starts_with(root) => return Ok(()),
            Ok(_) => break,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        }
    }
    anyhow::bail!("upgrade path leaves the package: {}", path.display())
}

/// A package's workflow files, translated but not written yet.
struct Prepared {
    package_dir: PathBuf,
    conversions: Vec<Conversion>,
    translated: Vec<Translated>,
}

/// Translate one package's workflow files: a workflow that cannot be
/// converted must not leave the package half upgraded.
fn prepare(package_dir: PathBuf, conversions: Vec<Conversion>) -> Result<Prepared> {
    let root = package_dir.canonicalize()?;
    require_package_path(&root, &package_dir.join("codemod.yaml"))?;
    for conversion in &conversions {
        require_package_path(&root, &conversion.yaml)?;
        require_package_path(&root, &conversion.typescript)?;
    }
    let mut translated = Vec::new();
    for conversion in &conversions {
        let translation = upgrade_file(&conversion.yaml).map_err(|e| anyhow!(e))?;
        for (path, _) in &translation.files {
            require_package_path(&root, path)?;
        }
        translated.push(translation);
    }
    Ok(Prepared {
        package_dir,
        conversions,
        translated,
    })
}

/// Lexically normalized (no `.` parts), so one file has one key.
fn output_key(path: &Path) -> PathBuf {
    path.components()
        .filter(|part| !matches!(part, std::path::Component::CurDir))
        .collect()
}

/// Everything the upgrade will write, checked before anything is written or
/// removed: no two inputs may produce one file (`build.yaml` and
/// `build.yml` both becoming `build.ts`, or two different texts for one
/// support file), and no new file may replace one that is already there.
/// The only files overwritten are transforms rewritten in place; a support
/// file already there with the same text is left as it is.
fn check_outputs(prepared: &[Prepared]) -> Result<()> {
    /// What a planned file is, for the error.
    struct Planned<'a> {
        text: &'a str,
        from: &'a Path,
        /// Must not exist yet (a new workflow.ts or support file).
        new: bool,
        workflow: bool,
    }
    let mut outputs: std::collections::BTreeMap<PathBuf, Planned> = Default::default();
    for package in prepared {
        for (conversion, translation) in package.conversions.iter().zip(&package.translated) {
            let added: std::collections::BTreeSet<PathBuf> =
                translation.added.iter().map(|p| output_key(p)).collect();
            let files = std::iter::once((&conversion.typescript, &translation.source, true)).chain(
                translation
                    .files
                    .iter()
                    .map(|(path, text)| (path, text, false)),
            );
            for (path, text, workflow) in files {
                let key = output_key(path);
                let new = workflow || added.contains(&key);
                match outputs.get(&key) {
                    Some(other) if workflow || other.workflow || other.text != text.as_str() => {
                        return Err(anyhow!(
                            "{} and {} would both write {}; nothing was changed. Rename one of them (or upgrade them one at a time) first",
                            other.from.display(),
                            conversion.yaml.display(),
                            path.display()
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
    }
    for (path, planned) in &outputs {
        if !planned.new || std::fs::symlink_metadata(path).is_err() {
            continue;
        }
        let same = !planned.workflow
            && std::fs::read(path).is_ok_and(|on_disk| on_disk == planned.text.as_bytes());
        if !same {
            return Err(anyhow!(
                "{} already exists (upgrading {} would replace it); nothing was changed. Remove it or move it before upgrading",
                path.display(),
                planned.from.display()
            ));
        }
    }
    Ok(())
}

/// Print a dry run, or check every package's outputs and then write them.
/// With `base`, each package is headed by its path relative to it.
fn finish(prepared: &[Prepared], args: &Command, base: Option<&Path>) -> Result<()> {
    if !args.dry_run {
        check_outputs(prepared)?;
    }
    for package in prepared {
        if let Some(base) = base {
            println!("{}", style(relative(base, &package.package_dir)).bold());
        }
        upgrade_package(
            &package.package_dir,
            &package.conversions,
            &package.translated,
            args,
        )?;
    }
    Ok(())
}

/// Write one package's translated workflow files and point its codemod.yaml
/// at them (after [`check_outputs`]).
fn upgrade_package(
    package_dir: &Path,
    conversions: &[Conversion],
    translated: &[Translated],
    args: &Command,
) -> Result<()> {
    if args.dry_run {
        for (conversion, translation) in conversions.iter().zip(translated) {
            println!(
                "{}\n{}",
                style(format!("// {}", conversion.typescript.display())).dim(),
                translation.source
            );
            for (path, _) in &translation.files {
                println!(
                    "{}",
                    style(format!("// also writes {}", relative(package_dir, path))).dim()
                );
            }
            for warning in &translation.warnings {
                eprintln!("  {} {warning}", style("!").yellow());
            }
        }
        return Ok(());
    }
    let manifest_path = package_dir.join("codemod.yaml");
    let manifest = read_manifest(package_dir)?;
    let mut updated_manifest = manifest.clone();
    for (conversion, translation) in conversions.iter().zip(translated) {
        // What the transforms used that 2.0 removed, rewritten.
        for (path, text) in &translation.files {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("cannot write {}", parent.display()))?;
            }
            std::fs::write(path, text)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        std::fs::write(&conversion.typescript, &translation.source)
            .with_context(|| format!("cannot write {}", conversion.typescript.display()))?;
        if let (Some(text), Some(old)) = (updated_manifest.as_mut(), &conversion.manifest_path) {
            *text = point_manifest_at(text, old, &file_name(&conversion.typescript));
        }
    }
    // The manifest points at the new files before the old ones go.
    let manifest_changed = updated_manifest != manifest;
    if let Some(text) = updated_manifest.filter(|_| manifest_changed) {
        std::fs::write(&manifest_path, text).context("cannot update codemod.yaml")?;
    }
    for (conversion, translation) in conversions.iter().zip(translated) {
        if !args.keep_yaml {
            std::fs::remove_file(&conversion.yaml)
                .with_context(|| format!("cannot remove {}", conversion.yaml.display()))?;
        }
        println!(
            "{} {} -> {}",
            style("✓").green(),
            relative(package_dir, &conversion.yaml),
            relative(package_dir, &conversion.typescript)
        );
        for note in &translation.notes {
            println!("  {} {note}", style("↻").cyan());
        }
        for warning in &translation.warnings {
            println!("  {} {warning}", style("!").yellow());
        }
    }
    if manifest_changed {
        println!("{} updated codemod.yaml", style("✓").green());
    }
    Ok(())
}

/// The package directory and the workflow files to convert.
fn plan(path: &Path) -> Result<(PathBuf, Vec<Conversion>)> {
    if path.is_file() {
        // One workflow of a package: its codemod.yaml entry, if it has one,
        // moves with it.
        let canonical = path.canonicalize()?;
        let parent = canonical.parent().unwrap_or(Path::new("."));
        if let Some(package_dir) = parent
            .ancestors()
            .find(|dir| dir.join("codemod.yaml").is_file())
        {
            let entry = manifest_entries(package_dir)?
                .unwrap_or_default()
                .into_iter()
                .find(|entry| same_file(&package_dir.join(entry), path));
            // Convert the file as the manifest names it, even through a
            // symlink, so the rewritten entry names the new file.
            let yaml = match &entry {
                Some(entry) => package_dir.join(entry),
                None => path.to_path_buf(),
            };
            return Ok((package_dir.to_path_buf(), vec![conversion(&yaml, entry)]));
        }
        return Ok((parent.to_path_buf(), vec![conversion(path, None)]));
    }
    if !path.is_dir() {
        return Err(anyhow!("{} does not exist", path.display()));
    }
    if let Some(entries) = manifest_entries(path)? {
        let conversions = entries
            .into_iter()
            .map(|entry| (path.join(&entry), entry))
            .filter(|(file, _)| is_yaml(file) && file.is_file())
            .map(|(file, entry)| conversion(&file, Some(entry)))
            .collect();
        return Ok((path.to_path_buf(), conversions));
    }
    // No codemod.yaml: the workflow a run would pick, if it is YAML.
    let conversions = butterflow_core::package_workflows::locate_workflow(path, None)
        .ok()
        .filter(|file| is_yaml(file))
        .map(|file| conversion(&file, None))
        .into_iter()
        .collect();
    Ok((path.to_path_buf(), conversions))
}

/// The workflow paths a package's codemod.yaml lists, as written there;
/// `None` without a codemod.yaml.
fn manifest_entries(package_dir: &Path) -> Result<Option<Vec<String>>> {
    let manifest_path = package_dir.join("codemod.yaml");
    if !manifest_path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&manifest_path)?;
    let manifest: CodemodManifest = serde_yaml::from_str(&text)
        .with_context(|| format!("cannot parse {}", manifest_path.display()))?;
    Ok(Some(
        manifest
            .resolved_workflows()?
            .into_iter()
            .map(|entry| entry.path)
            .collect(),
    ))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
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

fn read_manifest(package_dir: &Path) -> Result<Option<String>> {
    let path = package_dir.join("codemod.yaml");
    if !path.is_file() {
        return Ok(None);
    }
    Ok(Some(std::fs::read_to_string(path)?))
}

/// Point codemod.yaml at the new file, keeping the rest of the file as is.
/// A manifest without a workflow entry gets `workflow: <new>`.
fn point_manifest_at(text: &str, old: &str, new: &str) -> String {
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

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn relative(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn upgrading_a_package_writes_workflow_ts_and_updates_the_manifest() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.yaml\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("workflow.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hello\n        run: echo hi\n",
        )
        .unwrap();
        handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        let source = std::fs::read_to_string(dir.path().join("workflow.ts")).unwrap();
        assert!(
            source.contains("await step(\"Hello\", shell(\"echo hi\"));"),
            "{source}"
        );
        assert!(!dir.path().join("workflow.yaml").exists());
        let manifest = std::fs::read_to_string(dir.path().join("codemod.yaml")).unwrap();
        assert!(manifest.contains("workflow: workflow.ts"), "{manifest}");
        assert!(codemod_workflow::load_workflow(&dir.path().join("workflow.ts")).is_ok());
    }

    #[test]
    fn upgrading_an_explicit_nested_workflow_updates_its_package_manifest() {
        let dir = tempfile::TempDir::new().unwrap();
        let manifest = dir.path().join("codemod.yaml");
        std::fs::write(
            &manifest,
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: flows/main.yaml\n",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("flows")).unwrap();
        let yaml = dir.path().join("flows/main.yaml");
        std::fs::write(
            &yaml,
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hello\n        run: echo hi\n",
        )
        .unwrap();
        handler(&Command {
            path: Some(yaml.clone()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        assert!(!yaml.exists());
        assert_eq!(
            butterflow_core::package_workflows::locate_workflow(dir.path(), None).unwrap(),
            yaml.with_extension("ts").canonicalize().unwrap()
        );
    }

    #[cfg(unix)]
    #[test]
    fn upgrading_a_symlinked_workflow_keeps_the_manifest_pointing_at_a_real_file() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: alias.yaml\n",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("flows")).unwrap();
        std::fs::write(
            dir.path().join("flows/main.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hello\n        run: echo hi\n",
        )
        .unwrap();
        std::os::unix::fs::symlink("flows/main.yaml", dir.path().join("alias.yaml")).unwrap();
        handler(&Command {
            path: Some(dir.path().join("alias.yaml")),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        assert!(dir.path().join("flows/main.yaml").is_file());
        assert!(dir.path().join("alias.ts").is_file());
        assert_eq!(
            butterflow_core::package_workflows::locate_workflow(dir.path(), None).unwrap(),
            dir.path().join("alias.ts").canonicalize().unwrap()
        );
    }

    #[test]
    fn upgrading_a_directory_of_packages_upgrades_each_one() {
        let dir = tempfile::TempDir::new().unwrap();
        for name in ["recipes/a", "recipes/b", "node_modules/dep"] {
            let package = dir.path().join(name);
            std::fs::create_dir_all(&package).unwrap();
            std::fs::write(
                package.join("codemod.yaml"),
                "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.yaml\n",
            )
            .unwrap();
            std::fs::write(
                package.join("workflow.yaml"),
                "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hello\n        run: echo hi\n",
            )
            .unwrap();
        }
        handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        for name in ["recipes/a", "recipes/b"] {
            assert!(
                dir.path().join(name).join("workflow.ts").is_file(),
                "{name}"
            );
            assert!(
                !dir.path().join(name).join("workflow.yaml").exists(),
                "{name}"
            );
        }
        assert!(dir.path().join("node_modules/dep/workflow.yaml").exists());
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

    #[test]
    fn upgrading_one_file_moves_its_manifest_entry() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nlicense: MIT\nworkflow: workflow.yaml\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("workflow.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hi\n        run: echo hi\n",
        )
        .unwrap();
        let args = Command {
            path: Some(dir.path().join("workflow.yaml")),
            keep_yaml: false,
            dry_run: false,
        };
        handler(&args).unwrap();
        assert!(dir.path().join("workflow.ts").is_file());
        assert!(!dir.path().join("workflow.yaml").exists());
        let manifest = std::fs::read_to_string(dir.path().join("codemod.yaml")).unwrap();
        assert!(manifest.contains("workflow: workflow.ts"), "{manifest}");
    }

    #[test]
    fn the_install_hint_names_the_workspace_root_once_and_only_when_needed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir(root.join(".git")).unwrap();
        std::fs::create_dir_all(root.join("recipes/a")).unwrap();
        std::fs::write(
            root.join("package.json"),
            r#"{ "workspaces": ["recipes/*"] }"#,
        )
        .unwrap();
        std::fs::write(root.join("recipes/a/package.json"), r#"{ "name": "a" }"#).unwrap();
        assert_eq!(
            missing_codemod(&root.join("recipes/a")),
            Some(root.join("package.json"))
        );
        std::fs::write(
            root.join("package.json"),
            r#"{ "workspaces": ["recipes/*"], "devDependencies": { "codemod": "2.0.0" } }"#,
        )
        .unwrap();
        assert_eq!(missing_codemod(&root.join("recipes/a")), None);
        assert_eq!(
            relative_to(&root.join("package.json"), &root.join("recipes/a")),
            Some(PathBuf::from("../../package.json"))
        );
        assert_eq!(
            relative_to(&root.join("recipes/a/package.json"), &root),
            Some(PathBuf::from("recipes/a/package.json"))
        );
        // Outside a workspace: the nearest package.json.
        std::fs::write(root.join("package.json"), r#"{ "name": "solo" }"#).unwrap();
        assert_eq!(
            missing_codemod(&root.join("recipes/a")),
            Some(root.join("recipes/a/package.json"))
        );
    }

    #[test]
    fn the_install_hint_installs_the_running_version() {
        let hint = types_hint_text(Path::new("package.json"));
        assert!(hint.ends_with(&format!(
            "npm install --save-dev {}",
            crate::utils::cli_command::codemod_package()
        )));
    }

    #[test]
    fn upgrading_calls_a_jssg_transform_from_a_plain_callback() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.yaml\n",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(
            dir.path().join("src/workflow.ts"),
            "export default function transform(root: unknown): string | null {\n  return null;\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("workflow.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Rewrite\n        js-ast-grep:\n          js_file: src/workflow.ts\n          language: typescript\n",
        )
        .unwrap();
        handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        let source = std::fs::read_to_string(dir.path().join("workflow.ts")).unwrap();
        assert!(
            source.contains("import transform from \"./src/workflow.ts\";"),
            "{source}"
        );
        assert!(!source.contains("codemod/compat"), "{source}");
        assert!(codemod_workflow::load_workflow(&dir.path().join("workflow.ts")).is_ok());
    }

    /// A transform that calls `jssgTransform` runs through `jssgFile`, which
    /// the upgraded workflow imports from `codemod/compat`.
    #[test]
    fn upgrading_a_cross_file_transform_imports_the_adapter_from_codemod_compat() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.yaml\n",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(
            dir.path().join("src/codemod.ts"),
            "import { jssgTransform } from \"codemod:ast-grep\";\nexport default async function transform(root) {\n  await jssgTransform((other) => other.root().text(), \"b.ts\", \"typescript\");\n  return null;\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("workflow.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Rewrite\n        js-ast-grep:\n          js_file: src/codemod.ts\n          language: typescript\n",
        )
        .unwrap();
        handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        let source = std::fs::read_to_string(dir.path().join("workflow.ts")).unwrap();
        assert!(
            source.contains("import * as codemodTransform from \"./src/codemod.ts\";")
                && source.contains("import { jssgFile } from \"codemod/compat\";")
                && source.contains("jssgFile(codemodTransform, file"),
            "{source}"
        );
        assert!(!source.contains("codemod-internal"), "{source}");
        // The transform is the package's own file, unchanged.
        assert!(std::fs::read_to_string(dir.path().join("src/codemod.ts"))
            .unwrap()
            .contains("import { jssgTransform } from \"codemod:ast-grep\";"));
        assert!(codemod_workflow::load_workflow(&dir.path().join("workflow.ts")).is_ok());
    }

    #[test]
    fn upgrading_a_transform_that_used_metrics_adds_the_module_and_a_wrapper() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.yaml\n",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("scripts")).unwrap();
        std::fs::write(
            dir.path().join("scripts/codemod.ts"),
            "import { useMetricAtom } from 'codemod:metrics';\nconst hits = useMetricAtom('hits');\nexport default function transform(root) {\n  hits.increment();\n  return null;\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("workflow.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Rewrite\n        js-ast-grep:\n          js_file: scripts/codemod.ts\n          language: typescript\n",
        )
        .unwrap();
        handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap();
        let transform = std::fs::read_to_string(dir.path().join("scripts/codemod.ts")).unwrap();
        assert!(
            transform.contains("from '../__codemod_v1/metrics.ts'"),
            "{transform}"
        );
        assert!(dir.path().join("__codemod_v1/metrics.ts").is_file());
        assert!(dir
            .path()
            .join("__codemod_v1/scripts__codemod.ts")
            .is_file());
        let source = std::fs::read_to_string(dir.path().join("workflow.ts")).unwrap();
        assert!(
            source.contains("./__codemod_v1/scripts__codemod.ts"),
            "{source}"
        );
        assert!(codemod_workflow::load_workflow(&dir.path().join("workflow.ts")).is_ok());
    }

    #[test]
    fn a_transform_that_uses_workflow_state_is_an_upgrade_error() {
        let dir = tempfile::tempdir().unwrap();
        let yaml = "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Rewrite\n        js-ast-grep:\n          js_file: codemod.ts\n";
        std::fs::write(dir.path().join("workflow.yaml"), yaml).unwrap();
        std::fs::write(
            dir.path().join("codemod.ts"),
            "import { setState } from \"codemod:workflow\";\nexport default function t(root) { setState('a', 1); return null; }\n",
        )
        .unwrap();
        let error = handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("codemod.ts calls setState"), "{error}");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("workflow.yaml")).unwrap(),
            yaml
        );
        assert!(!dir.path().join("workflow.ts").exists());
    }

    /// `build.yaml` and `build.yml` would both become `build.ts`: refused,
    /// with nothing written or removed.
    #[test]
    fn two_workflows_upgraded_to_one_file_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflows:\n  - name: a\n    default: true\n    path: flows/build.yaml\n  - name: b\n    path: flows/build.yml\n";
        std::fs::write(dir.path().join("codemod.yaml"), manifest).unwrap();
        std::fs::create_dir(dir.path().join("flows")).unwrap();
        let yaml = |name: &str| {
            format!("version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: {name}\n        run: echo {name}\n")
        };
        std::fs::write(dir.path().join("flows/build.yaml"), yaml("One")).unwrap();
        std::fs::write(dir.path().join("flows/build.yml"), yaml("Two")).unwrap();
        let error = handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("build.yaml")
                && error.contains("build.yml")
                && error.contains("would both write")
                && error.contains("build.ts"),
            "{error}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("flows/build.yaml")).unwrap(),
            yaml("One")
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("flows/build.yml")).unwrap(),
            yaml("Two")
        );
        assert!(!dir.path().join("flows/build.ts").exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("codemod.yaml")).unwrap(),
            manifest
        );
    }

    /// A support file the upgrade adds must not replace one already there.
    #[test]
    fn an_existing_support_file_is_not_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.yaml\n";
        std::fs::write(dir.path().join("codemod.yaml"), manifest).unwrap();
        std::fs::create_dir(dir.path().join("scripts")).unwrap();
        let transform = "import { useMetricAtom } from 'codemod:metrics';\nconst hits = useMetricAtom('hits');\nexport default function transform(root) {\n  hits.increment();\n  return null;\n}\n";
        std::fs::write(dir.path().join("scripts/codemod.ts"), transform).unwrap();
        let yaml = "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Rewrite\n        js-ast-grep:\n          js_file: scripts/codemod.ts\n          language: typescript\n";
        std::fs::write(dir.path().join("workflow.yaml"), yaml).unwrap();
        std::fs::create_dir(dir.path().join("__codemod_v1")).unwrap();
        std::fs::write(dir.path().join("__codemod_v1/metrics.ts"), "// mine\n").unwrap();
        let error = handler(&Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        })
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("metrics.ts already exists") && error.contains("workflow.yaml"),
            "{error}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("__codemod_v1/metrics.ts")).unwrap(),
            "// mine\n"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("scripts/codemod.ts")).unwrap(),
            transform
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("workflow.yaml")).unwrap(),
            yaml
        );
        assert!(!dir.path().join("workflow.ts").exists());
        assert!(!dir.path().join("__codemod_v1/scripts__codemod.ts").exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("codemod.yaml")).unwrap(),
            manifest
        );
    }

    #[test]
    fn a_workflow_that_cannot_be_converted_leaves_the_package_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = "schema_version: \"1.0\"\nname: demo\nversion: 0.1.0\ndescription: d\nauthor: a\nlicense: MIT\nworkflows:\n  - name: good\n    default: true\n    path: good.yaml\n  - name: bad\n    path: bad.yaml\n";
        std::fs::write(dir.path().join("codemod.yaml"), manifest).unwrap();
        std::fs::write(
            dir.path().join("good.yaml"),
            "version: \"1\"\nnodes:\n  - id: a\n    name: A\n    steps:\n      - name: Hi\n        run: echo hi\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("bad.yaml"), "version: \"1\"\nnodes: [").unwrap();
        let args = Command {
            path: Some(dir.path().to_path_buf()),
            keep_yaml: false,
            dry_run: false,
        };
        assert!(handler(&args).is_err());
        assert!(dir.path().join("good.yaml").is_file());
        assert!(!dir.path().join("good.ts").exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("codemod.yaml")).unwrap(),
            manifest
        );
    }
}
