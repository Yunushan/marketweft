mod support;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use futures_util::{SinkExt, StreamExt};
use marketweft_research_service::{
    proto::{research_client::ResearchClient, CandlePatternQuery},
    research_router, Tokens,
};
use serde_json::{json, Value};
use support::{ResearchProcess, Settings, FORMULA_TOKEN, IO_DEADLINE, SCREEN_TOKEN};
use tokio::time::timeout;
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Error, Message},
};
use tonic::{transport::Endpoint, Code};
use tower::ServiceExt;

const ROUTE: &str = "/v1/candle-patterns";
const HISTORY: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-long-shadow-patterns.csv");
const CALENDAR: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-long-shadow-sessions.csv");
const EARLY: &str = "2025-06-12T14:03:39Z";
const LATE: &str = "2025-06-12T14:03:40Z";

fn query() -> Value {
    json!({
        "calendar_csv": CALENDAR, "history_csv": HISTORY, "selection": "long-shadow",
        "interval_seconds": 60, "known_at": LATE, "limit": 2,
    })
}

fn second(value: &str) -> i64 {
    marketweft_core::parse_exact_utc(value).unwrap()
}

fn router() -> Router {
    research_router(
        "127.0.0.1:4174".parse().unwrap(),
        Tokens::new(Some(FORMULA_TOKEN), Some(SCREEN_TOKEN)).unwrap(),
    )
    .unwrap()
}

async fn rest(router: &Router, token: Option<&str>, query: &Value) -> (StatusCode, Value) {
    let mut request = Request::post(ROUTE)
        .header("host", "127.0.0.1:4174")
        .header("content-type", "application/json");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = router
        .clone()
        .oneshot(request.body(Body::from(query.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn rest_preserves_exact_session_close_context_and_rewind() {
    let app = router();
    assert_eq!(rest(&app, None, &query()).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        rest(&app, Some(SCREEN_TOKEN), &query()).await.0,
        StatusCode::FORBIDDEN
    );
    let formula = Some(FORMULA_TOKEN);
    let mut early_query = query();
    early_query["known_at"] = json!(EARLY);
    let (status, early) = rest(&app, formula, &early_query).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(early["total_hits"], 3);
    assert_eq!(early["hits"][0]["kind"], "hammer");
    assert_eq!(early["hits"][1]["kind"], "hanging-man");

    let (_, late) = rest(&app, formula, &query()).await;
    assert_eq!(late["total_hits"], 4);
    assert_eq!(late["hits"], early["hits"]);
    assert_eq!(late["next_offset"], 2);
    let mut resume = query();
    resume["offset"] = late["next_offset"].clone();
    let (_, final_page) = rest(&app, formula, &resume).await;
    assert_eq!(final_page["total_hits"], 4);
    assert!(final_page["next_offset"].is_null());
    assert_eq!(final_page["hits"][0]["kind"], "inverted-hammer");
    assert_eq!(
        final_page["hits"][1],
        json!({
            "kind": "shooting-star", "bar_index": 15, "context_start_index": 12,
            "opened_at": second("2025-06-12T14:03:00Z"), "context_start_at": second("2025-06-12T14:00:00Z"),
            "observed_at": second(LATE),
        })
    );
    assert_eq!(rest(&app, formula, &early_query).await.1, early);
    early_query["offset"] = early["next_offset"].clone();
    let (_, early_tail) = rest(&app, formula, &early_query).await;
    assert_eq!(early_tail["hits"], json!([final_page["hits"][0]]));
    assert_eq!(early_tail["total_hits"], 3);

    early_query["known_at"] = json!("1970-01-01T00:00:00Z");
    let (_, empty) = rest(&app, formula, &early_query).await;
    assert_eq!(empty["hits"], json!([]));
    assert_eq!(empty["total_hits"], 0);
    assert!(empty["next_offset"].is_null());
    for (field, value, status) in [
        (
            "known_at",
            json!("2025-02-29T14:00:00Z"),
            StatusCode::BAD_REQUEST,
        ),
        ("limit", Value::Null, StatusCode::BAD_REQUEST),
        ("offset", json!(300001), StatusCode::BAD_REQUEST),
        (
            "interval_seconds",
            json!(0),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "selection",
            json!("unknown"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let mut invalid = query();
        invalid[field] = value;
        assert_eq!(rest(&app, formula, &invalid).await.0, status);
    }
}

#[tokio::test]
async fn websocket_resume_and_grpc_match_rest_pages() {
    let server = ResearchProcess::start(Settings::default());
    let url = format!(
        "{}{ROUTE}/stream",
        server.origin.replace("http://", "ws://")
    );
    let request = |token: &str| {
        let mut request = url.as_str().into_client_request().unwrap();
        request
            .headers_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        request
    };
    assert!(matches!(connect_async(request(SCREEN_TOKEN)).await,
        Err(Error::Http(response)) if response.status() == StatusCode::FORBIDDEN));
    let app = router();
    let mut settings = query();
    let (_, first) = rest(&app, Some(FORMULA_TOKEN), &settings).await;
    let (mut stream, _) = connect_async(request(FORMULA_TOKEN)).await.unwrap();
    stream
        .send(Message::Text(settings.to_string().into()))
        .await
        .unwrap();
    let frame = timeout(IO_DEADLINE, stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(frame.to_text().unwrap()).unwrap(),
        json!({"type": "page", "page": first})
    );
    drop(stream);
    settings["offset"] = first["next_offset"].clone();
    let (_, tail) = rest(&app, Some(FORMULA_TOKEN), &settings).await;
    let (mut resumed, _) = connect_async(request(FORMULA_TOKEN)).await.unwrap();
    resumed
        .send(Message::Text(settings.to_string().into()))
        .await
        .unwrap();
    let frame = timeout(IO_DEADLINE, resumed.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(frame.to_text().unwrap()).unwrap(),
        json!({"type": "page", "page": tail})
    );
    assert!(matches!(
        timeout(IO_DEADLINE, resumed.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
        Message::Close(_)
    ));

    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut client = ResearchClient::new(channel);
    let settings: CandlePatternQuery = serde_json::from_value(settings).unwrap();
    let authorize = |token: &str| {
        let mut query = tonic::Request::new(settings.clone());
        query
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        query
    };
    assert_eq!(
        client
            .scan_candle_patterns(settings.clone())
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .scan_candle_patterns(authorize(SCREEN_TOKEN))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .scan_candle_patterns(authorize(FORMULA_TOKEN))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), tail);
}
