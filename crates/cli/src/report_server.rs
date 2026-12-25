use anyhow::Result;
use butterflow_core::report::{ExecutionReport, ShareLevel, ShareOptions};
use codemod_agents::{Adapter, AgentEvent, Autonomy, ReadOnly, Run, Stream, Task};
use codemod_workflow::redact::Redactor;
use hyper::header::{CONTENT_TYPE, HOST, ORIGIN};
use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, HeaderMap, Method, Request, Response, Server, StatusCode};
use std::convert::Infallible;
use std::io::Write as _;
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::auth::{OidcClient, TokenStorage};
use crate::feedback;

const FEEDBACK_CATEGORY: &str = "codemod-performance";
const FEEDBACK_AGENT_TIMEOUT: Duration = Duration::from_secs(120);
/// How long shutting down waits for a drafting agent to be stopped: longer
/// than the agent's process group gets to end.
const FEEDBACK_AGENT_STOP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_FEEDBACK_MESSAGE_LEN: usize = 4000;
const REPORT_SERVER_IDLE_TIMEOUT: Duration = Duration::from_secs(300);
const REPORT_SERVER_IDLE_CHECK_INTERVAL: Duration = Duration::from_secs(5);

struct ReportServerState {
    last_activity: Mutex<Instant>,
    /// The cancel flag of each feedback job in progress.
    feedback_jobs: Mutex<Vec<Arc<AtomicBool>>>,
}

impl ReportServerState {
    fn new() -> Self {
        Self {
            last_activity: Mutex::new(Instant::now()),
            feedback_jobs: Mutex::new(Vec::new()),
        }
    }

    fn touch(&self) {
        if let Ok(mut last_activity) = self.last_activity.lock() {
            *last_activity = Instant::now();
        }
    }

    fn idle_for(&self) -> Duration {
        self.last_activity
            .lock()
            .map(|last_activity| last_activity.elapsed())
            .unwrap_or_default()
    }

    fn feedback_jobs(&self) -> std::sync::MutexGuard<'_, Vec<Arc<AtomicBool>>> {
        self.feedback_jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn has_active_feedback_jobs(&self) -> bool {
        !self.feedback_jobs().is_empty()
    }

    fn start_feedback_job(self: &Arc<Self>) -> FeedbackJob {
        let cancel = Arc::new(AtomicBool::new(false));
        self.feedback_jobs().push(Arc::clone(&cancel));
        self.touch();
        FeedbackJob {
            state: Arc::clone(self),
            cancel,
        }
    }

    /// Stop the agents drafting feedback, and wait until they are gone or
    /// [`FEEDBACK_AGENT_STOP_TIMEOUT`] has passed. For shutting down: an
    /// agent left running would outlive the server.
    async fn stop_feedback_jobs(&self) {
        for cancel in self.feedback_jobs().iter() {
            cancel.store(true, Ordering::SeqCst);
        }
        let deadline = Instant::now() + FEEDBACK_AGENT_STOP_TIMEOUT;
        while self.has_active_feedback_jobs() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

/// A feedback job in progress, from its request to the end of its agent's
/// run. Setting `cancel` stops the agent.
struct FeedbackJob {
    state: Arc<ReportServerState>,
    cancel: Arc<AtomicBool>,
}

impl Drop for FeedbackJob {
    fn drop(&mut self) {
        self.state
            .feedback_jobs()
            .retain(|cancel| !Arc::ptr_eq(cancel, &self.cancel));
        self.state.touch();
    }
}

/// Embedded report HTML (built by Preact SPA in report-ui/)
#[cfg(not(debug_assertions))]
const REPORT_HTML: &str = include_str!("../report-ui/dist/index.html");

/// In debug builds, try to read the built SPA from disk at runtime
#[cfg(debug_assertions)]
fn get_report_html() -> String {
    let compile_time_manifest_dir =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("report-ui/dist/index.html");
    let candidates = [
        compile_time_manifest_dir,
        std::path::PathBuf::from("crates/cli/report-ui/dist/index.html"),
        std::path::PathBuf::from("report-ui/dist/index.html"),
    ];

    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let path = std::path::PathBuf::from(&manifest_dir).join("report-ui/dist/index.html");
        if let Ok(contents) = std::fs::read_to_string(&path) {
            return contents;
        }
    }

    for candidate in &candidates {
        if let Ok(contents) = std::fs::read_to_string(candidate) {
            return contents;
        }
    }

    r#"<!DOCTYPE html>
<html>
<head><title>Codemod Report</title></head>
<body style="background:#0a0a0a;color:#e5e5e5;font-family:monospace;padding:2rem">
<h1>Report UI not built</h1>
<p>Run <code>cd crates/cli/report-ui && pnpm install && pnpm build</code> to build the report UI.</p>
</body>
</html>"#
        .to_string()
}

/// The ports the report server tries, in order. The port is not a secret:
/// requests are authorized by [`ReportServerAuth`].
const REPORT_SERVER_PORTS: std::ops::Range<u16> = 9100..9200;
/// The request header that carries the report's access token.
const REPORT_TOKEN_HEADER: &str = "x-codemod-report-token";
/// The largest request body the report UI sends.
const MAX_REQUEST_BODY_BYTES: usize = 64 * 1024;

/// Who may use one report server: requests addressed to this loopback port
/// that carry this server's token. The token is made fresh for each server
/// from the OS random source and reaches the browser only in the fragment of
/// the URL the CLI opens, which browsers never send in requests or referrers.
struct ReportServerAuth {
    port: u16,
    token: String,
}

impl ReportServerAuth {
    fn new(port: u16) -> Self {
        Self {
            port,
            token: new_report_token(),
        }
    }

    /// The URL the CLI opens: the token is in the fragment, for the UI.
    fn launch_url(&self) -> String {
        format!("http://127.0.0.1:{}/#token={}", self.port, self.token)
    }

    /// The URL shown in the terminal, without the token.
    fn display_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn token_matches(&self, candidate: &[u8]) -> bool {
        let expected = self.token.as_bytes();
        // Compare in time that does not depend on where the bytes differ.
        candidate.len() == expected.len()
            && candidate
                .iter()
                .zip(expected)
                .fold(0u8, |diff, (a, b)| diff | (a ^ b))
                == 0
    }
}

fn new_report_token() -> String {
    use base64::Engine;
    use rand::RngCore;

    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Bind the first free loopback port in the range. The listener is kept, so
/// no other process can take the port between the check and the bind.
fn bind_loopback(ports: std::ops::Range<u16>) -> Option<TcpListener> {
    ports
        .into_iter()
        .find_map(|port| TcpListener::bind(("127.0.0.1", port)).ok())
}

/// What the report server serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Index,
    Report,
    AuthStatus,
    Share,
    FeedbackStatus,
    Feedback,
    FeedbackAgentStream,
    FeedbackAgent,
    Login,
    Shutdown,
}

impl Route {
    fn find(method: &Method, path: &str) -> Option<Self> {
        Some(match (method, path) {
            (&Method::GET, "/") => Self::Index,
            (&Method::GET, "/api/report") => Self::Report,
            (&Method::GET, "/api/auth-status") => Self::AuthStatus,
            (&Method::POST, "/api/share") => Self::Share,
            (&Method::GET, "/api/feedback/status") => Self::FeedbackStatus,
            (&Method::POST, "/api/feedback") => Self::Feedback,
            (&Method::POST, "/api/feedback/agent/stream") => Self::FeedbackAgentStream,
            (&Method::POST, "/api/feedback/agent") => Self::FeedbackAgent,
            (&Method::POST, "/api/login") => Self::Login,
            (&Method::POST, "/api/shutdown") => Self::Shutdown,
            _ => return None,
        })
    }

    /// The page itself holds no report data: it is the same for every run.
    /// Everything else needs the token.
    fn needs_token(self) -> bool {
        self != Self::Index
    }

    /// Routes that act: upload, submit feedback, start an agent, log in,
    /// shut down. They take JSON from the report UI's own origin only.
    fn changes_state(self) -> bool {
        matches!(
            self,
            Self::Share
                | Self::Feedback
                | Self::FeedbackAgentStream
                | Self::FeedbackAgent
                | Self::Login
                | Self::Shutdown
        )
    }
}

/// The one value of a header, or an error when it is missing, repeated or
/// not visible ASCII.
fn single_header(
    headers: &HeaderMap,
    name: impl hyper::header::AsHeaderName + Clone,
) -> std::result::Result<Option<&str>, ()> {
    let mut values = headers.get_all(name.clone()).iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(());
    }
    value.to_str().map(Some).map_err(|_| ())
}

