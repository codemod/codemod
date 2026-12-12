use anyhow::Result;
use clap::Args;
use serde::Serialize;
use tabled::{Table, Tabled};

use crate::suitability::{
    evaluate_threshold_route, search_registry, summarize_search_coverage, MetadataCoverage,
    RegistrySearchPackage, RegistrySearchRequest, RegistrySearchResponse, SearchCoverageSummary,
    SuitabilityRouteDecision,
};

#[derive(Args, Debug)]
pub struct Command {
    /// Search query. Several words are joined into one query:
    /// `codemod search legacy logger` searches for "legacy logger".
    #[arg(value_name = "QUERY", num_args = 0..)]
    query: Vec<String>,

    /// Filter by programming language
    #[arg(long)]
    language: Option<String>,

    /// Filter by framework
    #[arg(long)]
    framework: Option<String>,

    /// Filter by category
    #[arg(long)]
    category: Option<String>,

    /// Number of results to return
    #[arg(long, default_value = "20")]
    size: u32,

    /// Pagination offset
    #[arg(long, default_value = "0")]
    from: u32,

    /// Filter by organization scope
    #[arg(long)]
    scope: Option<String>,

    /// Registry URL
    #[arg(long)]
    registry: Option<String>,

    /// Output format
    #[arg(long, default_value = "table")]
    format: OutputFormat,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum OutputFormat {
    Table,
    Json,
    Yaml,
}

#[derive(Serialize)]
struct SearchResponseOutput<'a> {
    total: u32,
    packages: Vec<PackageOutput<'a>>,
    metadata_coverage: SearchCoverageSummary,
    threshold_route_preview: SuitabilityRouteDecision,
}

#[derive(Serialize)]
struct PackageOutput<'a> {
    #[serde(flatten)]
    package: &'a RegistrySearchPackage,
    metadata_coverage: MetadataCoverage,
}

pub async fn handler(args: &Command) -> Result<()> {
    let request = RegistrySearchRequest {
        query: joined_query(&args.query),
        language: args.language.clone(),
        framework: args.framework.clone(),
        category: args.category.clone(),
        size: args.size,
        from: args.from,
        scope: args.scope.clone(),
        registry: args.registry.clone(),
    };

    let search_result = search_registry(request).await?;

    match args.format {
        OutputFormat::Json => {
            let output = build_search_output(&search_result.response);
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        OutputFormat::Yaml => {
            let output = build_search_output(&search_result.response);
            println!("{}", serde_yaml::to_string(&output)?);
        }
        OutputFormat::Table => {
            print_table(&search_result.response, args)?;
        }
    }

    Ok(())
}

/// The words of the query as one string, or none when no words were given.
/// One argument (a quoted query) is sent exactly as given; several are
/// joined with single spaces.
fn joined_query(words: &[String]) -> Option<String> {
    match words {
        [] => None,
        [query] => (!query.is_empty()).then(|| query.clone()),
        words => {
            let query = words
                .iter()
                .filter(|word| !word.is_empty())
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" ");
            (!query.is_empty()).then_some(query)
        }
    }
}

#[derive(Tabled)]
struct PackageRow {
    #[tabled(rename = "📦 Name")]
    name: String,

    #[tabled(rename = "📊 Downloads")]
    downloads: String,

    #[tabled(rename = "⭐ Stars")]
    stars: String,

    #[tabled(rename = "👤 Author")]
    author: String,
}

fn print_table(result: &RegistrySearchResponse, args: &Command) -> Result<()> {
    use tabled::settings::{object::Columns, Alignment, Modify, Style};

    if result.packages.is_empty() {
        println!("No packages found.");
        return Ok(());
    }

    println!("Found {} packages:\n", result.total);

    let rows: Vec<PackageRow> = result
        .packages
        .iter()
        .map(|package| {
            let name =
                table_package_name(package.scope.as_deref(), &package.name, |scope, name| {
                    result.packages.iter().any(|other| {
                        other.name == name
                            && other.scope.as_deref().map(|s| s.trim_start_matches('@')) == scope
                    })
                });

            let downloads = format_number(package.download_count);
            let stars = format_number(package.star_count);
            let author = package.author.clone();

            PackageRow {
                name,
                downloads,
                stars,
                author,
            }
        })
        .collect();

    let mut table = Table::new(rows);
    table
        .with(Style::rounded())
        .with(Modify::new(Columns::new(..)).with(Alignment::left()));

    println!("{table}");

    if result.total as usize > result.packages.len() {
        let shown = args.from + result.packages.len() as u32;
        println!("\nShowing {} of {} packages", shown, result.total);

        if shown < result.total {
            println!("Use --from {shown} to see more results");
        }
    }

    Ok(())
}

/// The table's name for a package, as you would type it to run that
/// package: `pqc-audit` for `@codemod/pqc-audit` (what `codemod pqc-audit`
/// runs). When the official and the unscoped package are both listed, the
/// official one keeps its scope and the unscoped one is `@/pqc-audit`, since a
/// bare `pqc-audit` runs the official one. `listed(scope, name)` says whether
/// a package is in the results (scope without `@`). JSON and YAML output keep
/// the registry's name.
fn table_package_name(
    scope: Option<&str>,
    name: &str,
    listed: impl Fn(Option<&str>, &str) -> bool,
) -> String {
    let official = butterflow_core::registry::OFFICIAL_SCOPE.trim_start_matches('@');
    match scope {
        Some(scope) => {
            let scope = scope.trim_start_matches('@');
            if scope == official && !listed(None, name) {
                name.to_string()
            } else {
                format!("@{scope}/{name}")
            }
        }
        None if listed(Some(official), name) => {
            format!("{}{name}", butterflow_core::registry::UNSCOPED_PREFIX)
        }
        None => name.to_string(),
    }
}

