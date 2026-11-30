mod support;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use futures_util::{SinkExt, StreamExt};
use marketweft_research_service::{
    proto::{research_client::ResearchClient, RecordedPriceProfileQuery},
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

const ROUTE: &str = "/v1/trades/price-profile";
const TRADES: &str = include_str!("../../../crates/core/tests/fixtures/synthetic-footprint.csv");

fn query() -> Value {
    json!({
        "instrument": "NASDAQ:NVDA", "trades_csv": TRADES,
        "from_at": "1969-12-31T23:59:59Z", "through_at": "1970-01-01T00:01:00Z",
        "known_at": "1970-01-01T00:01:01Z", "bracket_seconds": 60,
        "price_width_ticks": 500000, "value_area_basis_points": 7000, "limit": 2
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
async fn rest_preserves_both_full_snapshot_areas_and_signed_bins_at_every_cutoff() {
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
    settings["known_at"] = json!("1969-12-31T23:59:59Z");
    let (status, empty) = rest(&app, token, &settings).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["total_levels"], 0);
    assert_eq!(empty["observed_brackets"], 0);
    assert_eq!(empty["levels"], json!([]));
    assert!(empty["volume"].is_null() && empty["time_opportunities"].is_null());

    settings["known_at"] = json!("1970-01-01T00:01:00Z");
    let (_, early) = rest(&app, token, &settings).await;
    assert_eq!(early["total_levels"], 3);
    assert_eq!(early["observed_brackets"], 3);
    assert_eq!(early["volume"]["covered"], "5000000");
    assert_eq!(early["volume"]["total"], "6500000");
    assert_eq!(
        early["time_opportunities"]["point_of_control_from"],
        "-500000"
    );
    assert_eq!(
        early["levels"][0],
        json!({
            "price_from": "-500000", "price_to": "0", "buy": "1250000", "sell": "250000",
            "unknown": "0", "trades": 2, "opportunities": 2
        })
    );
    assert_eq!(early["levels"][1]["unknown"], "3000000");

    let (_, late) = rest(&app, token, &query()).await;
    assert_eq!(late["volume"]["covered"], "13000001");
    assert_eq!(late["volume"]["total"], "16600001");
    assert_eq!(late["time_opportunities"], early["time_opportunities"]);
    assert_eq!(late["time_opportunities"]["total"], "4");
    assert_eq!(late["next_offset"], 2);
    let mut resumed = query();
    resumed["offset"] = late["next_offset"].clone();
    let (_, tail) = rest(&app, token, &resumed).await;
    assert_eq!(tail["levels"][0]["price_from"], "101000000");
    assert_eq!(tail["volume"], late["volume"]);
    assert_eq!(tail["time_opportunities"], late["time_opportunities"]);
    assert!(tail["next_offset"].is_null());
    assert_eq!(rest(&app, token, &settings).await.1, early);

    for (field, value, status) in [
        ("known_at", json!("1970-01-01"), StatusCode::BAD_REQUEST),
        ("limit", Value::Null, StatusCode::BAD_REQUEST),
        (
            "price_width_ticks",
            json!(0),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "value_area_basis_points",
            json!(10001),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "bracket_seconds",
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
async fn rest_serializes_wide_volume_without_rounding() {
    let mut settings = query();
    let mut trades =
        String::from("instrument,executed_at,observed_at,sequence,price,size,aggressor\n");
    for sequence in 1..=10_000 {
        use std::fmt::Write;
        writeln!(trades, "NASDAQ:NVDA,0,0,{sequence},-0.5,2000000000,buy").unwrap();
    }
    settings["trades_csv"] = json!(trades);
    let (status, page) = rest(&router(), Some(SCREEN_TOKEN), &settings).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["volume"]["total"], "20000000000000000000");
    assert_eq!(page["levels"][0]["buy"], "20000000000000000000");
    assert_eq!(page["time_opportunities"]["total"], "1");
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
    let settings: RecordedPriceProfileQuery = serde_json::from_value(settings).unwrap();
    let authorize = |token: &str| {
        let mut query = tonic::Request::new(settings.clone());
        query
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        query
    };
    assert_eq!(
        client
            .get_recorded_price_profile(settings.clone())
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .get_recorded_price_profile(authorize(FORMULA_TOKEN))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .get_recorded_price_profile(authorize(SCREEN_TOKEN))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), tail);
}
