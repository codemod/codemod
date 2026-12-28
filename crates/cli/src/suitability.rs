use crate::auth::TokenStorage;
use anyhow::{anyhow, Result};
use log::debug;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RegistrySearchRequest {
    pub query: Option<String>,
    pub language: Option<String>,
    pub framework: Option<String>,
    pub category: Option<String>,
    pub size: u32,
    pub from: u32,
    pub scope: Option<String>,
    pub registry: Option<String>,
}

impl Default for RegistrySearchRequest {
    fn default() -> Self {
        Self {
            query: None,
            language: None,
            framework: None,
            category: None,
            size: 20,
            from: 0,
            scope: None,
            registry: None,
        }
    }
}

#[derive(Debug)]
pub struct RegistrySearchResult {
    pub response: RegistrySearchResponse,
    pub public_registry: bool,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct RegistrySearchResponse {
    pub total: u32,
    pub packages: Vec<RegistrySearchPackage>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct RegistrySearchPackage {
    pub id: String,
    pub name: String,
    pub scope: Option<String>,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub author: String,
    pub license: Option<String>,
    pub repository: Option<String>,
    pub homepage: Option<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    pub category: Option<String>,
    pub latest_version: Option<String>,
    #[serde(default)]
    pub download_count: u32,
    #[serde(default)]
    pub star_count: u32,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub owner: RegistryPackageOwner,
    pub organization: Option<RegistryPackageOrganization>,
    pub frameworks: Option<Vec<String>>,
    pub languages: Option<Vec<String>>,
    pub version_ranges: Option<Vec<String>>,
    pub confidence_hints: Option<Vec<String>>,
    pub known_limits: Option<Vec<String>>,
    pub quality_score: Option<f32>,
    pub maintenance_score: Option<f32>,
    pub adoption_score: Option<f32>,
    pub pro_required: Option<bool>,
    pub login_required: Option<bool>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct RegistryPackageOwner {
    pub id: String,
    pub username: String,
    pub name: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct RegistryPackageOrganization {
    pub id: String,
    pub name: String,
    pub slug: String,
}

pub const REQUIRED_SUITABILITY_FIELDS: [&str; 10] = [
    "frameworks",
    "languages",
    "version_ranges",
    "confidence_hints",
    "known_limits",
    "quality_score",
    "maintenance_score",
    "adoption_score",
    "pro_required",
    "login_required",
];

pub const DIRECT_ROUTE_THRESHOLD: u8 = 95;
pub const ADAPT_ROUTE_THRESHOLD: u8 = 80;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SuitabilityRouteBand {
    Direct,
    Adapt,
    Build,
    Degraded,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SuitabilityRouteDecision {
    pub band: SuitabilityRouteBand,
    pub score: Option<u8>,
    pub reason: String,
    pub package_id: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct MetadataCoverage {
    pub required_fields: Vec<&'static str>,
    pub present_fields: Vec<&'static str>,
    pub missing_fields: Vec<&'static str>,
    pub completeness_ratio: f32,
    pub ready_for_threshold_routing: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SearchCoverageSummary {
    pub total_packages: usize,
    pub required_fields: Vec<&'static str>,
    pub packages_ready_for_threshold_routing: usize,
    pub packages_missing_contract_fields: usize,
    pub missing_field_counts: BTreeMap<&'static str, usize>,
}

/// How long one search request may take, and how long connecting may take.
/// Without them a stalled connect waited for the OS (about 75 s on macOS)
/// before failing. A timeout is retried like any registry request.
const SEARCH_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const SEARCH_TIMEOUT: Duration = Duration::from_secs(30);

pub async fn search_registry(request: RegistrySearchRequest) -> Result<RegistrySearchResult> {
    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;

    let registry_url = request.registry.clone().unwrap_or(config.default_registry);
    let token = storage
        .get_auth_for_registry(&registry_url)
        .ok()
        .flatten()
        .map(|auth| auth.tokens.access_token);
    search_registry_at(&registry_url, token.as_deref(), request).await
}

/// Searches `registry_url` with the registry's retry policy: connection
/// errors, timeouts and 5xx answers are retried three times (see
/// `butterflow_core::registry::get_registry_with_retry`).
async fn search_registry_at(
    registry_url: &str,
    token: Option<&str>,
    request: RegistrySearchRequest,
) -> Result<RegistrySearchResult> {
    let client = butterflow_core::registry::registry_http_client()
        .connect_timeout(SEARCH_CONNECT_TIMEOUT)
        .timeout(SEARCH_TIMEOUT)
        .build()?;
    search_registry_with(&client, registry_url, token, request).await
}

/// [`search_registry_at`] with a given client (tests use short timeouts).
async fn search_registry_with(
    client: &reqwest::Client,
    registry_url: &str,
    token: Option<&str>,
    request: RegistrySearchRequest,
) -> Result<RegistrySearchResult> {
    debug!(
        "Searching packages in registry: {}",
        butterflow_core::registry::redact_url(registry_url)
    );

    let endpoint = format!("{registry_url}/api/v1/registry/search");
    let mut query_params: Vec<(&str, String)> = Vec::new();

    if let Some(query) = request.query {
        query_params.push(("q", query));
    }
    if let Some(language) = request.language {
        query_params.push(("language", language));
    }
    if let Some(framework) = request.framework {
        query_params.push(("framework", framework));
    }
    if let Some(category) = request.category {
        query_params.push(("category", category));
    }
    if let Some(scope) = request.scope {
        query_params.push(("scope", scope));
    }
    let (page, limit) = pagination_from_size_from(request.size, request.from);
    query_params.push(("page", page.to_string()));
    query_params.push(("limit", limit.to_string()));

    let (status, body) =
        butterflow_core::registry::get_registry_with_retry(client, &endpoint, |builder| {
            let builder = builder.query(&query_params);
            match token {
                Some(token) => builder.header("Authorization", format!("Bearer {token}")),
                None => builder,
            }
        })
        .await?;

    if !status.is_success() {
        return Err(anyhow!(
            "Search failed with status {}: {}",
            status,
            error_body_excerpt(&body)
        ));
    }

    let response_body: RegistrySearchResponse = serde_json::from_slice(&body)?;
    Ok(RegistrySearchResult {
        response: response_body,
        public_registry: butterflow_core::registry::is_public_registry(registry_url),
    })
}

/// A registry's error body as shown to the user: it is untrusted text, so
/// control characters (terminal escapes) are dropped, whitespace is folded
/// and it is cut to 300 characters.
fn error_body_excerpt(body: &[u8]) -> String {
    const LIMIT: usize = 300;
    let text = String::from_utf8_lossy(body);
    let cleaned = text
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| !c.is_control())
        .collect::<String>();
    let folded = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if folded.chars().count() > LIMIT {
        format!("{}…", folded.chars().take(LIMIT).collect::<String>())
    } else {
        folded
    }
}

fn pagination_from_size_from(size: u32, from: u32) -> (u32, u32) {
    let limit = size.max(1);
    let page = (from / limit) + 1;
    (page, limit)
}

pub fn summarize_search_coverage(packages: &[RegistrySearchPackage]) -> SearchCoverageSummary {
    let mut packages_ready_for_threshold_routing = 0usize;
    let mut missing_field_counts: BTreeMap<&'static str, usize> = REQUIRED_SUITABILITY_FIELDS
        .iter()
        .map(|field| (*field, 0usize))
        .collect();

    for package in packages {
        let metadata_coverage = package.metadata_coverage();
        if metadata_coverage.ready_for_threshold_routing {
            packages_ready_for_threshold_routing += 1;
        }

        for missing_field in &metadata_coverage.missing_fields {
            if let Some(count) = missing_field_counts.get_mut(missing_field) {
                *count += 1;
            }
        }
    }

    SearchCoverageSummary {
        total_packages: packages.len(),
        required_fields: REQUIRED_SUITABILITY_FIELDS.to_vec(),
        packages_ready_for_threshold_routing,
        packages_missing_contract_fields: packages.len() - packages_ready_for_threshold_routing,
        missing_field_counts,
    }
}

pub fn evaluate_threshold_route(packages: &[RegistrySearchPackage]) -> SuitabilityRouteDecision {
    if packages.is_empty() {
        return SuitabilityRouteDecision {
            band: SuitabilityRouteBand::Degraded,
            score: None,
            reason: "no_candidates".to_string(),
            package_id: None,
        };
    }

    let mut scored_candidates = packages
        .iter()
        .filter_map(|package| {
            score_package_for_threshold_route(package).map(|score| (package, score))
        })
        .collect::<Vec<_>>();

    if scored_candidates.is_empty() {
        return SuitabilityRouteDecision {
            band: SuitabilityRouteBand::Degraded,
            score: None,
            reason: "insufficient_metadata".to_string(),
            package_id: None,
        };
    }

    scored_candidates.sort_by(|(left_package, left_score), (right_package, right_score)| {
        right_score
            .cmp(left_score)
            .then_with(|| {
                right_package
                    .download_count
                    .cmp(&left_package.download_count)
            })
            .then_with(|| right_package.star_count.cmp(&left_package.star_count))
            .then_with(|| left_package.id.cmp(&right_package.id))
    });
    let (best_package, best_score) = scored_candidates[0];

    let band = if best_score >= DIRECT_ROUTE_THRESHOLD {
        SuitabilityRouteBand::Direct
    } else if best_score >= ADAPT_ROUTE_THRESHOLD {
        SuitabilityRouteBand::Adapt
    } else {
        SuitabilityRouteBand::Build
    };

    SuitabilityRouteDecision {
        band,
        score: Some(best_score),
        reason: format!(
            "best_candidate:{} score:{} thresholds:direct>={} adapt>={}",
            best_package.id, best_score, DIRECT_ROUTE_THRESHOLD, ADAPT_ROUTE_THRESHOLD
        ),
        package_id: Some(best_package.id.clone()),
    }
}

fn score_package_for_threshold_route(package: &RegistrySearchPackage) -> Option<u8> {
    if !package.metadata_coverage().ready_for_threshold_routing {
        return None;
    }

    let quality = package.quality_score?;
    let maintenance = package.maintenance_score?;
    let adoption = package.adoption_score?;

    let average = ((quality + maintenance + adoption) / 3.0) * 100.0;
    Some(average.round().clamp(0.0, 100.0) as u8)
}

impl RegistrySearchPackage {
    pub fn metadata_coverage(&self) -> MetadataCoverage {
        let field_presence = [
            ("frameworks", is_non_empty_list(self.frameworks.as_ref())),
            ("languages", is_non_empty_list(self.languages.as_ref())),
            (
                "version_ranges",
                is_non_empty_list(self.version_ranges.as_ref()),
            ),
            (
                "confidence_hints",
                is_non_empty_list(self.confidence_hints.as_ref()),
            ),
            (
                "known_limits",
                is_non_empty_list(self.known_limits.as_ref()),
            ),
            ("quality_score", self.quality_score.is_some()),
            ("maintenance_score", self.maintenance_score.is_some()),
            ("adoption_score", self.adoption_score.is_some()),
            ("pro_required", self.pro_required.is_some()),
            ("login_required", self.login_required.is_some()),
        ];

        let present_fields = field_presence
            .iter()
            .filter_map(|(field, present)| present.then_some(*field))
            .collect::<Vec<_>>();
        let missing_fields = field_presence
            .iter()
            .filter_map(|(field, present)| (!present).then_some(*field))
            .collect::<Vec<_>>();

        MetadataCoverage {
            required_fields: REQUIRED_SUITABILITY_FIELDS.to_vec(),
            present_fields: present_fields.clone(),
            missing_fields: missing_fields.clone(),
            completeness_ratio: present_fields.len() as f32
                / REQUIRED_SUITABILITY_FIELDS.len() as f32,
            ready_for_threshold_routing: missing_fields.is_empty(),
        }
    }
}

fn is_non_empty_list(value: Option<&Vec<String>>) -> bool {
    value.map(|items| !items.is_empty()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the fake registry answers, request by request.
    #[derive(Clone, Copy)]
    enum Answer {
        Status(u16),
        /// Accept the request and never answer.
        Stall,
        Ok,
    }

    /// A registry that gives `answers` in order (then `Ok` with an empty
    /// result). Gives its URL and the request heads it saw.
    async fn fake_search_registry(
        answers: Vec<Answer>,
    ) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let url = format!("http://{}", listener.local_addr().expect("address"));
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = std::sync::Arc::clone(&seen);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                // Read through the end of the head: one read may not hold it.
                let mut head = Vec::new();
                let mut buffer = [0u8; 1024];
                while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                    match stream.read(&mut buffer).await {
                        Ok(0) | Err(_) => break,
                        Ok(read) => head.extend_from_slice(&buffer[..read]),
                    }
                }
                let attempt = {
                    let mut seen = recorded.lock().expect("seen");
                    seen.push(String::from_utf8_lossy(&head).to_string());
                    seen.len()
                };
                let answer = answers.get(attempt - 1).copied().unwrap_or(Answer::Ok);
                let (status, body) = match answer {
                    Answer::Stall => {
                        tokio::spawn(async move {
                            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                            drop(stream);
                        });
                        continue;
                    }
                    Answer::Status(code) => {
                        (format!("{code} Fault"), "fault \u{1b}[31mred".to_string())
                    }
                    Answer::Ok => (
                        "200 OK".to_string(),
                        r#"{"total":0,"packages":[]}"#.to_string(),
                    ),
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            }
        });
        (url, seen)
    }

    #[tokio::test]
    async fn search_retries_a_5xx_answer_with_query_and_auth() {
        let (url, seen) = fake_search_registry(vec![Answer::Status(503)]).await;
        let request = RegistrySearchRequest {
            query: Some("legacy logger".to_string()),
            ..Default::default()
        };
        let result = search_registry_at(&url, Some("tok-123"), request)
            .await
            .expect("search succeeds on the second try");
        assert_eq!(result.response.total, 0);
        let seen = seen.lock().expect("seen");
        assert_eq!(seen.len(), 2);
        for head in seen.iter() {
            assert!(head.contains("q=legacy+logger"), "query sent: {head}");
            assert!(
                head.to_ascii_lowercase()
                    .contains("authorization: bearer tok-123"),
                "auth sent: {head}"
            );
        }
    }

    #[tokio::test]
    async fn search_does_not_retry_a_4xx_answer() {
        let (url, seen) = fake_search_registry(vec![Answer::Status(404)]).await;
        let error = search_registry_at(&url, None, RegistrySearchRequest::default())
            .await
            .expect_err("404 fails");
        assert_eq!(seen.lock().expect("seen").len(), 1);
        let message = error.to_string();
        assert!(message.contains("404"), "{message}");
        // The body is shown without its terminal escape.
        assert!(!message.contains('\u{1b}'), "{message:?}");
    }

    #[tokio::test]
    async fn search_retries_a_stalled_answer_after_its_timeout() {
        let (url, seen) = fake_search_registry(vec![Answer::Stall]).await;
        let client = butterflow_core::registry::registry_http_client()
            .timeout(std::time::Duration::from_millis(200))
            .build()
            .unwrap();
        let result = search_registry_with(&client, &url, None, RegistrySearchRequest::default())
            .await
            .expect("second try answers");
        assert_eq!(result.response.total, 0);
        assert_eq!(seen.lock().expect("seen").len(), 2);
    }

    #[tokio::test]
    async fn search_reports_a_refused_connection_with_its_attempts() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = closed.local_addr().unwrap();
        drop(closed);
        // A custom registry URL with credentials in it: they never show.
        let url = format!("http://alice:pa55@{address}");
        let error = search_registry_at(&url, None, RegistrySearchRequest::default())
            .await
            .expect_err("nothing listens");
        let message = error.to_string();
        assert!(message.contains("4 attempts"), "{message}");
        assert!(message.contains("/api/v1/registry/search"), "{message}");
        assert!(
            !message.contains("alice") && !message.contains("pa55"),
            "{message}"
        );
    }

    #[test]
    fn error_body_excerpt_is_plain_and_short() {
        assert_eq!(
            error_body_excerpt(b"bad\x1b[2J\r\nrequest"),
            "bad[2J request"
        );
        assert_eq!(error_body_excerpt(&[b'x'; 400]).chars().count(), 301);
    }

    fn sample_package() -> RegistrySearchPackage {
        RegistrySearchPackage {
            id: "pkg-123".to_string(),
            name: "jest-to-vitest".to_string(),
            scope: Some("codemod".to_string()),
            display_name: Some("Jest to Vitest".to_string()),
            description: Some("Migrate test runner".to_string()),
            author: "codemod".to_string(),
            license: Some("MIT".to_string()),
            repository: Some("https://github.com/codemod".to_string()),
            homepage: Some("https://codemod.com".to_string()),
            keywords: vec!["jest".to_string(), "vitest".to_string()],
            category: Some("testing".to_string()),
            latest_version: Some("1.0.0".to_string()),
            download_count: 100,
            star_count: 10,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: Some("2026-01-02T00:00:00Z".to_string()),
            owner: RegistryPackageOwner {
                id: "owner-1".to_string(),
                username: "codemod".to_string(),
                name: "Codemod".to_string(),
            },
            organization: Some(RegistryPackageOrganization {
                id: "org-1".to_string(),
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
    fn metadata_coverage_marks_baseline_payload_as_missing_contract_fields() {
        let package = sample_package();
        let coverage = package.metadata_coverage();

        assert_eq!(coverage.present_fields.len(), 0);
        assert_eq!(
            coverage.missing_fields.len(),
            REQUIRED_SUITABILITY_FIELDS.len()
        );
        assert_eq!(coverage.completeness_ratio, 0.0);
        assert!(!coverage.ready_for_threshold_routing);
    }

    #[test]
    fn metadata_coverage_marks_package_ready_when_all_required_fields_exist() {
        let mut package = sample_package();
        package.frameworks = Some(vec!["react".to_string()]);
        package.languages = Some(vec!["typescript".to_string()]);
        package.version_ranges = Some(vec!["react=>=18".to_string()]);
        package.confidence_hints = Some(vec!["targets declared".to_string()]);
        package.known_limits = Some(vec!["jsx-runtime edge cases".to_string()]);
        package.quality_score = Some(0.92);
        package.maintenance_score = Some(0.87);
        package.adoption_score = Some(0.76);
        package.pro_required = Some(false);
        package.login_required = Some(true);

        let coverage = package.metadata_coverage();

        assert_eq!(coverage.missing_fields.len(), 0);
        assert_eq!(
            coverage.present_fields.len(),
            REQUIRED_SUITABILITY_FIELDS.len()
        );
        assert_eq!(coverage.completeness_ratio, 1.0);
        assert!(coverage.ready_for_threshold_routing);
    }

    #[test]
    fn summarize_search_coverage_counts_missing_fields() {
        let mut ready_package = sample_package();
        ready_package.frameworks = Some(vec!["react".to_string()]);
        ready_package.languages = Some(vec!["typescript".to_string()]);
        ready_package.version_ranges = Some(vec!["react=>=18".to_string()]);
        ready_package.confidence_hints = Some(vec!["targets declared".to_string()]);
        ready_package.known_limits = Some(vec!["none".to_string()]);
        ready_package.quality_score = Some(0.9);
        ready_package.maintenance_score = Some(0.8);
        ready_package.adoption_score = Some(0.7);
        ready_package.pro_required = Some(false);
        ready_package.login_required = Some(false);

        let missing_package = sample_package();
        let summary = summarize_search_coverage(&[ready_package, missing_package]);

        assert_eq!(summary.total_packages, 2);
        assert_eq!(summary.packages_ready_for_threshold_routing, 1);
        assert_eq!(summary.packages_missing_contract_fields, 1);
        assert_eq!(summary.missing_field_counts["frameworks"], 1);
        assert_eq!(summary.missing_field_counts["login_required"], 1);
    }

    #[test]
    fn evaluate_threshold_route_returns_degraded_when_no_candidates() {
        let decision = evaluate_threshold_route(&[]);
        assert_eq!(decision.band, SuitabilityRouteBand::Degraded);
        assert_eq!(decision.reason, "no_candidates");
        assert_eq!(decision.score, None);
        assert_eq!(decision.package_id, None);
    }

    #[test]
    fn evaluate_threshold_route_returns_degraded_when_metadata_is_missing() {
        let decision = evaluate_threshold_route(&[sample_package()]);
        assert_eq!(decision.band, SuitabilityRouteBand::Degraded);
        assert_eq!(decision.reason, "insufficient_metadata");
        assert_eq!(decision.score, None);
        assert_eq!(decision.package_id, None);
    }

    #[test]
    fn evaluate_threshold_route_maps_score_bands() {
        let mut direct = sample_package();
        direct.id = "pkg-direct".to_string();
        direct.frameworks = Some(vec!["react".to_string()]);
        direct.languages = Some(vec!["typescript".to_string()]);
        direct.version_ranges = Some(vec!["react=>=18".to_string()]);
        direct.confidence_hints = Some(vec!["high confidence".to_string()]);
        direct.known_limits = Some(vec!["none".to_string()]);
        direct.quality_score = Some(0.99);
        direct.maintenance_score = Some(0.98);
        direct.adoption_score = Some(0.97);
        direct.pro_required = Some(false);
        direct.login_required = Some(false);

        let mut adapt = direct.clone();
        adapt.id = "pkg-adapt".to_string();
        adapt.quality_score = Some(0.85);
        adapt.maintenance_score = Some(0.82);
        adapt.adoption_score = Some(0.80);

        let mut build = direct.clone();
        build.id = "pkg-build".to_string();
        build.quality_score = Some(0.70);
        build.maintenance_score = Some(0.68);
        build.adoption_score = Some(0.66);

        let direct_decision = evaluate_threshold_route(&[direct]);
        assert_eq!(direct_decision.band, SuitabilityRouteBand::Direct);
        assert!(direct_decision.score.is_some_and(|score| score >= 95));

        let adapt_decision = evaluate_threshold_route(&[adapt]);
        assert_eq!(adapt_decision.band, SuitabilityRouteBand::Adapt);
        assert!(adapt_decision
            .score
            .is_some_and(|score| (80..95).contains(&score)));

        let build_decision = evaluate_threshold_route(&[build]);
        assert_eq!(build_decision.band, SuitabilityRouteBand::Build);
        assert!(build_decision.score.is_some_and(|score| score < 80));
    }

    #[test]
    fn pagination_from_size_from_translates_offset_and_size() {
        let (page, limit) = pagination_from_size_from(20, 40);
        assert_eq!(page, 3);
        assert_eq!(limit, 20);
    }

    #[test]
    fn pagination_from_size_from_clamps_zero_size_to_one() {
        let (page, limit) = pagination_from_size_from(0, 0);
        assert_eq!(page, 1);
        assert_eq!(limit, 1);
    }
}