/// The request's Host when it names this server's loopback port exactly
/// (`127.0.0.1:<port>` or `localhost:<port>`), lowercased.
fn expected_host(req: &Request<Body>, port: u16) -> Option<String> {
    let host = single_header(req.headers(), HOST)
        .ok()??
        .to_ascii_lowercase();
    let allowed = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    if !allowed.contains(&host) {
        return None;
    }
    // A request in absolute form must name the same server.
    if let Some(authority) = req.uri().authority() {
        if !authority.as_str().eq_ignore_ascii_case(&host) {
            return None;
        }
    }
    Some(host)
}

fn is_json_content_type(headers: &HeaderMap) -> bool {
    let Ok(Some(content_type)) = single_header(headers, CONTENT_TYPE) else {
        return false;
    };
    let media_type = content_type.split(';').next().map(str::trim).unwrap_or("");
    media_type.eq_ignore_ascii_case("application/json")
}

/// Why a request was refused before reaching its route.
#[derive(Debug, PartialEq, Eq)]
struct Rejection {
    status: StatusCode,
    message: &'static str,
}

fn rejection(status: StatusCode, message: &'static str) -> Rejection {
    Rejection { status, message }
}

impl Rejection {
    fn into_response(self) -> Response<Body> {
        json_error(self.status, self.message)
    }
}

/// Decide whether a request may reach its route, before its body is read.
///
/// In order: the Host must be this server's loopback address and port; the
/// route must exist; an Origin, when sent, must be this server; API routes
/// need the token and are refused when the browser says the request came
/// from another site; routes that act also need an Origin and a JSON body.
fn authorize(
    req: &Request<Body>,
    auth: &ReportServerAuth,
) -> std::result::Result<Route, Rejection> {
    let Some(host) = expected_host(req, auth.port) else {
        return Err(rejection(
            StatusCode::MISDIRECTED_REQUEST,
            "This report server only answers requests to its own loopback address.",
        ));
    };
    let Some(route) = Route::find(req.method(), req.uri().path()) else {
        return Err(rejection(StatusCode::NOT_FOUND, "Not Found"));
    };
    let headers = req.headers();

    let origin = match single_header(headers, ORIGIN) {
        Ok(origin) => origin,
        Err(()) => return Err(rejection(StatusCode::FORBIDDEN, "Invalid Origin header.")),
    };
    if let Some(origin) = origin {
        if !origin.eq_ignore_ascii_case(&format!("http://{host}")) {
            return Err(rejection(
                StatusCode::FORBIDDEN,
                "Requests must come from the report UI.",
            ));
        }
    }

    if route.needs_token() {
        match single_header(headers, "sec-fetch-site") {
            Ok(None) | Ok(Some("same-origin")) => {}
            _ => {
                return Err(rejection(
                    StatusCode::FORBIDDEN,
                    "Requests must come from the report UI.",
                ))
            }
        }
        let token = headers
            .get_all(REPORT_TOKEN_HEADER)
            .iter()
            .collect::<Vec<_>>();
        let valid = matches!(token.as_slice(), [token] if auth.token_matches(token.as_bytes()));
        if !valid {
            return Err(rejection(
                StatusCode::UNAUTHORIZED,
                "Missing or invalid report token. Open the report from the link the codemod CLI opened.",
            ));
        }
    }

    if route.changes_state() {
        if origin.is_none() {
            return Err(rejection(
                StatusCode::FORBIDDEN,
                "Requests must come from the report UI.",
            ));
        }
        if !is_json_content_type(headers) {
            return Err(rejection(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Requests must use application/json.",
            ));
        }
    }

    Ok(route)
}

/// Headers on every response: nothing is cached, no referrer is sent, the
/// page cannot be framed, and content types are taken as given.
fn harden(mut response: Response<Body>, route: Option<Route>) -> Response<Body> {
    let headers = response.headers_mut();
    let set = |headers: &mut HeaderMap, name: &'static str, value: &'static str| {
        headers.insert(name, hyper::header::HeaderValue::from_static(value));
    };
    set(headers, "cache-control", "no-store");
    set(headers, "referrer-policy", "no-referrer");
    set(headers, "x-content-type-options", "nosniff");
    set(headers, "x-frame-options", "DENY");
    set(headers, "cross-origin-resource-policy", "same-origin");
    set(
        headers,
        "content-security-policy",
        if route == Some(Route::Index) {
            // The page is one file with inline script and style; it talks
            // only to this server.
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
             img-src 'self' data:; font-src 'self' data:; connect-src 'self'; \
             base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
        } else {
            "default-src 'none'; frame-ancestors 'none'"
        },
    );
    response
}

fn json_response(status: StatusCode, body: String) -> Response<Body> {
    Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(Body::from(body))
        .unwrap()
}

fn json_error(status: StatusCode, error: impl std::fmt::Display) -> Response<Body> {
    json_response(
        status,
        serde_json::json!({ "error": error.to_string() }).to_string(),
    )
}

/// Read a request body, refusing one larger than the report UI sends.
async fn read_body(body: Body) -> Result<hyper::body::Bytes> {
    use hyper::body::HttpBody;

    let mut body = body;
    let mut bytes = Vec::new();
    while let Some(chunk) = body.data().await {
        let chunk = chunk?;
        if bytes.len() + chunk.len() > MAX_REQUEST_BODY_BYTES {
            anyhow::bail!("Request body is too large.");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes.into())
}

/// Everything one report server needs to answer requests.
struct ReportServerContext {
    report: ExecutionReport,
    local_report: ExecutionReport,
    redactor: Arc<Redactor>,
    state: Arc<ReportServerState>,
    auth: ReportServerAuth,
}

impl ReportServerContext {
    fn new(report: ExecutionReport, redactor: Arc<Redactor>, port: u16) -> Self {
        let local_report =
            report.redacted_for_display(&|text| redactor.report_text(text).into_owned());
        Self {
            report,
            local_report,
            redactor,
            state: Arc::new(ReportServerState::new()),
            auth: ReportServerAuth::new(port),
        }
    }
}

/// Handle incoming HTTP requests
async fn handle_request(
    req: Request<Body>,
    context: Arc<ReportServerContext>,
) -> std::result::Result<Response<Body>, Infallible> {
    let route = match authorize(&req, &context.auth) {
        Ok(route) => route,
        Err(rejection) => return Ok(harden(rejection.into_response(), None)),
    };
    context.state.touch();
    let response = dispatch(route, req, &context).await;
    Ok(harden(response, Some(route)))
}

/// Answer a request [`authorize`] let through.
async fn dispatch(
    route: Route,
    req: Request<Body>,
    context: &ReportServerContext,
) -> Response<Body> {
    let report = &context.report;
    let state = &context.state;
    match route {
        Route::Index => {
            #[cfg(not(debug_assertions))]
            let html = REPORT_HTML.to_string();
            #[cfg(debug_assertions)]
            let html = get_report_html();

            Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", "text/html; charset=utf-8")
                .body(Body::from(html))
                .unwrap()
        }

        Route::Report => json_response(
            StatusCode::OK,
            serde_json::to_string(&context.local_report).unwrap_or_default(),
        ),

        Route::AuthStatus => match handle_auth_status() {
            Ok(body) => json_response(StatusCode::OK, body),
            Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, e),
        },

        Route::Share => {
            let share_req = match parse_share_request(req).await {
                Ok(share_req) => share_req,
                Err(e) => return json_error(StatusCode::BAD_REQUEST, e),
            };
            match upload_report(report, &share_req.options(), &context.redactor).await {
                Ok(body) => json_response(StatusCode::OK, body),
                Err(e) => {
                    let status = if e.downcast_ref::<AuthError>().is_some() {
                        StatusCode::UNAUTHORIZED
                    } else {
                        StatusCode::INTERNAL_SERVER_ERROR
                    };
                    json_error(status, e)
                }
            }
        }

        Route::FeedbackStatus => match handle_feedback_status() {
            Ok(body) => json_response(StatusCode::OK, body),
            Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, e),
        },

        Route::Feedback => match handle_feedback_submit(req).await {
            Ok(body) => json_response(StatusCode::OK, body),
            Err(e) => json_error(StatusCode::BAD_REQUEST, e),
        },

        Route::FeedbackAgentStream => {
            match handle_feedback_agent_stream(
                req,
                &context.local_report,
                std::path::PathBuf::from(&report.target_path),
                state.clone(),
                context.redactor.clone(),
            )
            .await
            {
                Ok(response) => response,
                Err(e) => json_error(
                    StatusCode::BAD_REQUEST,
                    context.redactor.report_text(&e.to_string()),
                ),
            }
        }

        Route::FeedbackAgent => {
            match handle_feedback_agent_submit(
                req,
                &context.local_report,
                std::path::PathBuf::from(&report.target_path),
                state.clone(),
                &context.redactor,
            )
            .await
            {
                Ok(body) => json_response(StatusCode::OK, body),
                Err(e) => json_error(
                    StatusCode::BAD_REQUEST,
                    context.redactor.report_text(&e.to_string()),
                ),
            }
        }

        Route::Login => match handle_login().await {
            Ok(body) => json_response(StatusCode::OK, body),
            Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, e),
        },

        Route::Shutdown => {
            let state = state.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                // Exiting does not stop a drafting agent: it would be orphaned.
                state.stop_feedback_jobs().await;
                std::process::exit(0);
            });
            json_response(StatusCode::OK, "{}".to_string())
        }
    }
}