fn build_search_output(result: &RegistrySearchResponse) -> SearchResponseOutput<'_> {
    SearchResponseOutput {
        total: result.total,
        packages: result
            .packages
            .iter()
            .map(|package| PackageOutput {
                package,
                metadata_coverage: package.metadata_coverage(),
            })
            .collect(),
        metadata_coverage: summarize_search_coverage(&result.packages),
        threshold_route_preview: evaluate_threshold_route(&result.packages),
    }
}

fn format_number(num: u32) -> String {
    if num >= 1_000_000 {
        format_suffix(num, 1_000_000.0, "M")
    } else if num >= 1_000 {
        format_suffix(num, 1_000.0, "K")
    } else {
        num.to_string()
    }
}

fn format_suffix(num: u32, divisor: f64, suffix: &str) -> String {
    let value = num as f64 / divisor;
    if value.fract() == 0.0 {
        format!("{value:.0}{suffix}")
    } else {
        format!("{value:.1}{suffix}")
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        search: super::Command,
    }

    fn parse(args: &[&str]) -> super::Command {
        Cli::try_parse_from(std::iter::once("search").chain(args.iter().copied()))
            .expect("parses")
            .search
    }

    #[test]
    fn query_joins_every_word() {
        let command = parse(&["legacy", "python", "logger"]);
        assert_eq!(
            super::joined_query(&command.query).as_deref(),
            Some("legacy python logger")
        );
        let quoted = parse(&["django n+1"]);
        assert_eq!(
            super::joined_query(&quoted.query).as_deref(),
            Some("django n+1")
        );
    }

    #[test]
    fn query_words_mix_with_options() {
        let command = parse(&["--language", "python", "sql", "injection"]);
        assert_eq!(command.language.as_deref(), Some("python"));
        assert_eq!(
            super::joined_query(&command.query).as_deref(),
            Some("sql injection")
        );
        let after = parse(&["pydantic", "v2", "--format", "json"]);
        assert_eq!(
            super::joined_query(&after.query).as_deref(),
            Some("pydantic v2")
        );
        assert!(matches!(after.format, super::OutputFormat::Json));
    }

    #[test]
    fn options_between_query_words() {
        let command = parse(&["sql", "--language", "python", "injection"]);
        assert_eq!(command.language.as_deref(), Some("python"));
        assert_eq!(
            super::joined_query(&command.query).as_deref(),
            Some("sql injection")
        );
    }

    #[test]
    fn a_quoted_query_is_sent_as_given() {
        let command = parse(&["  react  18 "]);
        assert_eq!(
            super::joined_query(&command.query).as_deref(),
            Some("  react  18 ")
        );
    }

    #[test]
    fn no_query_words_is_no_query() {
        assert_eq!(super::joined_query(&parse(&[]).query), None);
    }

    #[test]
    fn table_shows_official_packages_by_their_short_name() {
        let none = |_: Option<&str>, _: &str| false;
        assert_eq!(
            super::table_package_name(Some("codemod"), "pqc-audit", none),
            "pqc-audit"
        );
        assert_eq!(
            super::table_package_name(Some("@codemod"), "pqc-audit", none),
            "pqc-audit"
        );
        assert_eq!(
            super::table_package_name(Some("acme"), "pqc-audit", none),
            "@acme/pqc-audit"
        );
        assert_eq!(
            super::table_package_name(None, "pqc-audit", none),
            "pqc-audit"
        );
        // Both listed: each row shows a name that runs that row's package.
        let both = |_: Option<&str>, name: &str| name == "pqc-audit";
        assert_eq!(
            super::table_package_name(Some("codemod"), "pqc-audit", both),
            "@codemod/pqc-audit"
        );
        assert_eq!(
            super::table_package_name(None, "pqc-audit", both),
            "@/pqc-audit"
        );
        // Another scope's package of that name changes nothing for the unscoped row.
        let acme = |scope: Option<&str>, _: &str| scope == Some("acme");
        assert_eq!(
            super::table_package_name(None, "pqc-audit", acme),
            "pqc-audit"
        );
    }

    use super::*;
    use crate::suitability::{RegistryPackageOrganization, RegistryPackageOwner};

    #[test]
    fn build_search_output_embeds_metadata_coverage_summary() {
        let package = RegistrySearchPackage {
            id: "pkg-1".to_string(),
            name: "jest-to-vitest".to_string(),
            scope: Some("codemod".to_string()),
            display_name: Some("Jest to Vitest".to_string()),
            description: Some("Migrate tests".to_string()),
            author: "codemod".to_string(),
            license: Some("MIT".to_string()),
            repository: None,
            homepage: None,
            keywords: vec![],
            category: Some("testing".to_string()),
            latest_version: Some("1.0.0".to_string()),
            download_count: 1,
            star_count: 1,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: None,
            owner: RegistryPackageOwner {
                id: "owner".to_string(),
                username: "codemod".to_string(),
                name: "Codemod".to_string(),
            },
            organization: Some(RegistryPackageOrganization {
                id: "org".to_string(),
                name: "Codemod".to_string(),
                slug: "codemod".to_string(),
            }),
            frameworks: None,
            languages: None,
            version_ranges: None,
            confidence_hints: None,
            known_limits: None,
            quality_score: None,
            maintenance_score: None,
            adoption_score: None,
            pro_required: None,
            login_required: None,
        };

        let response = RegistrySearchResponse {
            total: 1,
            packages: vec![package],
        };
        let output = build_search_output(&response);

        assert_eq!(output.metadata_coverage.total_packages, 1);
        assert_eq!(output.metadata_coverage.packages_missing_contract_fields, 1);
        assert_eq!(
            output.threshold_route_preview.reason,
            "insufficient_metadata"
        );
    }
}
