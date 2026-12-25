use anyhow::Result;
use butterflow_core::registry::{package_selector, PUBLIC_REGISTRY_URL};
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
    package_spec: String,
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
            print_table(
                &search_result.response,
                args,
                search_result.public_registry.then_some(PUBLIC_REGISTRY_URL),
            )?;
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

fn print_table(
    result: &RegistrySearchResponse,
    args: &Command,
    registry_url: Option<&str>,
) -> Result<()> {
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
            let name = table_package_name(package, registry_url);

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

/// Only use a public short name for a listed official package that isn't
/// marked as restricted. A restricted package may be hidden during lookup.
fn table_package_name(package: &RegistrySearchPackage, registry_url: Option<&str>) -> String {
    let allow_short = package.login_required != Some(true) && package.pro_required != Some(true);
    package_selector(
        registry_url.filter(|_| allow_short),
        package.scope.as_deref(),
        &package.name,
        None,
    )
}

fn build_search_output(result: &RegistrySearchResponse) -> SearchResponseOutput<'_> {
    SearchResponseOutput {
        total: result.total,
        packages: result
            .packages
            .iter()
            .map(|package| PackageOutput {
                package,
                package_spec: package_selector(None, package.scope.as_deref(), &package.name, None),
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
    fn table_names_run_the_package_of_their_row() {
        let mut package = search_fixture();
        package.name = "x".into();
        for (scope, public, custom) in [
            (Some("codemod"), "x", "@codemod/x"),
            (Some("@codemod"), "x", "@codemod/x"),
            (Some("other"), "@other/x", "@other/x"),
            (None, "@/x", "@/x"),
        ] {
            package.scope = scope.map(str::to_string);
            assert_eq!(
                table_package_name(&package, Some(PUBLIC_REGISTRY_URL)),
                public
            );
            assert_eq!(
                table_package_name(&package, Some("http://127.0.0.1:9")),
                custom
            );
        }
        package.scope = Some("codemod".into());
        package.login_required = Some(true);
        assert_eq!(
            table_package_name(&package, Some(PUBLIC_REGISTRY_URL)),
            "@codemod/x"
        );
    }

    use super::*;
    use crate::suitability::{RegistryPackageOrganization, RegistryPackageOwner};

    fn search_fixture() -> RegistrySearchPackage {
        RegistrySearchPackage {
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
        }
    }

    #[test]
    fn build_search_output_embeds_metadata_coverage_summary() {
        let response = RegistrySearchResponse {
            total: 1,
            packages: vec![search_fixture()],
        };
        let output = build_search_output(&response);

        assert_eq!(output.metadata_coverage.total_packages, 1);
        assert_eq!(output.metadata_coverage.packages_missing_contract_fields, 1);
        assert_eq!(
            output.threshold_route_preview.reason,
            "insufficient_metadata"
        );
        let row = &serde_json::to_value(output).unwrap()["packages"][0];
        assert_eq!(row["name"], "jest-to-vitest");
        assert_eq!(row["scope"], "codemod");
        assert_eq!(row["package_spec"], "@codemod/jest-to-vitest");
    }
}