/// Body sent by the SPA when sharing
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShareRequest {
    #[serde(default = "default_share_level")]
    level: ShareLevel,
    #[serde(default = "default_include_code")]
    include_code: bool,
}

impl ShareRequest {
    fn options(&self) -> ShareOptions {
        ShareOptions {
            level: self.level.clone(),
            include_code: self.include_code,
        }
    }
}

/// Body sent by the SPA when submitting manual feedback
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct FeedbackSubmitRequest {
    #[serde(default = "default_feedback_category")]
    category: String,
    message: String,
}

/// Body sent by the SPA when asking an installed agent to submit feedback
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct FeedbackAgentRequest {
    agent: Option<String>,
}

fn default_share_level() -> ShareLevel {
    ShareLevel::WithFiles
}

/// A caller that doesn't say gets no code: the bundled UI always says.
fn default_include_code() -> bool {
    false
}

fn default_feedback_category() -> String {
    FEEDBACK_CATEGORY.to_string()
}

/// Typed error for authentication failures so the handler can return 401
#[derive(Debug)]
struct AuthError(String);

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AuthError {}

/// Handle auth status checks for the report UI
fn handle_auth_status() -> Result<String> {
    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;
    let registry_url = &config.default_registry;
    let auth = storage.get_auth_for_registry(registry_url)?;

    Ok(serde_json::json!({
        "authenticated": auth.is_some(),
        "username": auth.map(|auth| auth.user.username),
    })
    .to_string())
}

/// The share request's body: a JSON object, `{}` for the default level.
async fn parse_share_request(req: Request<Body>) -> Result<ShareRequest> {
    let body_bytes = read_body(req.into_body()).await?;
    serde_json::from_slice(&body_bytes)
        .map_err(|error| anyhow::anyhow!("Invalid share request JSON: {error}"))
}

/// Prepare the upload with every secret the live run knows. Both
/// `--share` and the local browser use this same boundary.
fn shared_report(
    report: &ExecutionReport,
    options: &ShareOptions,
    redactor: &Redactor,
) -> ExecutionReport {
    report.strip_for_sharing(options, &|text: &str| {
        redactor.report_text(text).into_owned()
    })
}

/// The share URL the registry returned for an upload.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShareResponse {
    url: Option<String>,
    share_url: Option<String>,
}

/// Upload `report` for `codemod <run> --share` and return its URL.
pub async fn share_report(
    report: &ExecutionReport,
    include_code: bool,
    redactor: &Redactor,
) -> Result<String> {
    let options = ShareOptions {
        level: ShareLevel::WithFiles,
        include_code,
    };
    share_url(&upload_report(report, &options, redactor).await?)
}

/// The link in the registry's response to an upload.
fn share_url(body: &str) -> Result<String> {
    let response: ShareResponse = serde_json::from_str(body)
        .map_err(|error| anyhow::anyhow!("Unexpected share response: {error}"))?;
    response
        .url
        .or(response.share_url)
        .filter(|url| !url.is_empty())
        .ok_or_else(|| anyhow::anyhow!("The registry did not return a share URL"))
}

/// Upload the shared form of `report`; the registry's response body.
async fn upload_report(
    report: &ExecutionReport,
    options: &ShareOptions,
    redactor: &Redactor,
) -> Result<String> {
    let stripped = shared_report(report, options, redactor);

    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;
    let registry_url = &config.default_registry;

    let auth = storage
        .get_auth_for_registry(registry_url)?
        .ok_or_else(|| {
            anyhow::anyhow!(AuthError(
                "Not logged in. Run `codemod login` to authenticate.".to_string()
            ))
        })?;

    post_report(registry_url, &auth.tokens.access_token, &stripped).await
}

/// POST `report` to `registry_url`. A transport error's URL loses its user
/// info, query and fragment: the error is printed.
async fn post_report(
    registry_url: &str,
    access_token: &str,
    report: &ExecutionReport,
) -> Result<String> {
    use butterflow_core::registry::sanitize_reqwest_error;
    let client = butterflow_core::registry::registry_http_client().build()?;
    let resp = client
        .post(format!("{registry_url}/api/v1/reports"))
        .bearer_auth(access_token)
        .json(report)
        .send()
        .await
        .map_err(sanitize_reqwest_error)?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();

        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(anyhow::anyhow!(AuthError(
                "Authentication expired or invalid. Please log in again.".to_string()
            )));
        }

        return Err(anyhow::anyhow!(
            "Failed to upload report: {} {}",
            status,
            body
        ));
    }

    let body = resp.text().await.map_err(sanitize_reqwest_error)?;
    Ok(body)
}

/// Handle feedback status checks for the report UI
fn handle_feedback_status() -> Result<String> {
    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;
    let agents = feedback_agents();
    let selected_agent = select_feedback_agent(&agents, None).ok().map(|(agent, _)| {
        serde_json::json!({
            "canonical": agent.id(),
            "label": agent.label(),
            "available": true,
        })
    });
    let agents = agents
        .iter()
        .map(|(agent, installed)| {
            serde_json::json!({
                "canonical": agent.id(),
                "label": agent.label(),
                "available": installed.is_some() && can_draft_feedback(*agent),
            })
        })
        .collect::<Vec<_>>();

    Ok(serde_json::json!({
        "disabled": feedback::feedback_disabled(),
        "enabled": config.anonymous_feedback.enabled,
        "consentedAt": config.anonymous_feedback.consented_at,
        "agents": agents,
        "selectedAgent": selected_agent,
    })
    .to_string())
}

/// Handle manual feedback submission from the report UI
async fn handle_feedback_submit(req: Request<Body>) -> Result<String> {
    let body_bytes = read_body(req.into_body()).await?;
    if body_bytes.is_empty() {
        anyhow::bail!("Feedback requests must include a JSON body.");
    }

    let submit_req: FeedbackSubmitRequest = serde_json::from_slice(&body_bytes)
        .map_err(|error| anyhow::anyhow!("Invalid feedback request JSON: {error}"))?;
    submit_report_feedback(submit_req.category, submit_req.message).await
}

/// Handle agent-drafted feedback submission from the report UI
async fn handle_feedback_agent_submit(
    req: Request<Body>,
    report: &ExecutionReport,
    target_path: std::path::PathBuf,
    state: Arc<ReportServerState>,
    redactor: &Redactor,
) -> Result<String> {
    let job = state.start_feedback_job();
    let agent_req = parse_feedback_agent_request(req).await?;

    let (agent, executable) =
        select_feedback_agent(&feedback_agents(), agent_req.agent.as_deref())?;
    let canonical = agent.id().to_string();
    let label = agent.label().to_string();
    let prompt = build_feedback_prompt(report);

    let draft = run_feedback_agent(agent, executable, &prompt, &target_path, job).await?;
    let message = parse_agent_feedback_message(&draft, Some(&target_path), redactor)?;
    let body = submit_report_feedback(FEEDBACK_CATEGORY.to_string(), message.clone()).await?;
    let message = format!(
        "Codemod name: {}\nCodemod version: {}\n\n{}",
        report.codemod_name,
        report.codemod_version.clone().unwrap_or("N/A".to_string()),
        message
    );
    let mut value: serde_json::Value = serde_json::from_str(&body)?;
    value["message"] = serde_json::Value::String(message);
    value["agent"] = serde_json::json!({
        "canonical": canonical,
        "label": label,
    });
    Ok(value.to_string())
}

