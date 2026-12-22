use anyhow::{anyhow, Result};
use butterflow_core::registry::{is_public_registry, package_selector, RegistryConfig};
use butterflow_core::utils::get_cache_dir;
use clap::{Args, Subcommand};
use log::info;
use std::fs;
use std::path::{Path, PathBuf};
use tabled::settings::{object::Columns, Alignment, Modify, Style};
use tabled::{Table, Tabled};
use walkdir::WalkDir;
#[derive(Args, Debug)]
pub struct Command {
    #[command(subcommand)]
    action: CacheAction,
}

#[derive(Subcommand, Debug)]
enum CacheAction {
    /// Show cache information and statistics
    Info,
    /// List cached packages
    List {
        /// Show package details
        #[arg(long)]
        detailed: bool,
    },
    /// Clear cache for specific package
    Clear {
        /// Package name (e.g., @org/package or package)
        #[arg(value_name = "PACKAGE")]
        package: Option<String>,
        /// Clear all cached packages
        #[arg(long)]
        all: bool,
    },
    /// Prune old or unused cache entries
    Prune {
        /// Maximum age in days to keep
        #[arg(long, default_value = "30")]
        max_age: u32,
        /// Dry run - show what would be removed
        #[arg(long)]
        dry_run: bool,
    },
}

pub async fn handler(args: &Command) -> Result<()> {
    match &args.action {
        CacheAction::Info => show_cache_info().await,
        CacheAction::List { detailed } => list_cached_packages(*detailed).await,
        CacheAction::Clear { package, all } => clear_cache(package.as_deref(), *all).await,
        CacheAction::Prune { max_age, dry_run } => prune_cache(*max_age, *dry_run).await,
    }
}

async fn show_cache_info() -> Result<()> {
    let cache_dir = get_cache_dir()?;

    if !cache_dir.exists() {
        println!("No cache directory found. Cache is empty.");
        return Ok(());
    }

    let cache_stats = calculate_cache_stats(&cache_dir)?;

    println!("📦 Package Cache Information");
    println!("   📁 Location: {}", cache_dir.display());
    println!("   📊 Total packages: {}", cache_stats.package_count);
    println!("   📊 Total versions: {}", cache_stats.version_count);
    println!("   💾 Total size: {}", format_size(cache_stats.total_size));

    if cache_stats.package_count > 0 {
        println!(
            "   📊 Average size per package: {}",
            format_size(cache_stats.total_size / cache_stats.package_count as u64)
        );
    }

    Ok(())
}

#[derive(Tabled)]
struct CachedPackageRow {
    #[tabled(rename = "📦 Name")]
    name: String,
    #[tabled(rename = "🔑 Versions")]
    versions: String,
    #[tabled(rename = "💾 Total Size")]
    total_size: String,
}

async fn list_cached_packages(detailed: bool) -> Result<()> {
    let cache_dir = get_cache_dir()?;

    if !cache_dir.exists() {
        println!("No cached packages found.");
        return Ok(());
    }

    let packages = discover_cached_packages(&cache_dir)?;

    if packages.is_empty() {
        println!("No cached packages found.");
        return Ok(());
    }

    println!("📦 Cached Packages ({}):", packages.len());

    let rows = if detailed {
        packages
            .iter()
            .map(|p| CachedPackageRow {
                name: cached_package_selector(p.scope.as_deref(), &p.name),
                versions: p
                    .versions
                    .iter()
                    .map(|v| {
                        let modified_str = humantime::format_duration(
                            std::time::SystemTime::now()
                                .duration_since(v.modified)
                                .unwrap_or_default(),
                        );

                        format!(
                            "{} ({}, {} ago)",
                            v.version,
                            format_size(v.size),
                            modified_str
                        )
                    })
                    .collect::<Vec<String>>()
                    .join("\n "),
                total_size: format_size(p.total_size),
            })
            .collect::<Vec<CachedPackageRow>>()
    } else {
        packages
            .iter()
            .map(|p| CachedPackageRow {
                name: cached_package_selector(p.scope.as_deref(), &p.name),
                versions: format!("{} versions", p.versions.len()),
                total_size: format_size(p.total_size),
            })
            .collect::<Vec<CachedPackageRow>>()
    };

    let mut table = Table::new(rows);
    table
        .with(Style::rounded())
        .with(Modify::new(Columns::new(..)).with(Alignment::left())); // align all columns left
    println!("{table}");

    Ok(())
}

