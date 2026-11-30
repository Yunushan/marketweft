mod support;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use futures_util::{SinkExt, StreamExt};
use marketweft_research_service::{
    proto::{research_client::ResearchClient, SessionWeekdayReturnsQuery},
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

const ROUTE: &str = "/v1/session-weekday-returns";
const CALENDAR: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-weekday-sessions.csv");
const BARS: &str = include_str!("../../../crates/core/tests/fixtures/synthetic-weekday-bars.csv");

fn query() -> Value {
    json!({
        "calendar_csv": CALENDAR, "bars_csv": BARS, "interval_seconds": 60,
        "known_at": "2025-03-23T23:56:30Z", "offset": 5, "limit": 1,
    })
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
async fn rest_preserves_full_weekday_counts_and_only_completed_source_rows() {
    let app = router();
    assert_eq!(
        rest(&app, None, &json!({})).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        rest(&app, Some(FORMULA_TOKEN), &json!({})).await.0,
        StatusCode::FORBIDDEN
    );
    let token = Some(SCREEN_TOKEN);
    let mut settings = query();
    settings["offset"] = json!(0);
    settings["limit"] = json!(10);
    settings["known_at"] = json!("2025-03-07T14:31:29Z");
    let (status, empty) = rest(&app, token, &settings).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["total_rows"], 0);
    assert_eq!(empty["rows"], json!([]));
    assert_eq!(empty["weekdays"][0]["pending"], 3);
    assert_eq!(empty["weekdays"][4]["pending"], 2);
    assert!(empty["weekdays"][0]["distribution"].is_null());

    settings["known_at"] = json!("2025-03-10T13:31:29Z");
    let (_, early) = rest(&app, token, &settings).await;
    assert_eq!(early["total_rows"], 1);
    assert_eq!(early["rows"][0]["current"]["ticks"], "100000000");
    assert_eq!(early["weekdays"][0]["observed"], 0);
    assert_eq!(early["weekdays"][0]["pending"], 3);

    settings["known_at"] = json!("2025-03-10T13:31:30Z");
    let (_, exact) = rest(&app, token, &settings).await;
    assert_eq!(exact["total_rows"], 2);
    assert_eq!(exact["rows"][1]["early_close"], true);
    assert_eq!(exact["rows"][1]["prior"], exact["rows"][0]["current"]);
    assert_eq!(exact["rows"][1]["percent"], "30000000");
    assert_eq!(exact["weekdays"][0]["pending"], 2);

    settings["known_at"] = query()["known_at"].clone();
    let (_, full) = rest(&app, token, &settings).await;
    assert_eq!(full["total_rows"], 7);
    assert!(full["rows"][2]["current"].is_null());
    assert!(full["rows"][3]["prior"].is_null());
    assert!(full["rows"][3]["percent"].is_null());
    assert_eq!(full["rows"][4]["percent"], "-10000000");
    assert_eq!(full["rows"][5]["percent"], "0");
    assert_eq!(full["rows"][6]["weekday"], 1);
    let epoch = marketweft_core::parse_exact_utc("2025-03-24T00:00:00Z").unwrap();
    assert_eq!(full["rows"][6]["trading_date"], epoch);
    assert_eq!(full["rows"][6]["percent"], "25000000");
    assert_eq!(
        full["weekdays"][0],
        json!({
            "weekday": 1, "observed": 3, "unavailable": 0, "pending": 0,
            "positive": 2, "negative": 0, "unchanged": 1,
            "distribution": {
                "minimum": "0", "lower_quartile": "12500000", "median": "25000000",
                "upper_quartile": "27500000", "maximum": "30000000",
            },
        })
    );
    assert_eq!(full["weekdays"].as_array().unwrap().len(), 7);
    settings["known_at"] = json!("2025-03-10T13:31:29Z");
    assert_eq!(rest(&app, token, &settings).await.1, early);

    for (field, value, status) in [
        ("known_at", json!("2025-03-10"), StatusCode::BAD_REQUEST),
        ("limit", Value::Null, StatusCode::BAD_REQUEST),
        ("limit", json!(1001), StatusCode::BAD_REQUEST),
        ("offset", json!(10001), StatusCode::BAD_REQUEST),
        ("lookback_sessions", json!(1), StatusCode::BAD_REQUEST),
        (
            "interval_seconds",
            json!(0),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let mut invalid = query();
        invalid[field] = value;
        assert_eq!(rest(&app, token, &invalid).await.0, status);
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
    assert!(matches!(connect_async(request(FORMULA_TOKEN)).await,
        Err(Error::Http(response)) if response.status() == StatusCode::FORBIDDEN));
    let app = router();
    let mut settings = query();
    let (_, first) = rest(&app, Some(SCREEN_TOKEN), &settings).await;
    let (mut stream, _) = connect_async(request(SCREEN_TOKEN)).await.unwrap();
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
    let (_, tail) = rest(&app, Some(SCREEN_TOKEN), &settings).await;
    assert_eq!(settings["offset"], 6);
    assert_eq!(first["weekdays"], tail["weekdays"]);
    assert_eq!(first["rows"][0]["percent"], "0");
    assert_eq!(tail["rows"][0]["percent"], "25000000");
    let (mut resumed, _) = connect_async(request(SCREEN_TOKEN)).await.unwrap();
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
    let settings: SessionWeekdayReturnsQuery = serde_json::from_value(settings).unwrap();
    let authorize = |token: &str| {
        let mut query = tonic::Request::new(settings.clone());
        query
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        query
    };
    assert_eq!(
        client
            .get_session_weekday_returns(settings.clone())
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .get_session_weekday_returns(authorize(FORMULA_TOKEN))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .get_session_weekday_returns(authorize(SCREEN_TOKEN))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), tail);
}