async fn handle_feedback_agent_stream(
    req: Request<Body>,
    report: &ExecutionReport,
    target_path: std::path::PathBuf,
    state: Arc<ReportServerState>,
    redactor: Arc<Redactor>,
) -> Result<Response<Body>> {
    let agent_req = parse_feedback_agent_request(req).await?;

    let (agent, executable) =
        select_feedback_agent(&feedback_agents(), agent_req.agent.as_deref())?;
    let canonical = agent.id().to_string();
    let label = agent.label().to_string();
    let prompt = build_feedback_prompt(report);

    let (mut sender, body) = Body::channel();
    let job = state.start_feedback_job();
    tokio::spawn(async move {
        let agent_value = serde_json::json!({
            "canonical": canonical,
            "label": label,
        });
        let _ = send_stream_event(
            &mut sender,
            serde_json::json!({
                "type": "agent",
                "agent": agent_value,
            }),
        )
        .await;

        let draft = run_feedback_agent_stream(
            agent,
            executable,
            &prompt,
            &target_path,
            job,
            &mut sender,
            &redactor,
        )
        .await;

        match draft {
            Ok(draft) => {
                match parse_agent_feedback_message(&draft, Some(&target_path), &redactor) {
                    Ok(message) => {
                        let _ = send_stream_event(
                            &mut sender,
                            serde_json::json!({
                                "type": "done",
                                "message": message,
                                "agent": agent_value,
                            }),
                        )
                        .await;
                    }
                    Err(error) => {
                        let _ = send_stream_error(&mut sender, error, &redactor).await;
                    }
                }
            }
            Err(error) => {
                let _ = send_stream_error(&mut sender, error, &redactor).await;
            }
        }
    });

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/x-ndjson")
        .header("Cache-Control", "no-cache")
        .body(body)
        .unwrap())
}

async fn parse_feedback_agent_request(req: Request<Body>) -> Result<FeedbackAgentRequest> {
    let body_bytes = read_body(req.into_body()).await?;
    if body_bytes.is_empty() {
        anyhow::bail!("Feedback agent requests must include a JSON body.");
    }

    serde_json::from_slice(&body_bytes)
        .map_err(|error| anyhow::anyhow!("Invalid feedback agent request JSON: {error}"))
}

async fn submit_report_feedback(category: String, message: String) -> Result<String> {
    let category = sanitize_feedback_category(&category)?;
    let message = sanitize_feedback_message(&message)?;

    let consented_at = feedback::persist_feedback_consent()?;
    feedback::submit_anonymous_feedback(category.clone(), message.clone()).await?;

    Ok(serde_json::json!({
        "submitted": true,
        "category": category,
        "message": message,
        "consentedAt": consented_at,
    })
    .to_string())
}

fn sanitize_feedback_category(category: &str) -> Result<String> {
    let category = category.trim();
    if category.is_empty() {
        anyhow::bail!("Feedback category cannot be empty.");
    }
    if category.len() > 64
        || !category.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
    {
        anyhow::bail!("Feedback category must be 64 characters or fewer and contain only letters, numbers, '.', '_', or '-'.");
    }
    Ok(category.to_string())
}

fn sanitize_feedback_message(message: &str) -> Result<String> {
    let message = console::strip_ansi_codes(message).trim().to_string();
    if message.is_empty() {
        anyhow::bail!("Feedback message cannot be empty.");
    }
    if message.len() > MAX_FEEDBACK_MESSAGE_LEN {
        anyhow::bail!("Feedback message must be {MAX_FEEDBACK_MESSAGE_LEN} characters or fewer.");
    }
    Ok(message)
}

type FeedbackAgent = &'static dyn Adapter;

/// Every supported agent, with its executable when it is installed.
fn feedback_agents() -> Vec<(FeedbackAgent, Option<std::path::PathBuf>)> {
    codemod_agents::agents()
        .map(|agent| (agent, agent.installed()))
        .collect()
}

/// Feedback is drafted read-only, in the directory the codemod ran on: only
/// an agent that can be kept read-only may do it.
fn can_draft_feedback(agent: FeedbackAgent) -> bool {
    agent.read_only() != ReadOnly::Unsupported
}

/// The agent that drafts feedback: the requested one, or the first that is
/// installed and can be kept read-only.
fn select_feedback_agent(
    agents: &[(FeedbackAgent, Option<std::path::PathBuf>)],
    requested: Option<&str>,
) -> Result<(FeedbackAgent, std::path::PathBuf)> {
    let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) else {
        return agents
            .iter()
            .filter(|(agent, _)| can_draft_feedback(*agent))
            .find_map(|(agent, path)| path.clone().map(|path| (*agent, path)))
            .ok_or_else(|| anyhow::anyhow!("No supported coding agent was found on PATH."));
    };
    let agent = codemod_agents::find(requested)
        .ok_or_else(|| anyhow::anyhow!("'{requested}' is not a supported coding agent."))?;
    if !can_draft_feedback(agent) {
        anyhow::bail!(
            "{} cannot be kept read-only, so it cannot draft feedback. Choose another agent.",
            agent.label()
        );
    }
    agents
        .iter()
        .find(|(candidate, _)| candidate.id() == agent.id())
        .and_then(|(_, path)| path.clone())
        .map(|path| (agent, path))
        .ok_or_else(|| anyhow::anyhow!("{} was not found on PATH.", agent.label()))
}

fn build_feedback_prompt(report: &ExecutionReport) -> String {
    let largest_files = report
        .diffs
        .iter()
        .take(12)
        .map(|diff| {
            serde_json::json!({
                "extension": std::path::Path::new(&diff.path)
                    .extension()
                    .and_then(std::ffi::OsStr::to_str)
                    .unwrap_or(""),
                "additions": diff.additions,
                "deletions": diff.deletions,
            })
        })
        .collect::<Vec<_>>();
    let summary = serde_json::json!({
        "codemodName": &report.codemod_name,
        "codemodVersion": &report.codemod_version,
        "durationMs": report.duration_ms,
        "dryRun": report.dry_run,
        "targetPath": &report.target_path,
        "stats": &report.stats,
        "changedFileCount": report.diffs.len(),
        "changedFileShapeSample": largest_files,
        "stepCount": report.diff_groups.len(),
    });

    format!(
        r#"You are helping improve Codemod's codemod execution quality.

Create anonymous product feedback about how this codemod performed.

Use the targetPath and sanitized execution summary below to understand the run. You may inspect the targetPath with read-only actions such as listing files, reading files, searching, and checking git status or git diff. Do not edit files, write files, run formatters, run package installs, run tests that mutate state, submit code, include source code, include local paths, include secrets, include auth tokens, identify the user, or include long transcripts.

Return exactly one JSON object and no markdown:
{{"message":"one concise paragraph, 3-5 sentences, under 1200 characters, that summarizes what the codemod changed and highlights shortcomings or risks Codemod should improve. Do not include code snippets, file contents, local paths, user identity, or secrets."}}

Execution context:
{}"#,
        summary
    )
}

/// Ask an agent, read-only, for the feedback draft; returns its answer.
/// The job lasts as long as the agent runs.
async fn run_feedback_agent(
    agent: FeedbackAgent,
    executable: std::path::PathBuf,
    prompt: &str,
    working_dir: &std::path::Path,
    job: FeedbackJob,
) -> Result<String> {
    let prompt = prompt.to_string();
    let cwd = resolve_feedback_agent_working_dir(working_dir);
    tokio::task::spawn_blocking(move || {
        draft_with_agent(agent, executable, &prompt, &cwd, &job.cancel, |_| {})
    })
    .await?
}

