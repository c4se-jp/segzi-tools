use std::{
    collections::VecDeque,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    body::to_bytes,
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, ContentBlock, Implementation, ProtocolVersion, ServerCapabilities,
        ServerConfig,
    },
    tool, tool_handler, tool_router,
    transport::{
        StreamableHttpServerConfig,
        streamable_http_server::{StreamableHttpService, session::local::LocalSessionManager},
    },
};
use schemars::JsonSchema;
use segzify::{Converter, Report};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;
use tower_http::services::{ServeDir, ServeFile};

const MAX_BODY_BYTES: usize = 128 * 1024;
const MAX_TEXT_CHARACTERS: usize = 10_000;
const REQUESTS_PER_MINUTE: usize = 120;
const RATE_WINDOW: Duration = Duration::from_secs(60);
const CONVERSION_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub struct AppState {
    converter: Arc<Converter>,
    rate_limiter: Arc<RateLimiter>,
}

impl AppState {
    pub fn new(converter: Arc<Converter>) -> Self {
        Self {
            converter,
            rate_limiter: Arc::new(RateLimiter::default()),
        }
    }
}

#[derive(Default)]
struct RateLimiter {
    requests: Mutex<VecDeque<Instant>>,
}

impl RateLimiter {
    fn allow_request(&self) -> bool {
        let now = Instant::now();
        let mut requests = self
            .requests
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        while requests
            .front()
            .is_some_and(|request| now.duration_since(*request) >= RATE_WINDOW)
        {
            requests.pop_front();
        }
        if requests.len() >= REQUESTS_PER_MINUTE {
            return false;
        }
        requests.push_back(now);
        true
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConvertRequest {
    #[schemars(length(max = 10_000))]
    text: String,
}

#[derive(Debug, Serialize)]
struct ConvertResponse {
    result: String,
    report: Report,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: &'static str,
}

pub fn app(state: AppState, static_dir: impl AsRef<Path>) -> Router {
    let mcp = mcp_service(state.clone());
    let static_dir = static_dir.as_ref();
    Router::new()
        .route("/healthz", get(health))
        .route("/readyz", get(ready))
        .route("/api/convert", post(convert).with_state(state))
        .route_service("/mcp", mcp)
        .fallback_service(
            ServeDir::new(static_dir).fallback(ServeFile::new(static_dir.join("index.html"))),
        )
}

async fn health() -> &'static str {
    "ok"
}

async fn ready() -> &'static str {
    "ok"
}

async fn convert(State(state): State<AppState>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    if !has_json_content_type(&parts.headers) {
        return error_response(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Content-Type must be application/json",
        );
    }
    if parts
        .headers
        .get(axum::http::header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<usize>().ok())
        .is_some_and(|length| length > MAX_BODY_BYTES)
    {
        return error_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            "request body exceeds 128 KiB",
        );
    }
    let bytes = match to_bytes(body, MAX_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return error_response(
                StatusCode::PAYLOAD_TOO_LARGE,
                "request body exceeds 128 KiB",
            );
        }
    };
    let input: ConvertRequest = match serde_json::from_slice(&bytes) {
        Ok(input) => input,
        Err(_) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                "request body must be valid JSON with a text field",
            );
        }
    };
    if !state.rate_limiter.allow_request() {
        return error_response(StatusCode::TOO_MANY_REQUESTS, "request rate limit exceeded");
    }
    if input.text.chars().count() > MAX_TEXT_CHARACTERS {
        return error_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            "text exceeds 10,000 characters",
        );
    }

    let converter = state.converter.clone();
    let text = input.text;
    match tokio::time::timeout(
        CONVERSION_TIMEOUT,
        tokio::task::spawn_blocking(move || convert_text(&converter, &text)),
    )
    .await
    {
        Ok(Ok(response)) => (StatusCode::OK, Json(response)).into_response(),
        Ok(Err(error)) => {
            tracing::error!(%error, "conversion worker failed");
            error_response(StatusCode::INTERNAL_SERVER_ERROR, "conversion failed")
        }
        Err(_) => error_response(StatusCode::GATEWAY_TIMEOUT, "conversion timed out"),
    }
}

fn has_json_content_type(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case("application/json"))
}

fn error_response(status: StatusCode, error: &'static str) -> Response {
    (status, Json(ErrorResponse { error })).into_response()
}

fn convert_text(converter: &Converter, text: &str) -> ConvertResponse {
    let (result, report) = converter.convert(text);
    ConvertResponse { result, report }
}

fn mcp_service(state: AppState) -> StreamableHttpService<McpServer, LocalSessionManager> {
    let cancellation_token = CancellationToken::new();
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_allowed_hosts(std::iter::empty::<String>())
        .with_sse_keep_alive(None)
        .with_max_request_body_bytes(MAX_BODY_BYTES)
        .with_cancellation_token(cancellation_token);
    StreamableHttpService::new(
        move || Ok(McpServer::new(state.clone())),
        Arc::new(LocalSessionManager::default()),
        config,
    )
}

#[derive(Clone)]
struct McpServer {
    state: AppState,
    tool_router: ToolRouter<Self>,
}