async fn clear_cache(package: Option<&str>, all: bool) -> Result<()> {
    let cache_dir = get_cache_dir()?;

    if !cache_dir.exists() {
        println!("No cache directory found.");
        return Ok(());
    }

    if all {
        info!("Clearing all cached packages...");
        fs::remove_dir_all(&cache_dir)?;
        fs::create_dir_all(&cache_dir)?;
        println!("✓ All cached packages cleared");
    } else if let Some(package_name) = package {
        let package_spec = parse_package_name(package_name)?;
        let registry = match crate::auth::TokenStorage::new() {
            Ok(storage) => storage.load_config()?.default_registry,
            Err(_) => RegistryConfig::default().default_registry,
        };
        let (package_dir, selector) = resolve_cached_package(&cache_dir, &package_spec, &registry);

        if package_dir.parent().is_some_and(Path::is_symlink) {
            return Err(anyhow!("Refusing to clear a linked cache scope"));
        }

        if package_dir.exists() {
            info!("Clearing cache for package: {selector}");
            fs::remove_dir_all(&package_dir)?;
            println!("✓ Cache cleared for package: {selector}");
        } else {
            println!("Package not found in cache: {selector}");
        }
    } else {
        return Err(anyhow!("Either specify a package name or use --all"));
    }

    Ok(())
}

async fn prune_cache(max_age_days: u32, dry_run: bool) -> Result<()> {
    let cache_dir = get_cache_dir()?;

    if !cache_dir.exists() {
        println!("No cache directory found.");
        return Ok(());
    }

    let cutoff_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs()
        - (max_age_days as u64 * 24 * 60 * 60);

    let mut pruned_count = 0;
    let mut pruned_size = 0u64;

    for entry in WalkDir::new(&cache_dir)
        .min_depth(3)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_dir())
    {
        if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                if let Ok(modified_time) = modified.duration_since(std::time::UNIX_EPOCH) {
                    if modified_time.as_secs() < cutoff_time {
                        let size = calculate_dir_size(entry.path())?;

                        if dry_run {
                            println!(
                                "Would remove: {} ({})",
                                entry.path().display(),
                                format_size(size)
                            );
                        } else {
                            info!("Removing old cache entry: {}", entry.path().display());
                            fs::remove_dir_all(entry.path())?;
                        }

                        pruned_count += 1;
                        pruned_size += size;
                    }
                }
            }
        }
    }

    if dry_run {
        println!(
            "Would prune {} packages ({}) older than {} days",
            pruned_count,
            format_size(pruned_size),
            max_age_days
        );
    } else {
        println!(
            "✓ Pruned {} packages ({}) older than {} days",
            pruned_count,
            format_size(pruned_size),
            max_age_days
        );
    }

    Ok(())
}

struct CacheStats {
    package_count: usize,
    version_count: usize,
    total_size: u64,
}

struct CachedPackage {
    scope: Option<String>,
    name: String,
    versions: Vec<CachedVersion>,
    total_size: u64,
}

struct CachedVersion {
    version: String,
    #[allow(dead_code)]
    path: PathBuf,
    size: u64,
    modified: std::time::SystemTime,
}

struct PackageSpec {
    scope: Option<String>,
    name: String,
    /// Written `@/name`: the unscoped package, never the official one.
    explicit_unscoped: bool,
}