/// Like [`run_feedback_agent`], streaming what the agent does to the report
/// UI. The agent is stopped when the UI is no longer listening.
async fn run_feedback_agent_stream(
    agent: FeedbackAgent,
    executable: std::path::PathBuf,
    prompt: &str,
    working_dir: &std::path::Path,
    job: FeedbackJob,
    sender: &mut hyper::body::Sender,
    redactor: &Redactor,
) -> Result<String> {
    let prompt = prompt.to_string();
    let cwd = resolve_feedback_agent_working_dir(working_dir);
    let cancel = Arc::clone(&job.cancel);
    let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
    let draft = tokio::task::spawn_blocking(move || {
        draft_with_agent(agent, executable, &prompt, &cwd, &job.cancel, |event| {
            let _ = events.send(event);
        })
    });
    while let Some(event) = received.recv().await {
        if let Some(event) = feedback_stream_event(agent, &event, redactor) {
            if send_stream_event(sender, event).await.is_err() {
                cancel.store(true, Ordering::SeqCst);
            }
        }
    }
    draft.await?
}

fn draft_with_agent(
    agent: FeedbackAgent,
    executable: std::path::PathBuf,
    prompt: &str,
    cwd: &std::path::Path,
    cancel: &Arc<AtomicBool>,
    mut on_event: impl FnMut(AgentEvent),
) -> Result<String> {
    let outcome = Run {
        adapter: agent,
        executable,
        task: Task {
            prompt,
            system_prompt: None,
            model: None,
            cwd,
            autonomy: Autonomy::ReadOnly,
        },
        cancel: Some(Arc::clone(cancel)),
        timeout: Some(FEEDBACK_AGENT_TIMEOUT),
    }
    .run(&mut on_event)
    .map_err(|error| anyhow::anyhow!("Agent feedback drafting failed: {error}"))?;
    outcome
        .result
        .filter(|result| !result.trim().is_empty())
        .ok_or_else(|| anyhow::anyhow!("{} did not answer.", agent.label()))
}

/// What the report UI shows for one thing the agent did.
fn feedback_stream_event(
    agent: FeedbackAgent,
    event: &AgentEvent,
    redactor: &Redactor,
) -> Option<serde_json::Value> {
    let status = |message: String| {
        let message = redactor.report_text(&message);
        serde_json::json!({ "type": "status", "message": message })
    };
    match event {
        AgentEvent::Started { model, .. } => Some(status(match model {
            Some(model) => format!("{} started ({model}).", agent.label()),
            None => format!("{} started.", agent.label()),
        })),
        AgentEvent::ToolCall { name, .. } => Some(status(format!("Using {name}."))),
        // A delta may be only part of a secret. Wait for complete text or
        // the final answer instead of showing the partial draft.
        AgentEvent::Text { text, delta: false } if !text.trim().is_empty() => {
            Some(serde_json::json!({
                "type": "output",
                "stream": "stdout",
                "text": redactor.report_text(text.trim()),
            }))
        }
        AgentEvent::Warning { message } | AgentEvent::Error { message } => {
            Some(status(message.clone()))
        }
        AgentEvent::Output { stream, line } => Some(serde_json::json!({
            "type": "status",
            "message": format!(
            "[{}] {}",
            match stream {
                Stream::Stdout => "stdout",
                Stream::Stderr => "stderr",
            },
            truncate_feedback_stream_line(&redactor.report_text(line), 240)
        )})),
        _ => None,
    }
}

async fn send_stream_event(
    sender: &mut hyper::body::Sender,
    event: serde_json::Value,
) -> Result<()> {
    let line = format!("{event}\n");
    sender
        .send_data(line.into())
        .await
        .map_err(|error| anyhow::anyhow!("Failed to stream feedback event: {error}"))
}

async fn send_stream_error(
    sender: &mut hyper::body::Sender,
    error: anyhow::Error,
    redactor: &Redactor,
) -> Result<()> {
    send_stream_event(
        sender,
        serde_json::json!({
            "type": "error",
            "error": redactor.report_text(&error.to_string()),
        }),
    )
    .await
}

fn truncate_feedback_stream_line(line: &str, max_chars: usize) -> String {
    let mut truncated = String::new();
    for (index, ch) in line.chars().enumerate() {
        if index >= max_chars {
            truncated.push_str("...");
            return truncated;
        }
        truncated.push(ch);
    }
    truncated
}

fn resolve_feedback_agent_working_dir(working_dir: &std::path::Path) -> std::path::PathBuf {
    if working_dir.as_os_str().is_empty() {
        return std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    }

    if working_dir.is_file() {
        return working_dir
            .parent()
            .map(std::path::Path::to_path_buf)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
    }

    working_dir.to_path_buf()
}

/// The feedback message in an agent's answer: the `message` of the JSON
/// object it was asked for, alone or with text around it, or else the
/// answer as it is.
fn parse_agent_feedback_message(
    answer: &str,
    target_path: Option<&std::path::Path>,
    redactor: &Redactor,
) -> Result<String> {
    let answer = answer.trim();
    let message = [Some(answer), extract_json_object(answer)]
        .into_iter()
        .flatten()
        .find_map(|json| {
            let value: serde_json::Value = serde_json::from_str(json).ok()?;
            Some(value.get("message")?.as_str()?.to_string())
        });
    sanitize_agent_feedback_message(message.as_deref().unwrap_or(answer), target_path, redactor)
}

fn sanitize_agent_feedback_message(
    message: &str,
    target_path: Option<&std::path::Path>,
    redactor: &Redactor,
) -> Result<String> {
    let without_code_blocks = strip_markdown_code_blocks(&console::strip_ansi_codes(message));
    let redacted = redact_feedback_paths(&without_code_blocks, target_path);
    sanitize_feedback_message(&redactor.report_text(&redacted))
}

fn strip_markdown_code_blocks(message: &str) -> String {
    let mut stripped = String::new();
    let mut in_code_block = false;

    for line in message.lines() {
        if line.trim_start().starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }

        if !in_code_block {
            stripped.push_str(line);
            stripped.push('\n');
        }
    }

    stripped
}

fn redact_feedback_paths(message: &str, target_path: Option<&std::path::Path>) -> String {
    let Some(target_path) = target_path else {
        return message.to_string();
    };
    let target = target_path.display().to_string();
    if target.trim().is_empty() {
        return message.to_string();
    }

    message.replace(&target, "[target path]")
}

fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (start <= end).then_some(&text[start..=end])
}

/// Handle login request — triggers OIDC flow from the report server
async fn handle_login() -> Result<String> {
    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;
    let registry_url = config.default_registry.clone();

    let registry_config = config
        .registries
        .get(&registry_url)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Unknown registry: {}",
                butterflow_core::registry::redact_url(&registry_url)
            )
        })?
        .clone();

    let oidc_client = OidcClient::new(registry_url, registry_config)?;
    let auth = oidc_client.login().await?;

    Ok(serde_json::json!({
        "success": true,
        "username": auth.user.username,
    })
    .to_string())
}

/// Serve requests on `listener` until `shutdown` resolves.
fn run_server(
    listener: TcpListener,
    context: Arc<ReportServerContext>,
    shutdown: impl std::future::Future<Output = ()>,
) -> Result<impl std::future::Future<Output = hyper::Result<()>>> {
    listener.set_nonblocking(true)?;
    let make_svc = make_service_fn(move |_conn| {
        let context = context.clone();
        async move { Ok::<_, Infallible>(service_fn(move |req| handle_request(req, context.clone()))) }
    });
    Ok(Server::from_tcp(listener)?
        .serve(make_svc)
        .with_graceful_shutdown(shutdown))
}

