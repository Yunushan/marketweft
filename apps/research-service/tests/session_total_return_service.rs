mod support;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use futures_util::{SinkExt, StreamExt};
use marketweft_research_service::{
    proto::{research_client::ResearchClient, SessionTotalReturnsQuery},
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

const ROUTE: &str = "/v1/session-total-returns";
const NET_ROUTE: &str = "/v1/session-net-total-returns";
const CALENDAR: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-sessions.csv");
const BARS: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-bars.csv");

const SPLITS: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-splits.csv");
const DIVIDENDS: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-dividends.csv");
const NET_DIVIDENDS: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-session-net-total-return-dividends.csv"
);

fn query() -> Value {
    json!({
        "calendar_csv": CALENDAR, "bars_csv": BARS, "interval_seconds": 60,
        "instrument": "DEMO:TOTAL", "currency": "USD", "splits_csv": SPLITS,
        "dividends_csv": DIVIDENDS, "known_at": "2025-06-09T14:02:00Z", "offset": 2, "limit": 2,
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
    rest_route(router, ROUTE, token, query).await
}

async fn rest_route(
    router: &Router,
    path: &str,
    token: Option<&str>,
    query: &Value,
) -> (StatusCode, Value) {
    let mut request = Request::post(path)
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
async fn net_return_scope_replay_and_resumed_transport_pages_agree() {
    let app = router();
    let first_cutoff = "2025-06-03T14:01:30Z";
    let mut settings = query();
    settings["offset"] = json!(0);
    settings["dividends_csv"] = json!(NET_DIVIDENDS);
    settings["known_at"] = json!(first_cutoff);
    assert_eq!(
        rest_route(&app, NET_ROUTE, Some(FORMULA_TOKEN), &settings)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let access = Some(SCREEN_TOKEN);
    let (status, original) = rest_route(&app, NET_ROUTE, access, &settings).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(original["rows"][1]["status"], "missing-withholding");
    assert_eq!(original["rows"][1]["current"]["ticks"], "49000000");
    assert!(original["rows"][1]["cash_ticks"].is_null());
    assert!(original["rows"][1]["index_ticks"].is_null());
    settings["known_at"] = json!("2025-06-05T14:00:15Z");
    let (_, full_withholding) = rest_route(&app, NET_ROUTE, access, &settings).await;
    assert_eq!(full_withholding["rows"][1]["cash_ticks"], "0");
    assert_eq!(full_withholding["rows"][1]["percent"], "-2000000");
    settings["known_at"] = query()["known_at"].clone();
    let (_, first) = rest_route(&app, NET_ROUTE, access, &settings).await;
    assert_eq!(first["rows"][1]["index_ticks"], "100500000");
    let mut rewind = settings.clone();
    rewind["known_at"] = json!(first_cutoff);
    assert_eq!(
        rest_route(&app, NET_ROUTE, access, &rewind).await.1,
        original
    );

    let server = ResearchProcess::start(Settings::default());
    let url = format!(
        "{}{NET_ROUTE}/stream",
        server.origin.replace("http://", "ws://")
    );
    for expected in [first, {
        let mut continuation = settings.clone();
        continuation["offset"] = json!(2);
        rest_route(&app, NET_ROUTE, access, &continuation).await.1
    }] {
        let mut request = url.as_str().into_client_request().unwrap();
        request.headers_mut().insert(
            "authorization",
            format!("Bearer {SCREEN_TOKEN}").parse().unwrap(),
        );
        let (mut stream, _) = connect_async(request).await.unwrap();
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
            json!({"type": "page", "page": expected})
        );
        if settings["offset"] == 0 {
            settings["offset"] = expected["next_offset"].clone();
        } else {
            assert_eq!(expected["rows"][0]["index_ticks"], "112806122");
            assert_eq!(expected["rows"][1]["status"], "missing-close");
            let channel = Endpoint::from_shared(server.origin.clone())
                .unwrap()
                .connect_timeout(IO_DEADLINE)
                .timeout(IO_DEADLINE)
                .connect()
                .await
                .unwrap();
            let mut client = ResearchClient::new(channel);
            let typed: SessionTotalReturnsQuery = serde_json::from_value(settings.clone()).unwrap();
            assert_eq!(
                client
                    .get_session_net_total_returns(typed.clone())
                    .await
                    .unwrap_err()
                    .code(),
                Code::Unauthenticated
            );
            let mut authorized = tonic::Request::new(typed);
            authorized.metadata_mut().insert(
                "authorization",
                format!("Bearer {SCREEN_TOKEN}").parse().unwrap(),
            );
            let result = client
                .get_session_net_total_returns(authorized)
                .await
                .unwrap()
                .into_inner();
            assert_eq!(serde_json::to_value(result).unwrap(), expected);
        }
    }
}

#[tokio::test]
async fn rest_preserves_known_split_basis_cash_and_a_continuous_index() {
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
    settings["known_at"] = json!("2025-06-02T14:01:59Z");
    let (status, empty) = rest(&app, token, &settings).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["total_rows"], 0);
    assert_eq!(empty["rows"], json!([]));

    settings["known_at"] = json!("2025-06-03T14:01:29Z");
    let (_, early) = rest(&app, token, &settings).await;
    assert_eq!(early["total_rows"], 1);
    assert_eq!(early["rows"][0]["index_ticks"], "100000000");

    settings["known_at"] = json!("2025-06-03T14:01:30Z");
    let (_, original) = rest(&app, token, &settings).await;
    assert_eq!(original["total_rows"], 2);
    let row = &original["rows"][1];
    assert_eq!(row["prior"], early["rows"][0]["current"]);
    assert_eq!(row["current"]["ticks"], "49000000");
    assert_eq!(row["split_numerator"], "2");
    assert_eq!(row["cash_ticks"], "3000000");
    assert_eq!(row["percent"], "1000000");
    assert_eq!(row["index_ticks"], "101000000");

    settings["known_at"] = json!("2025-06-04T14:00:15Z");
    let (_, revised) = rest(&app, token, &settings).await;
    let row = &revised["rows"][1];
    assert_eq!(row["cash_ticks"], "3500000");
    assert_eq!(row["percent"], "1500000");
    assert_eq!(row["index_ticks"], "101500000");
    assert_eq!(
        row["dividend_report_at"],
        marketweft_core::parse_exact_utc("2025-06-04T14:00:15Z").unwrap()
    );

    settings["known_at"] = query()["known_at"].clone();
    let (_, full) = rest(&app, token, &settings).await;
    assert_eq!(full["rows"][2]["index_ticks"], "113928571");
    assert_eq!(full["rows"][3]["status"], "missing-close");
    assert_eq!(full["rows"][4]["status"], "missing-prior");
    assert_eq!(full["rows"][5]["percent"], "5000000");
    assert!(full["rows"][5]["index_ticks"].is_null());

    settings["currency"] = json!("EUR");
    let (_, foreign) = rest(&app, token, &settings).await;
    assert_eq!(foreign["rows"][1]["status"], "currency-mismatch");
    assert!(foreign["rows"][1]["cash_ticks"].is_null());
    settings["currency"] = json!("USD");
    settings["known_at"] = original["known_at"].clone();
    assert_eq!(rest(&app, token, &settings).await.1, original);

    for (field, value, status) in [
        ("known_at", json!("2025-06-03"), StatusCode::BAD_REQUEST),
        ("instrument", json!("demo:TOTAL"), StatusCode::BAD_REQUEST),
        ("limit", Value::Null, StatusCode::BAD_REQUEST),
        ("limit", json!(1001), StatusCode::BAD_REQUEST),
        ("offset", json!(10001), StatusCode::BAD_REQUEST),
        ("splits_csv", Value::Null, StatusCode::BAD_REQUEST),
        (
            "calendar_path",
            json!("/somewhere"),
            StatusCode::BAD_REQUEST,
        ),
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

    let mut price_only = query();
    price_only["offset"] = json!(0);
    let fields = price_only.as_object_mut().unwrap();
    fields.remove("splits_csv");
    fields.remove("dividends_csv");
    let (_, report) = rest(&app, token, &price_only).await;
    assert_eq!(report["rows"][1]["percent"], "-51000000");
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
    assert_eq!(settings["offset"], 4);
    assert_eq!(first["rows"][0]["index_ticks"], "113928571");
    assert_eq!(tail["rows"][1]["percent"], "5000000");
    assert!(tail["rows"][1]["index_ticks"].is_null());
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
    let settings: SessionTotalReturnsQuery = serde_json::from_value(settings).unwrap();
    let authorize = |token: &str| {
        let mut query = tonic::Request::new(settings.clone());
        query
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        query
    };
    assert_eq!(
        client
            .get_session_total_returns(settings.clone())
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .get_session_total_returns(authorize(FORMULA_TOKEN))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .get_session_total_returns(authorize(SCREEN_TOKEN))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), tail);
}
