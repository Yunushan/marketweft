mod support;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use futures_util::{SinkExt, StreamExt};
use marketweft_research_service::{
    proto::{research_client::ResearchClient, ReturnDistributionQuery},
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

const ROUTE: &str = "/v1/return-distribution";
const HISTORY: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-return-distribution.csv");
const EARLY: &str = "2025-06-05T14:04:00Z";
const LATE: &str = "2025-06-05T14:12:00Z";

fn query() -> Value {
    json!({
        "history_csv": HISTORY, "known_through": LATE, "width_basis_points": 100, "limit": 3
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
async fn rest_keeps_coverage_and_exact_bounds_across_pages_and_rewind() {
    let app = router();
    assert_eq!(rest(&app, None, &query()).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        rest(&app, Some(SCREEN_TOKEN), &query()).await.0,
        StatusCode::FORBIDDEN
    );
    let formula = Some(FORMULA_TOKEN);
    let mut query_at = query();
    query_at["known_through"] = json!(EARLY);
    let (status, early) = rest(&app, formula, &query_at).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(early["pairs"], 4);
    assert_eq!(early["unavailable"], 0);
    assert_eq!(early["unchanged"], 1);
    assert_eq!(early["total_bins"], 3);
    assert_eq!(
        early["bins"][2],
        json!({
            "lower": "1000000", "upper": "2000000", "count": 2,
            "first_at": 1749132180, "last_at": 1749132240
        })
    );
    assert!(early["next_offset"].is_null());

    let (_, late) = rest(&app, formula, &query()).await;
    assert_eq!(late["pairs"], 8);
    assert_eq!(late["unavailable"], 2);
    assert_eq!(late["unchanged"], 1);
    assert_eq!(late["total_bins"], 5);
    assert_eq!(late["bins"][0]["lower"], "-4000000");
    assert_eq!(late["bins"][1]["upper"], "0");
    assert_eq!(late["next_offset"], 3);
    let mut tail_query = query();
    tail_query["offset"] = late["next_offset"].clone();
    let (_, tail) = rest(&app, formula, &tail_query).await;
    assert_eq!(tail["pairs"], 8);
    assert_eq!(tail["unavailable"], 2);
    assert_eq!(tail["unchanged"], 1);
    assert_eq!(tail["bins"][1]["lower"], "2000000");
    assert!(tail["next_offset"].is_null());
    assert_eq!(rest(&app, formula, &query_at).await.1, early);

    query_at["known_through"] = json!("1970-01-01T00:00:00Z");
    let (_, empty) = rest(&app, formula, &query_at).await;
    assert_eq!(empty["bins"], json!([]));
    assert_eq!(empty["pairs"], 0);
    assert!(empty["next_offset"].is_null());

    for (field, value, status) in [
        (
            "known_through",
            json!("2025-02-29T14:04:00Z"),
            StatusCode::BAD_REQUEST,
        ),
        ("limit", Value::Null, StatusCode::BAD_REQUEST),
        (
            "width_basis_points",
            json!(10001),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let mut invalid = query();
        invalid[field] = value;
        assert_eq!(rest(&app, formula, &invalid).await.0, status);
    }
}

#[tokio::test]
async fn rest_preserves_bounds_wider_than_signed_64_bit() {
    let mut settings = query();
    settings["width_basis_points"] = json!(1);
    settings["history_csv"] = json!(concat!(
        "time,open,high,low,close,volume\n",
        "1970-01-01T00:00:01Z,0.000001,0.000001,0.000001,0.000001,1\n",
        "1970-01-01T00:00:02Z,2000000000,2000000000,2000000000,2000000000,1\n",
        "1970-01-01T00:00:03Z,1999999999.999999,1999999999.999999,1999999999.999999,1999999999.999999,1\n",
    ));
    let (status, page) = rest(&router(), Some(FORMULA_TOKEN), &settings).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["bins"][0]["lower"], "-10000");
    assert_eq!(page["bins"][1]["lower"], "199999999999999900000000");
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
    let settings: ReturnDistributionQuery = serde_json::from_value(settings).unwrap();
    let authorize = |token: &str| {
        let mut query = tonic::Request::new(settings.clone());
        query
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        query
    };
    assert_eq!(
        client
            .get_return_distribution(settings.clone())
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .get_return_distribution(authorize(SCREEN_TOKEN))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .get_return_distribution(authorize(FORMULA_TOKEN))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), tail);
}