/// Serve the execution report on a local HTTP server and open the browser
pub async fn serve_report(report: ExecutionReport, redactor: Arc<Redactor>) -> Result<()> {
    let listener = bind_loopback(REPORT_SERVER_PORTS).ok_or_else(|| {
        anyhow::anyhow!(
            "No available port found in range {}-{}",
            REPORT_SERVER_PORTS.start,
            REPORT_SERVER_PORTS.end
        )
    })?;
    let port = listener.local_addr()?.port();

    let context = Arc::new(ReportServerContext::new(report, redactor, port));
    let server_state = context.state.clone();
    let launch_url = context.auth.launch_url();

    let idle_state = server_state.clone();
    let graceful = run_server(listener, context.clone(), async move {
        loop {
            tokio::time::sleep(REPORT_SERVER_IDLE_CHECK_INTERVAL).await;
            if idle_state.has_active_feedback_jobs() {
                continue;
            }
            if idle_state.idle_for() >= REPORT_SERVER_IDLE_TIMEOUT {
                println!("\nReport server shutting down after 5 minutes of inactivity.");
                break;
            }
        }
    })?;

    // The token stays out of the terminal unless the browser could not be
    // opened, when the full link is the only way in.
    println!("\n📊 Report available at: {}", context.auth.display_url());

    if let Err(e) = open::that(&launch_url) {
        eprintln!("Failed to open browser: {e}. Open {launch_url} manually.");
    }

    tokio::select! {
        result = graceful => {
            if let Err(e) = result {
                eprintln!("Report server error: {e}");
            }
        }
        // Not only Ctrl-C: once a prompt or a run has listened for SIGTERM and
        // SIGHUP, they no longer end the process by themselves.
        _ = crate::workflow_exec::stop_requested() => {
            // A hangup can take stdout away too.
            let _ = writeln!(std::io::stdout(), "\nReport server shutting down.");
        }
    }
    // An agent drafting feedback runs on a blocking thread, which the
    // server's end does not stop.
    server_state.stop_feedback_jobs().await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use butterflow_core::report::{
        ReportDiffGroup, ReportFileDiff, ReportMetricEntry, ReportStats,
    };
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn agent(id: &str, installed: bool) -> (FeedbackAgent, Option<PathBuf>) {
        (
            codemod_agents::find(id).unwrap(),
            installed.then(|| PathBuf::from("/bin/agent")),
        )
    }

    fn sample_report() -> ExecutionReport {
        let mut metrics = HashMap::new();
        metrics.insert(
            "renamedImports".to_string(),
            vec![ReportMetricEntry {
                cardinality: HashMap::new(),
                count: 3,
            }],
        );

        ExecutionReport {
            version: 2,
            id: "report-id".to_string(),
            codemod_name: "@org/private-codemod".to_string(),
            codemod_version: Some("1.0.0".to_string()),
            executed_at: "2026-06-25T00:00:00Z".to_string(),
            duration_ms: 1200.0,
            dry_run: false,
            target_path: "/Users/me/private/project".to_string(),
            cli_version: "0.0.0".to_string(),
            os: "macos".to_string(),
            arch: "aarch64".to_string(),
            stats: ReportStats {
                files_modified: 1,
                files_unmodified: 2,
                files_with_errors: 1,
                total_additions: 4,
                total_deletions: 2,
            },
            metrics,
            diffs: vec![ReportFileDiff {
                path: "src/private/path.ts".to_string(),
                diff_text: Some("secret source code".to_string()),
                additions: 4,
                deletions: 2,
                step_id: Some("step-a".to_string()),
                step_name: Some("Private step".to_string()),
                sensitive: false,
            }],
            diff_groups: vec![ReportDiffGroup {
                step_id: Some("step-a".to_string()),
                step_name: "Private step".to_string(),
                additions: 4,
                deletions: 2,
                diffs: Vec::new(),
            }],
            registry_link_url: None,
            code_included: None,
        }
    }

    #[test]
    fn selects_the_first_installed_agent() {
        let agents = vec![
            agent("claude-code", false),
            agent("codex", true),
            agent("goose", true),
        ];

        let (selected, _) = select_feedback_agent(&agents, None).expect("selected agent");

        assert_eq!(selected.id(), "codex");
    }

    fn selection_error(
        agents: &[(FeedbackAgent, Option<PathBuf>)],
        requested: Option<&str>,
    ) -> String {
        match select_feedback_agent(agents, requested) {
            Ok((agent, _)) => panic!("selected {}", agent.id()),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn requested_agent_must_be_installed() {
        let agents = vec![agent("codex", false), agent("goose", true)];

        let error = selection_error(&agents, Some("codex"));
        assert_eq!(error, "Codex was not found on PATH.");
        let (selected, _) = select_feedback_agent(&agents, Some("Goose")).unwrap();
        assert_eq!(selected.id(), "goose");
        let error = selection_error(&agents, Some("nope"));
        assert!(error.contains("not a supported coding agent"), "{error}");
    }

    #[test]
    fn agents_that_cannot_be_kept_read_only_do_not_draft_feedback() {
        let agents = vec![
            agent("kimi", true),
            agent("amp", true),
            agent("goose", true),
        ];

        let (selected, _) = select_feedback_agent(&agents, None).expect("selected agent");
        assert_eq!(selected.id(), "goose");

        let error = selection_error(&agents, Some("kimi"));
        assert!(
            error.contains("Kimi Code cannot be kept read-only"),
            "{error}"
        );
        let error = selection_error(&[agent("kimi", true)], None);
        assert_eq!(error, "No supported coding agent was found on PATH.");
    }

    #[test]
    fn the_feedback_message_is_read_from_the_agents_answer() {
        let expected = "Changed one file and surfaced missing coverage.";
        for answer in [
            r#"{"message":"Changed one file and surfaced missing coverage."}"#,
            "Here is the feedback:\n{\"message\":\"Changed one file and surfaced missing coverage.\"}\n",
            "Changed one file and surfaced missing coverage.",
        ] {
            let message =
                parse_agent_feedback_message(answer, None, &Redactor::new()).expect("parsed message");
            assert_eq!(message, expected, "{answer}");
        }
    }

    #[test]
    fn feedback_hides_known_secrets_in_drafts_and_stream_events() {
        let redactor = Redactor::new();
        redactor.add("param.api_key", "fixture_feedback_24680");
        let draft = r#"{"message":"It wrote fixture_feedback_24680 to a file."}"#;
        assert_eq!(
            parse_agent_feedback_message(draft, None, &redactor).unwrap(),
            "It wrote [redacted:param.api_key] to a file."
        );
        let agent = agent("claude-code", true).0;
        let complete = AgentEvent::Text {
            text: draft.to_string(),
            delta: false,
        };
        let output = feedback_stream_event(agent, &complete, &redactor).unwrap();
        assert!(!output.to_string().contains("fixture_feedback_24680"));
        let partial = AgentEvent::Text {
            text: "fixture_feed".to_string(),
            delta: true,
        };
        assert!(feedback_stream_event(agent, &partial, &redactor).is_none());
    }

    #[tokio::test]
    async fn a_failed_upload_names_the_registry_without_credentials() {
        // Nothing listens on port 1: the request fails to send.
        let error = post_report(
            "http://bob:hunter2@127.0.0.1:1/base?token=t0ken#frag",
            "access",
            &sample_report(),
        )
        .await
        .unwrap_err();
        let printed = format!("{error:#}");
        assert!(printed.contains("127.0.0.1"), "{printed}");
        for secret in ["hunter2", "t0ken", "frag", "bob"] {
            assert!(!printed.contains(secret), "{secret}: {printed}");
        }
    }

    #[tokio::test]
    async fn shutting_down_stops_feedback_jobs_and_waits_for_them() {
        let state = Arc::new(ReportServerState::new());
        let job = state.start_feedback_job();
        let cancel = Arc::clone(&job.cancel);
        assert!(state.has_active_feedback_jobs());

        // The job ends, as an agent run does, once it sees the flag.
        let running = tokio::task::spawn_blocking(move || {
            while !job.cancel.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        state.stop_feedback_jobs().await;

        assert!(cancel.load(Ordering::SeqCst));
        assert!(!state.has_active_feedback_jobs());
        running.await.unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_canceled_feedback_job_stops_its_agent() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let executable = dir.path().join("codex");
        std::fs::write(&executable, "#!/bin/sh\nsleep 30\n").unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        let cancel = Arc::new(AtomicBool::new(true));

        let started = Instant::now();
        let error = draft_with_agent(
            codemod_agents::find("codex").unwrap(),
            executable,
            "prompt",
            dir.path(),
            &cancel,
            |_| {},
        )
        .unwrap_err();

        assert!(error.to_string().contains("Codex was stopped"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(20));
    }

    #[test]
    fn feedback_prompt_includes_target_path_but_omits_diff_text() {
        let prompt = build_feedback_prompt(&sample_report());

        assert!(prompt.contains("@org/private-codemod"));
        assert!(prompt.contains("/Users/me/private/project"));
        assert!(prompt.contains("read-only actions"));
        assert!(prompt.contains("\"extension\":\"ts\""));
        assert!(!prompt.contains("src/private/path.ts"));
        assert!(!prompt.contains("secret source code"));
        assert!(!prompt.contains("Private step"));
    }

    #[test]
    fn feedback_message_validation_strips_ansi_and_rejects_empty() {
        let message = sanitize_feedback_message("\u{1b}[32mUseful feedback\u{1b}[0m")
            .expect("valid feedback");

        assert_eq!(message, "Useful feedback");
        assert!(sanitize_feedback_message("   ").is_err());
    }

    #[test]
    fn agent_feedback_sanitization_removes_code_blocks_and_redacts_target_path() {
        let message = sanitize_agent_feedback_message(
            "Changed files under /Users/me/private/project.\n```ts\nconst secret = true;\n```\nNeeds better error reporting.",
            Some(std::path::Path::new("/Users/me/private/project")),
            &Redactor::new(),
        )
        .expect("sanitized message");

        assert_eq!(
            message,
            "Changed files under [target path].\nNeeds better error reporting."
        );
        assert!(!message.contains("const secret"));
        assert!(!message.contains("/Users/me/private/project"));
    }

    const PORT: u16 = 4321;
    const API_ROUTES: [(&str, &str, Route); 9] = [
        ("GET", "/api/report", Route::Report),
        ("GET", "/api/auth-status", Route::AuthStatus),
        ("POST", "/api/share", Route::Share),
        ("GET", "/api/feedback/status", Route::FeedbackStatus),
        ("POST", "/api/feedback", Route::Feedback),
        (
            "POST",
            "/api/feedback/agent/stream",
            Route::FeedbackAgentStream,
        ),
        ("POST", "/api/feedback/agent", Route::FeedbackAgent),
        ("POST", "/api/login", Route::Login),
        ("POST", "/api/shutdown", Route::Shutdown),
    ];

    /// A request as the report UI sends it: right Host, the token, and for
    /// a POST its Origin and a JSON content type.
    fn ui_request(
        auth: &ReportServerAuth,
        method: &str,
        path: &str,
    ) -> hyper::http::request::Builder {
        let builder = Request::builder()
            .method(method)
            .uri(path)
            .header(HOST, format!("127.0.0.1:{}", auth.port))
            .header(REPORT_TOKEN_HEADER, auth.token.as_str());
        if method == "POST" {
            builder
                .header(ORIGIN, format!("http://127.0.0.1:{}", auth.port))
                .header(CONTENT_TYPE, "application/json")
        } else {
            builder
        }
    }

    fn status_of(
        result: std::result::Result<Route, Rejection>,
    ) -> std::result::Result<Route, StatusCode> {
        result.map_err(|rejection| rejection.status)
    }

    fn without(builder: hyper::http::request::Builder, name: &str) -> Request<Body> {
        let mut req = builder.body(Body::empty()).unwrap();
        req.headers_mut().remove(name);
        req
    }

    fn with(
        builder: hyper::http::request::Builder,
        name: &'static str,
        value: &str,
    ) -> Request<Body> {
        let mut req = builder.body(Body::empty()).unwrap();
        req.headers_mut().insert(name, value.parse().unwrap());
        req
    }

    #[test]
    fn requests_from_the_report_ui_reach_their_route() {
        let auth = ReportServerAuth::new(PORT);
        let index = Request::get("/")
            .header(HOST, format!("127.0.0.1:{PORT}"))
            .body(Body::empty())
            .unwrap();
        assert_eq!(status_of(authorize(&index, &auth)), Ok(Route::Index));
        for (method, path, route) in API_ROUTES {
            let req = ui_request(&auth, method, path).body(Body::empty()).unwrap();
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Ok(route),
                "{method} {path}"
            );

            // The same page opened as localhost, with a matching Origin.
            let mut req = ui_request(&auth, method, path).body(Body::empty()).unwrap();
            req.headers_mut()
                .insert(HOST, format!("localhost:{PORT}").parse().unwrap());
            if method == "POST" {
                req.headers_mut()
                    .insert(ORIGIN, format!("http://localhost:{PORT}").parse().unwrap());
            }
            req.headers_mut()
                .insert("sec-fetch-site", "same-origin".parse().unwrap());
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Ok(route),
                "localhost {method} {path}"
            );
        }
    }

    #[test]
    fn every_route_needs_this_servers_loopback_host() {
        let auth = ReportServerAuth::new(PORT);
        let wrong_hosts = [
            "127.0.0.1:4322",
            "127.0.0.1",
            "localhost",
            "report.example:4321",
            "127.0.0.1.example:4321",
            "[::1]:4321",
            "0.0.0.0:4321",
            "127.0.0.2:4321",
            "",
        ];
        let routes = [("GET", "/", Route::Index)].into_iter().chain(API_ROUTES);
        for (method, path, _) in routes {
            for host in wrong_hosts {
                let req = with(ui_request(&auth, method, path), "host", host);
                assert_eq!(
                    status_of(authorize(&req, &auth)),
                    Err(StatusCode::MISDIRECTED_REQUEST),
                    "{method} {path} Host {host:?}"
                );
            }
            let req = without(ui_request(&auth, method, path), "host");
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Err(StatusCode::MISDIRECTED_REQUEST)
            );

            let mut req = ui_request(&auth, method, path).body(Body::empty()).unwrap();
            req.headers_mut()
                .append(HOST, "report.example:4321".parse().unwrap());
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Err(StatusCode::MISDIRECTED_REQUEST)
            );

            let req = ui_request(&auth, method, &format!("http://report.example:4321{path}"))
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Err(StatusCode::MISDIRECTED_REQUEST)
            );
        }
    }

    #[test]
    fn every_api_route_needs_the_token() {
        let auth = ReportServerAuth::new(PORT);
        let other = ReportServerAuth::new(PORT);
        for (method, path, _) in API_ROUTES {
            let missing = without(ui_request(&auth, method, path), REPORT_TOKEN_HEADER);
            let shorter = with(
                ui_request(&auth, method, path),
                REPORT_TOKEN_HEADER,
                &auth.token[1..],
            );
            let another_servers = with(
                ui_request(&auth, method, path),
                REPORT_TOKEN_HEADER,
                &other.token,
            );
            let mut repeated = ui_request(&auth, method, path).body(Body::empty()).unwrap();
            repeated
                .headers_mut()
                .append(REPORT_TOKEN_HEADER, other.token.parse().unwrap());
            for req in [missing, shorter, another_servers, repeated] {
                assert_eq!(
                    status_of(authorize(&req, &auth)),
                    Err(StatusCode::UNAUTHORIZED),
                    "{method} {path}"
                );
            }
        }
    }

    #[test]
    fn api_routes_refuse_other_origins_and_cross_site_requests() {
        let auth = ReportServerAuth::new(PORT);
        for (method, path, _) in API_ROUTES {
            for origin in [
                "https://example.com",
                "http://localhost:4321",
                "https://127.0.0.1:4321",
                "http://127.0.0.1:4322",
                "http://127.0.0.1",
                "null",
            ] {
                let req = with(ui_request(&auth, method, path), "origin", origin);
                assert_eq!(
                    status_of(authorize(&req, &auth)),
                    Err(StatusCode::FORBIDDEN),
                    "{method} {path} Origin {origin}"
                );
            }
            for site in ["cross-site", "same-site", "none"] {
                let req = with(ui_request(&auth, method, path), "sec-fetch-site", site);
                assert_eq!(
                    status_of(authorize(&req, &auth)),
                    Err(StatusCode::FORBIDDEN),
                    "{method} {path} Sec-Fetch-Site {site}"
                );
            }
        }
    }

    #[test]
    fn routes_that_act_need_the_ui_origin_and_json() {
        let auth = ReportServerAuth::new(PORT);
        for (method, path, route) in API_ROUTES {
            if !route.changes_state() {
                assert_eq!(method, "GET");
                continue;
            }
            let req = without(ui_request(&auth, method, path), "origin");
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Err(StatusCode::FORBIDDEN),
                "{path}"
            );

            let req = without(ui_request(&auth, method, path), "content-type");
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Err(StatusCode::UNSUPPORTED_MEDIA_TYPE),
                "{path}"
            );
            for content_type in [
                "text/plain",
                "application/x-www-form-urlencoded",
                "multipart/form-data; boundary=x",
                "application/jsonp",
            ] {
                let req = with(
                    ui_request(&auth, method, path),
                    "content-type",
                    content_type,
                );
                assert_eq!(
                    status_of(authorize(&req, &auth)),
                    Err(StatusCode::UNSUPPORTED_MEDIA_TYPE),
                    "{path} {content_type}"
                );
            }
            let req = with(
                ui_request(&auth, method, path),
                "content-type",
                "application/json; charset=utf-8",
            );
            assert_eq!(status_of(authorize(&req, &auth)), Ok(route));
        }
    }

    #[test]
    fn unknown_routes_and_methods_are_not_found() {
        let auth = ReportServerAuth::new(PORT);
        for (method, path) in [
            ("GET", "/api/share"),
            ("POST", "/api/report"),
            ("GET", "/api/shutdown"),
            ("GET", "/index.html"),
            ("DELETE", "/api/report"),
            ("GET", "/api/report/"),
        ] {
            let req = ui_request(&auth, method, path).body(Body::empty()).unwrap();
            assert_eq!(
                status_of(authorize(&req, &auth)),
                Err(StatusCode::NOT_FOUND),
                "{method} {path}"
            );
        }
    }

    #[test]
    fn each_server_gets_its_own_random_token_in_the_url_fragment() {
        let first = ReportServerAuth::new(PORT);
        let second = ReportServerAuth::new(PORT);
        assert_ne!(first.token, second.token);
        assert_eq!(first.token.len(), 43);
        assert!(first
            .token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert_eq!(
            first.launch_url(),
            format!("http://127.0.0.1:{PORT}/#token={}", first.token)
        );
        assert!(!first.display_url().contains(&first.token));
        assert!(first.token_matches(first.token.as_bytes()));
        assert!(!first.token_matches(second.token.as_bytes()));
        assert!(!first.token_matches(b""));
    }

    #[test]
    fn share_url_reads_url_or_share_url() {
        assert_eq!(
            share_url(r#"{"url":"https://a/r/1"}"#).unwrap(),
            "https://a/r/1"
        );
        assert_eq!(
            share_url(r#"{"shareId":"x","shareUrl":"https://a/r/2"}"#).unwrap(),
            "https://a/r/2"
        );
        assert!(share_url(r#"{"url":""}"#).is_err());
        assert!(share_url(r#"{"shareId":"x"}"#).is_err());
        assert!(share_url("<html>").is_err());
    }

    #[test]
    fn shared_report_redacts_what_the_redactor_knows() {
        let mut report = sample_report();
        report.diffs[0].diff_text = Some("+const token = \"tok_value_123456\";\n".to_string());
        let redactor = codemod_workflow::redact::Redactor::with_env([(
            "API_TOKEN".to_string(),
            "tok_value_123456".to_string(),
        )]);
        let options = ShareOptions {
            level: ShareLevel::WithFiles,
            include_code: true,
        };
        let shared = shared_report(&report, &options, &redactor);
        let text = shared.diffs[0].diff_text.as_deref().unwrap();
        assert!(!text.contains("tok_value_123456"), "{text}");
        assert!(text.contains("[redacted:env.API_TOKEN]"), "{text}");
        assert!(serde_json::to_string(&shared)
            .unwrap()
            .contains("\"codeIncluded\":true"));
    }

    #[tokio::test]
    async fn share_requests_need_a_json_body() {
        let parse = |body: &'static str| {
            parse_share_request(Request::post("/api/share").body(Body::from(body)).unwrap())
        };
        let default = parse("{}").await.unwrap();
        assert!(matches!(default.level, ShareLevel::WithFiles));
        assert!(!default.include_code, "code only when asked for");
        assert!(
            parse(r#"{"level":"withFiles","includeCode":true}"#)
                .await
                .unwrap()
                .include_code
        );
        assert!(matches!(
            parse(r#"{"level":"metricsOnly"}"#).await.unwrap().level,
            ShareLevel::MetricsOnly
        ));
        assert!(parse("").await.is_err());
        assert!(parse("level=metricsOnly").await.is_err());
        assert!(parse(r#"{"level":"everything"}"#).await.is_err());

        let large = Body::from(vec![b' '; MAX_REQUEST_BODY_BYTES + 1]);
        assert!(read_body(large).await.is_err());
    }

    /// The real server on a loopback port the OS picks, with a fixture
    /// report. Only requests that are refused, or that read the report, are
    /// sent: nothing here reads credentials or causes effects.
    #[tokio::test]
    async fn the_server_serves_the_report_only_to_the_report_ui() {
        let listener = bind_loopback(0..1).expect("loopback listener");
        let address = listener.local_addr().unwrap();
        assert!(address.ip().is_loopback());
        let port = address.port();
        let context = Arc::new(ReportServerContext::new(
            sample_report(),
            Arc::default(),
            port,
        ));
        let token = context.auth.token.clone();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(
            run_server(listener, context, async {
                let _ = stopped.await;
            })
            .unwrap(),
        );

        let client = hyper::Client::new();
        let send = |method: &str, path: &str, headers: &[(&'static str, String)]| {
            let mut builder = Request::builder()
                .method(method)
                .uri(format!("http://127.0.0.1:{port}{path}"));
            for (name, value) in headers {
                builder = builder.header(*name, value.as_str());
            }
            client.request(builder.body(Body::from("{}")).unwrap())
        };
        let body_of = |response: Response<Body>| async move {
            String::from_utf8(
                hyper::body::to_bytes(response.into_body())
                    .await
                    .unwrap()
                    .to_vec(),
            )
            .unwrap()
        };
        let host = ("host", format!("127.0.0.1:{port}"));
        let origin = ("origin", format!("http://127.0.0.1:{port}"));
        let json = ("content-type", "application/json".to_string());
        let with_token = (REPORT_TOKEN_HEADER, token.clone());

        // The page: no token needed, nothing cached, no referrer, no framing.
        let page = send("GET", "/", std::slice::from_ref(&host)).await.unwrap();
        assert_eq!(page.status(), StatusCode::OK);
        let headers = page.headers().clone();
        assert_eq!(headers["cache-control"], "no-store");
        assert_eq!(headers["referrer-policy"], "no-referrer");
        assert_eq!(headers["x-frame-options"], "DENY");
        assert!(headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("connect-src 'self'"));
        assert!(headers.get("access-control-allow-origin").is_none());
        assert!(!body_of(page).await.contains(&token));

        // The report: with the token only.
        let refused = send("GET", "/api/report", std::slice::from_ref(&host))
            .await
            .unwrap();
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
        assert!(!body_of(refused).await.contains("private-codemod"));
        let report = send("GET", "/api/report", &[host.clone(), with_token.clone()])
            .await
            .unwrap();
        assert_eq!(report.status(), StatusCode::OK);
        assert_eq!(report.headers()["cache-control"], "no-store");
        assert!(report
            .headers()
            .get("access-control-allow-origin")
            .is_none());
        let report = body_of(report).await;
        assert!(report.contains("@org/private-codemod"));
        assert!(!report.contains(&token));

        // Another Host is refused before anything else, even with the token.
        let rebound = send(
            "GET",
            "/api/report",
            &[
                ("host", format!("report.example:{port}")),
                with_token.clone(),
            ],
        )
        .await
        .unwrap();
        assert_eq!(rebound.status(), StatusCode::MISDIRECTED_REQUEST);

        // Routes that act are refused without the token, the Origin or JSON.
        for path in [
            "/api/share",
            "/api/feedback",
            "/api/feedback/agent/stream",
            "/api/feedback/agent",
            "/api/login",
            "/api/shutdown",
        ] {
            let cases = [
                (
                    vec![host.clone(), origin.clone(), json.clone()],
                    StatusCode::UNAUTHORIZED,
                ),
                (
                    vec![host.clone(), with_token.clone(), json.clone()],
                    StatusCode::FORBIDDEN,
                ),
                (
                    vec![
                        host.clone(),
                        with_token.clone(),
                        json.clone(),
                        ("origin", "https://example.com".to_string()),
                    ],
                    StatusCode::FORBIDDEN,
                ),
                (
                    vec![
                        host.clone(),
                        with_token.clone(),
                        origin.clone(),
                        ("content-type", "text/plain".to_string()),
                    ],
                    StatusCode::UNSUPPORTED_MEDIA_TYPE,
                ),
            ];
            for (headers, status) in cases {
                let response = send("POST", path, &headers).await.unwrap();
                assert_eq!(response.status(), status, "{path}");
                assert_eq!(response.headers()["cache-control"], "no-store");
            }
        }

        let _ = stop.send(());
        server.await.unwrap().unwrap();
    }
}
