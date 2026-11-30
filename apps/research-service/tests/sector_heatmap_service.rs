mod support;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use futures_util::{SinkExt, StreamExt};
use marketweft_research_service::{
    proto::{research_client::ResearchClient, SectorHeatmapQuery},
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

const ROUTE: &str = "/v1/universe/sector-heatmap";
const MEMBERSHIP: &str = include_str!("../../../crates/core/tests/fixtures/synthetic-universe.csv");
const PRICES: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-universe-prices.csv");
const SECTORS: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-universe-sectors.csv");
const ACTIVE: &str = "2025-06-02T14:10:00Z";
const OBSERVED: &str = "2025-06-02T14:12:00Z";
const REVISED: &str = "2025-06-02T14:16:00Z";

fn query(known: &str) -> Value {
    json!({
        "membership_csv": MEMBERSHIP, "prices_csv": PRICES, "sectors_csv": SECTORS,
        "baseline_at": "2025-06-02T14:00:00Z", "effective_at": ACTIVE, "known_at": known,
        "limit": 1,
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

async fn rest(app: &Router, token: Option<&str>, query: &Value) -> (StatusCode, Value) {
    let mut request = Request::post(ROUTE)
        .header("host", "127.0.0.1:4174")
        .header("content-type", "application/json");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(query.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn rest_preserves_breadth_and_evidence_on_partial_pages_and_rewind() {
    let app = router();
    let early = query(ACTIVE);
    assert_eq!(rest(&app, None, &early).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        rest(&app, Some(FORMULA_TOKEN), &early).await.0,
        StatusCode::FORBIDDEN
    );
    let screen = Some(SCREEN_TOKEN);
    let (status, first) = rest(&app, screen, &early).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["universe"], "DEMO-BASKET");
    assert_eq!(first["total_listings"], 2);
    assert_eq!(first["total_groups"], 2);
    assert_eq!(first["next_offset"], 1);
    assert_eq!(first["known_weight"], 1000000);
    assert_eq!(first["covered_weight"], 600000);
    assert_eq!(first["contribution_units"], "12000");
    assert_eq!(
        first["breadth"],
        json!({
            "advancing": 1, "declining": 0, "unchanged": 0, "missing": 1, "net_advances": 1,
        })
    );
    assert_eq!(first["groups"][0]["sector"], "Technology");
    assert_eq!(
        first["groups"][0]["listings"][0]["ranking"]["current"]["ticks"],
        "102000000"
    );

    let mut tail_query = early.clone();
    tail_query["offset"] = json!(1);
    let (_, missing) = rest(&app, screen, &tail_query).await;
    assert_eq!(missing["breadth"], first["breadth"]);
    assert!(missing["next_offset"].is_null());
    let group = &missing["groups"][0];
    assert_eq!(group["sector"], "Financials");
    assert_eq!(group["breadth"]["missing"], 1);
    assert!(group["breadth"]["net_advances"].is_null());
    assert_eq!(
        group["listings"][0]["ranking"]["baseline"]["ticks"],
        "50000000"
    );
    assert!(group["listings"][0]["ranking"]["current"].is_null());

    tail_query["known_at"] = json!(OBSERVED);
    let (_, covered) = rest(&app, screen, &tail_query).await;
    assert_eq!(covered["groups"][0]["sector"], "Financials");
    assert_eq!(covered["groups"][0]["breadth"]["advancing"], 1);
    assert_eq!(
        covered["groups"][0]["listings"][0]["ranking"]["return_units"],
        "120000"
    );

    let (_, revised) = rest(&app, screen, &query(REVISED)).await;
    assert_eq!(revised["total_groups"], 1);
    assert_eq!(revised["covered_weight"], 1000000);
    assert_eq!(revised["breadth"]["advancing"], 2);
    assert_eq!(revised["groups"][0]["breadth"], revised["breadth"]);
    assert_eq!(revised["groups"][0]["weighted_return_units"], "16000");
    assert_eq!(
        revised["groups"][0]["listings"].as_array().unwrap().len(),
        1
    );
    tail_query["known_at"] = json!(REVISED);
    let (_, revised_tail) = rest(&app, screen, &tail_query).await;
    let group = &revised_tail["groups"][0];
    assert_eq!(group["sector"], "Technology");
    assert_eq!(group["known_weight"], 1000000);
    assert_eq!(group["breadth"], revised["breadth"]);
    let beta = &group["listings"][0];
    assert_eq!(beta["ranking"]["listing_id"], "BETA-001");
    assert_eq!(beta["ranking"]["return_units"], "10000");
    assert_eq!(beta["ranking"]["current"]["ticks"], "50500000");
    assert_eq!(beta["classification"]["observed_at"], second(REVISED));
    assert_eq!(beta["classification"]["weight"], 400000);
    assert_eq!(beta["contribution_units"], "4000");
    assert_eq!(rest(&app, screen, &early).await.1, first);

    tail_query["offset"] = json!(2);
    let (_, exhausted) = rest(&app, screen, &tail_query).await;
    assert_eq!(exhausted["groups"], json!([]));
    assert_eq!(exhausted["breadth"], revised["breadth"]);
    assert_eq!(exhausted["total_groups"], 1);

    let mut empty_query = query("2025-06-02T14:35:00Z");
    empty_query["effective_at"] = empty_query["known_at"].clone();
    let (_, empty) = rest(&app, screen, &empty_query).await;
    assert_eq!(empty["total_listings"], 0);
    assert_eq!(empty["total_groups"], 0);
    assert_eq!(empty["groups"], json!([]));
    assert!(empty["contribution_units"].is_null());
    assert!(empty["breadth"]["net_advances"].is_null());
    for (field, value, status) in [
        (
            "known_at",
            json!("2025-06-02T14:10:00+00:00"),
            StatusCode::BAD_REQUEST,
        ),
        ("limit", Value::Null, StatusCode::BAD_REQUEST),
        ("limit", json!(1001), StatusCode::BAD_REQUEST),
        ("offset", json!(5001), StatusCode::BAD_REQUEST),
        (
            "sectors_csv",
            json!("unrecognized"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let mut invalid = early.clone();
        invalid[field] = value;
        assert_eq!(rest(&app, screen, &invalid).await.0, status);
    }
}

#[tokio::test]
async fn websocket_and_typed_grpc_match_resumed_rest_page() {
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
    let mut settings = query(REVISED);
    let (_, first) = rest(&app, Some(SCREEN_TOKEN), &settings).await;
    settings["offset"] = first["next_offset"].clone();
    let (_, tail) = rest(&app, Some(SCREEN_TOKEN), &settings).await;

    let (mut stream, _) = connect_async(request(SCREEN_TOKEN)).await.unwrap();
    stream
        .send(Message::Text(query(REVISED).to_string().into()))
        .await
        .unwrap();
    for expected in [&first, &tail] {
        let frame = timeout(IO_DEADLINE, stream.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(frame.to_text().unwrap()).unwrap(),
            json!({"type": "page", "page": expected})
        );
    }
    assert!(matches!(
        timeout(IO_DEADLINE, stream.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
        Message::Close(_)
    ));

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

    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut client = ResearchClient::new(channel);
    let settings: SectorHeatmapQuery = serde_json::from_value(settings).unwrap();
    let authorize = |token: &str| {
        let mut request = tonic::Request::new(settings.clone());
        request
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        request
    };
    assert_eq!(
        client
            .get_sector_heatmap(settings.clone())
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .get_sector_heatmap(authorize(FORMULA_TOKEN))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .get_sector_heatmap(authorize(SCREEN_TOKEN))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), tail);
}