impl McpServer {
    fn new(state: AppState) -> Self {
        Self {
            state,
            tool_router: Self::tool_router(),
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConvertToolInput {
    #[schemars(length(max = 10_000))]
    text: String,
}

#[tool_router(router = tool_router)]
impl McpServer {
    #[tool(
        name = "convert_japanese_orthography",
        description = "Convert Japanese text to seiji and historical kana spelling."
    )]
    async fn convert_japanese_orthography(
        &self,
        Parameters(input): Parameters<ConvertToolInput>,
    ) -> CallToolResult {
        if input.text.chars().count() > MAX_TEXT_CHARACTERS {
            return CallToolResult::error(vec![ContentBlock::text(
                "text exceeds 10,000 characters",
            )]);
        }
        if !self.state.rate_limiter.allow_request() {
            return CallToolResult::error(vec![ContentBlock::text("request rate limit exceeded")]);
        }
        let converter = self.state.converter.clone();
        let text = input.text;
        let converted = match tokio::time::timeout(
            CONVERSION_TIMEOUT,
            tokio::task::spawn_blocking(move || convert_text(&converter, &text)),
        )
        .await
        {
            Ok(Ok(converted)) => converted,
            Ok(Err(error)) => {
                tracing::error!(%error, "MCP conversion worker failed");
                return CallToolResult::error(vec![ContentBlock::text("conversion failed")]);
            }
            Err(_) => {
                return CallToolResult::error(vec![ContentBlock::text("conversion timed out")]);
            }
        };
        match serde_json::to_string(&converted) {
            Ok(json) => CallToolResult::success(vec![ContentBlock::text(json)]),
            Err(error) => {
                tracing::error!(%error, "failed to serialize MCP conversion response");
                CallToolResult::error(vec![ContentBlock::text("conversion response unavailable")])
            }
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2025_11_25)
            .with_server_info(Implementation::new("segzify", env!("CARGO_PKG_VERSION")))
    }

    fn supported_protocol_versions(&self) -> std::borrow::Cow<'static, [ProtocolVersion]> {
        std::borrow::Cow::Borrowed(&[ProtocolVersion::V_2025_11_25])
    }
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use axum::{body::Body, http::Request as HttpRequest};
    use segzify::Converter;
    use tower::ServiceExt;

    use super::*;

    fn test_app() -> Router {
        app(
            AppState::new(Arc::new(
                Converter::embedded().expect("converter initializes"),
            )),
            "/missing-static-directory",
        )
    }

    #[tokio::test]
    async fn converts_through_http_api() {
        let test_executable = std::env::current_exe().expect("test executable path");
        let executable_dir = test_executable
            .parent()
            .and_then(std::path::Path::parent)
            .expect("debug or release directory");
        let cli_path = executable_dir.join(format!("segzify{}", std::env::consts::EXE_SUFFIX));
        let mut cli = Command::new(cli_path)
            .args(["--report", "none"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("CLI executable exists beside workspace test binaries");
        use std::io::Write;
        cli.stdin
            .take()
            .expect("CLI stdin")
            .write_all("国語を学ぶ".as_bytes())
            .expect("write CLI input");
        let cli = cli.wait_with_output().expect("CLI process completes");
        assert!(
            cli.status.success(),
            "{}",
            String::from_utf8_lossy(&cli.stderr)
        );
        let cli_output = String::from_utf8(cli.stdout)
            .expect("CLI output is UTF-8")
            .trim_end()
            .to_owned();

        let response = test_app()
            .oneshot(
                HttpRequest::post("/api/convert")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"text":"国語を学ぶ"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
            .await
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["result"], cli_output);
        assert_eq!(value["result"], "國語を學ぶ");
        assert!(value["report"].is_object());
    }

    #[tokio::test]
    async fn serves_mcp_initialize_tool_list_and_call() {
        let app = test_app();
        let initialize = app
            .clone()
            .oneshot(
                HttpRequest::post("/mcp")
                    .header(CONTENT_TYPE, "application/json")
                    .header("accept", "application/json, text/event-stream")
                    .header(axum::http::header::HOST, "localhost")
                    .body(Body::from(
                        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = initialize.status();
        let body = to_bytes(initialize.into_body(), MAX_BODY_BYTES)
            .await
            .unwrap();
        assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["result"]["protocolVersion"], "2025-11-25");

        let tools = mcp_post(
            app.clone(),
            serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}),
        )
        .await;
        assert!(
            tools["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|tool| tool["name"] == "convert_japanese_orthography")
        );

        let call = mcp_post(
            app,
            serde_json::json!({
                "jsonrpc":"2.0",
                "id":3,
                "method":"tools/call",
                "params":{"name":"convert_japanese_orthography","arguments":{"text":"国語を学ぶ"}}
            }),
        )
        .await;
        assert_ne!(call["result"]["isError"], true);
        assert!(
            call["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("國語を學ぶ")
        );
    }

    async fn mcp_post(app: Router, body: serde_json::Value) -> serde_json::Value {
        let response = app
            .oneshot(
                HttpRequest::post("/mcp")
                    .header(CONTENT_TYPE, "application/json")
                    .header("accept", "application/json, text/event-stream")
                    .header("mcp-protocol-version", "2025-11-25")
                    .header(axum::http::header::HOST, "localhost")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
            .await
            .unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    #[tokio::test]
    async fn reports_invalid_json_and_media_type() {
        let app = test_app();
        let invalid_json = app
            .clone()
            .oneshot(
                HttpRequest::post("/api/convert")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from("{"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(invalid_json.status(), StatusCode::BAD_REQUEST);

        let wrong_type = app
            .oneshot(
                HttpRequest::post("/api/convert")
                    .header(CONTENT_TYPE, "text/plain")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(wrong_type.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn rejects_oversized_text() {
        let text = "あ".repeat(MAX_TEXT_CHARACTERS + 1);
        let response = test_app()
            .oneshot(
                HttpRequest::post("/api/convert")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::json!({ "text": text }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[test]
    fn limits_requests_in_a_sliding_minute() {
        let limiter = RateLimiter::default();
        for _ in 0..REQUESTS_PER_MINUTE {
            assert!(limiter.allow_request());
        }
        assert!(!limiter.allow_request());
    }
}