fn calculate_cache_stats(cache_dir: &Path) -> Result<CacheStats> {
    let packages = discover_cached_packages(cache_dir)?;

    let package_count = packages.len();
    let version_count = packages.iter().map(|p| p.versions.len()).sum();
    let total_size = packages.iter().map(|p| p.total_size).sum();

    Ok(CacheStats {
        package_count,
        version_count,
        total_size,
    })
}

fn discover_cached_packages(cache_dir: &Path) -> Result<Vec<CachedPackage>> {
    let mut packages = Vec::new();

    // Handle scoped packages (@scope/name)
    for scope_entry in fs::read_dir(cache_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
    {
        let scope_name = scope_entry.file_name().to_string_lossy().to_string();

        if scope_name.starts_with('@') {
            // Scoped packages
            for package_entry in fs::read_dir(scope_entry.path())?
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            {
                let package_name = package_entry.file_name().to_string_lossy().to_string();
                let versions = discover_package_versions(&package_entry.path())?;
                let total_size = versions.iter().map(|v| v.size).sum();

                packages.push(CachedPackage {
                    scope: Some(scope_name.clone()),
                    name: package_name,
                    versions,
                    total_size,
                });
            }
        } else if scope_name == "global" {
            // Global packages
            for package_entry in fs::read_dir(scope_entry.path())?
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            {
                let package_name = package_entry.file_name().to_string_lossy().to_string();
                let versions = discover_package_versions(&package_entry.path())?;
                let total_size = versions.iter().map(|v| v.size).sum();

                packages.push(CachedPackage {
                    scope: None,
                    name: package_name,
                    versions,
                    total_size,
                });
            }
        }
    }

    packages.sort_by(|a, b| match (&a.scope, &b.scope) {
        (Some(scope_a), Some(scope_b)) => scope_a.cmp(scope_b).then(a.name.cmp(&b.name)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.name.cmp(&b.name),
    });

    Ok(packages)
}

fn discover_package_versions(package_dir: &Path) -> Result<Vec<CachedVersion>> {
    let mut versions = Vec::new();

    for version_entry in fs::read_dir(package_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
    {
        let version_name = version_entry.file_name().to_string_lossy().to_string();
        let metadata = version_entry.metadata()?;
        let size = calculate_dir_size(&version_entry.path())?;

        versions.push(CachedVersion {
            version: version_name,
            path: version_entry.path().to_path_buf(),
            size,
            modified: metadata.modified().unwrap_or(std::time::UNIX_EPOCH),
        });
    }

    versions.sort_by(|a, b| a.version.cmp(&b.version));
    Ok(versions)
}

fn calculate_dir_size(dir: &Path) -> Result<u64> {
    let mut total_size = 0;

    for entry in WalkDir::new(dir) {
        let entry = entry?;
        if entry.file_type().is_file() {
            total_size += entry.metadata()?.len();
        }
    }

    Ok(total_size)
}

fn parse_package_name(package: &str) -> Result<PackageSpec> {
    let (spec, explicit_unscoped) = butterflow_core::registry::parse_requested_package(package)?;
    if spec.version.is_some() {
        return Err(anyhow!("Specify a package name without a version"));
    }
    Ok(PackageSpec {
        scope: spec.scope,
        name: spec.name.replace('/', "%2F"),
        explicit_unscoped,
    })
}

/// Prefer the cached official package for a bare name only when using the
/// public registry. Custom registries, scopes and `@/name` resolve as written.
fn resolve_cached_package(
    cache_dir: &Path,
    spec: &PackageSpec,
    registry: &str,
) -> (PathBuf, String) {
    if spec.scope.is_none() && !spec.explicit_unscoped && is_public_registry(registry) {
        let official = PackageSpec {
            scope: Some(butterflow_core::registry::OFFICIAL_SCOPE.to_string()),
            name: spec.name.clone(),
            explicit_unscoped: false,
        };
        let official_dir = get_package_dir(cache_dir, &official);
        if official_dir.exists() {
            return (
                official_dir,
                cached_package_selector(official.scope.as_deref(), &official.name),
            );
        }
    }
    (
        get_package_dir(cache_dir, spec),
        cached_package_selector(spec.scope.as_deref(), &spec.name),
    )
}

fn cached_package_selector(scope: Option<&str>, name: &str) -> String {
    // The cache encodes separators in directory names, not in selectors.
    package_selector(None, scope, &name.replace("%2F", "/"), None)
}

fn get_package_dir(cache_dir: &Path, spec: &PackageSpec) -> PathBuf {
    if let Some(scope) = &spec.scope {
        cache_dir.join(scope).join(&spec.name)
    } else {
        cache_dir.join("global").join(&spec.name)
    }
}

pub(crate) fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", bytes, UNITS[unit_index])
    } else {
        format!("{:.1} {}", size, UNITS[unit_index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cached(cache_dir: &Path, parts: &[&str]) -> PathBuf {
        let dir = parts
            .iter()
            .fold(cache_dir.to_path_buf(), |dir, part| dir.join(part))
            .join("1.0.0--abc");
        fs::create_dir_all(&dir).unwrap();
        dir.parent().unwrap().to_path_buf()
    }

    fn resolve(cache_dir: &Path, name: &str) -> PathBuf {
        resolve_cached_package(
            cache_dir,
            &parse_package_name(name).unwrap(),
            butterflow_core::registry::PUBLIC_REGISTRY_URL,
        )
        .0
    }

    #[test]
    fn bare_name_clears_the_official_package_first() {
        let cache = tempfile::tempdir().unwrap();
        let official = cached(cache.path(), &["@codemod", "pqc-audit"]);
        let unscoped = cached(cache.path(), &["global", "pqc-audit"]);

        assert_eq!(resolve(cache.path(), "pqc-audit"), official);
        assert_eq!(resolve(cache.path(), "@codemod/pqc-audit"), official);
        assert_eq!(resolve(cache.path(), "@/pqc-audit"), unscoped);

        fs::remove_dir_all(&official).unwrap();
        assert_eq!(resolve(cache.path(), "pqc-audit"), unscoped);
    }

    #[test]
    fn scoped_name_is_used_as_written() {
        let cache = tempfile::tempdir().unwrap();
        cached(cache.path(), &["@codemod", "example"]);
        let other = cached(cache.path(), &["@other", "example"]);

        assert_eq!(resolve(cache.path(), "@other/example"), other);
    }

    #[test]
    fn a_custom_registry_clears_bare_names_as_unscoped() {
        let cache = tempfile::tempdir().unwrap();
        let official = cached(cache.path(), &["@codemod", "example"]);
        let unscoped = cached(cache.path(), &["global", "example"]);
        let lookup = |name| {
            resolve_cached_package(
                cache.path(),
                &parse_package_name(name).unwrap(),
                "http://127.0.0.1:9",
            )
            .0
        };
        assert_eq!(lookup("example"), unscoped);
        assert_eq!(lookup("@/example"), unscoped);
        assert_eq!(lookup("@codemod/example"), official);
    }

    #[test]
    fn names_printed_by_cache_commands_target_the_same_cache_entry() {
        let cache = tempfile::tempdir().unwrap();
        for (scope, name) in [
            (Some("@codemod"), "example"),
            (Some("@other"), "example"),
            (None, "example"),
            (None, "foo%2Fbar"),
        ] {
            let dir = cached(cache.path(), &[scope.unwrap_or("global"), name]);
            let selector = cached_package_selector(scope, name);
            let (resolved, shown) = resolve_cached_package(
                cache.path(),
                &parse_package_name(&selector).unwrap(),
                butterflow_core::registry::PUBLIC_REGISTRY_URL,
            );
            assert_eq!(shown, selector);
            assert_eq!(resolved, dir);
        }
    }
}
