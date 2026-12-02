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
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use support::{ResearchProcess, Settings, FORMULA_TOKEN, IO_DEADLINE, OPTIONS_TOKEN, SCREEN_TOKEN};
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
        Tokens::with_options(Some(FORMULA_TOKEN), Some(SCREEN_TOKEN), Some(OPTIONS_TOKEN)).unwrap(),
    )
    .unwrap()
}

async fn rest(app: &Router, token: Option<&str>, query: &Value) -> (StatusCode, Value) {
    rest_route(app, ROUTE, token, query).await
}

async fn rest_route(
    app: &Router,
    route: &str,
    token: Option<&str>,
    query: &Value,
) -> (StatusCode, Value) {
    let mut request = Request::post(route)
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

const GROSS_ROUTE: &str = "/v1/universe/sector-total-return";
const NET_ROUTE: &str = "/v1/universe/sector-net-total-return";
const GROSS_PRICES: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-universe-total-return-prices.csv");
const CALENDAR: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-universe-total-return-calendar.csv"
);
const SPLITS: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-universe-total-return-splits.csv");
const DIVIDENDS: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-universe-total-return-dividends.csv"
);
const WITHHOLDING: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-universe-net-total-return-dividends.csv"
);

fn utc(time: &str) -> String {
    format!("2025-06-02T{time}Z")
}

fn gross_query(effective: &str, known: &str) -> Value {
    json!({
        "membership_csv": MEMBERSHIP, "prices_csv": GROSS_PRICES, "sectors_csv": SECTORS,
        "calendar_csv": CALENDAR, "splits_csv": SPLITS, "dividends_csv": DIVIDENDS,
        "currency": "USD", "baseline_at": utc("14:00:00"), "effective_at": utc(effective),
        "known_at": utc(known), "limit": 1,
    })
}

async fn gross_page(app: &Router, query: &Value) -> Value {
    let (status, page) = rest_route(app, GROSS_ROUTE, Some(SCREEN_TOKEN), query).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}

fn socket_request(server: &ResearchProcess, route: &str, token: Option<&str>) -> Request<()> {
    let origin = server.origin.replace("http://", "ws://");
    let mut request = format!("{origin}{route}/stream")
        .into_client_request()
        .unwrap();
    if let Some(token) = token {
        request
            .headers_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
    }
    request
}

async fn stream_frames(server: &ResearchProcess, route: &str, query: &Value) -> Vec<Value> {
    let (mut socket, _) = timeout(
        IO_DEADLINE,
        connect_async(socket_request(server, route, Some(SCREEN_TOKEN))),
    )
    .await
    .unwrap()
    .unwrap();
    socket
        .send(Message::Text(query.to_string().into()))
        .await
        .unwrap();
    let mut frames = Vec::new();
    loop {
        match timeout(IO_DEADLINE, socket.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap()
        {
            Message::Text(frame) => frames.push(serde_json::from_str(&frame).unwrap()),
            Message::Close(_) => return frames,
            message => panic!("Unexpected heatmap frame: {message:?}"),
        }
    }
}

fn grpc_request<T: DeserializeOwned>(query: &Value, token: Option<&str>) -> tonic::Request<T> {
    let mut request = tonic::Request::new(serde_json::from_value(query.clone()).unwrap());
    if let Some(token) = token {
        request
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
    }
    request
}

#[tokio::test]
async fn net_heatmap_pages_preserve_withholding_evidence_and_full_sector_totals() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let app = router();
    let net_query = |effective, known| {
        let mut query = gross_query(effective, known);
        query["dividends_csv"] = json!(WITHHOLDING);
        query
    };
    let mut original = net_query("14:10:00", "14:12:00");
    for (token, http, rpc) in [
        (None, StatusCode::UNAUTHORIZED, Code::Unauthenticated),
        (
            Some(FORMULA_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
        (
            Some(OPTIONS_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
    ] {
        assert_eq!(rest_route(&app, NET_ROUTE, token, &original).await.0, http);
        assert!(matches!(
            timeout(IO_DEADLINE, connect_async(socket_request(&server, NET_ROUTE, token))).await.unwrap(),
            Err(Error::Http(response)) if response.status() == http
        ));
        let error = grpc
            .get_sector_net_total_return_heatmap(grpc_request(&original, token))
            .await
            .unwrap_err();
        assert_eq!(error.code(), rpc);
    }

    original["offset"] = json!(1);
    let (_, rewind) = rest_route(&app, NET_ROUTE, Some(SCREEN_TOKEN), &original).await;
    let row = &rewind["groups"][0]["listings"][0]["ranking"];
    assert_eq!(row["status"], "missing-withholding");
    assert_eq!(row["missing_withholding_at"], second(ACTIVE));
    assert!(row["missing_close_at"].is_null() && row["rank"].is_null() && row["window"].is_null());
    assert_eq!(row["current"]["ticks"], "28000000");
    let (_, gross) = rest_route(&app, GROSS_ROUTE, Some(SCREEN_TOKEN), &original).await;
    let gross_rank = &gross["groups"][0]["listings"][0]["ranking"];
    assert_eq!(gross_rank["window"]["percent_ticks"], "13000000");
    assert!(gross_rank.get("missing_withholding_at").is_none());

    for (effective, known, known_weight, covered, contribution) in [
        ("14:00:00", "14:00:00", 600_000, 600_000, Some("0")),
        ("14:05:00", "14:05:00", 600_000, 600_000, Some("1000000")),
        ("14:10:00", "14:11:59", 1_000_000, 600_000, Some("1200000")),
        ("14:10:00", "14:12:00", 1_000_000, 600_000, Some("1200000")),
        (
            "14:10:00",
            "14:13:00",
            1_000_000,
            1_000_000,
            Some("6240000"),
        ),
        (
            "14:10:00",
            "14:16:00",
            1_000_000,
            1_000_000,
            Some("2000000"),
        ),
        (
            "14:10:00",
            "14:18:00",
            1_000_000,
            1_000_000,
            Some("1840000"),
        ),
        (
            "14:10:00",
            "14:19:00",
            1_000_000,
            1_000_000,
            Some("1600000"),
        ),
        ("14:10:00", "14:21:00", 1_000_000, 600_000, Some("1200000")),
        ("14:20:00", "14:25:00", 400_000, 400_000, None),
        ("14:30:00", "14:34:59", 400_000, 0, None),
        ("14:30:00", "14:35:00", 0, 0, None),
        ("14:45:00", "14:45:00", 0, 0, None),
    ] {
        let mut request = net_query(effective, known);
        let frames = stream_frames(&server, NET_ROUTE, &request).await;
        assert!(!frames.is_empty());
        for (offset, frame) in frames.iter().enumerate() {
            request["offset"] = json!(offset);
            let (status, page) = rest_route(&app, NET_ROUTE, Some(SCREEN_TOKEN), &request).await;
            assert_eq!(status, StatusCode::OK, "{page}");
            assert_eq!(page["known_weight"], known_weight);
            assert_eq!(page["covered_weight"], covered);
            if let Some(contribution) = contribution {
                assert_eq!(page["contribution_units"], contribution);
            } else if covered == 0 {
                assert!(page["contribution_units"].is_null());
            }
            let typed = grpc
                .get_sector_net_total_return_heatmap(grpc_request(&request, Some(SCREEN_TOKEN)))
                .await
                .unwrap()
                .into_inner();
            assert_eq!(serde_json::to_value(typed).unwrap(), page);
            assert_eq!(frame, &json!({"type": "page", "page": page}));
            let group = &page["groups"][0];
            let row = &group["listings"][0]["ranking"];
            if known == "14:18:00" {
                assert_eq!(group["sector"], "Technology");
                assert_eq!(group["weighted_return_units"], "1840000");
                assert_eq!(group["breadth"]["advancing"], 2);
                assert_eq!(row["rank"], offset + 1);
                assert_eq!(
                    row["listing_id"],
                    if offset == 0 { "ALFA-001" } else { "BETA-001" }
                );
            }
            if (known == "14:11:59" && offset == 1) || known == "14:34:59" {
                assert_eq!(
                    row["status"],
                    if offset == 1 {
                        "missing-target"
                    } else {
                        "missing-interior"
                    }
                );
                assert!(row.get("missing_withholding_at").is_none());
            }
            if known == "14:35:00" {
                assert_eq!(page["groups"], json!([]));
            }
        }
        if frames.len() > 1 {
            assert_eq!(
                stream_frames(&server, NET_ROUTE, &request).await,
                frames[1..]
            );
        }
    }
    assert_eq!(
        rest_route(&app, NET_ROUTE, Some(SCREEN_TOKEN), &original)
            .await
            .1,
        rewind
    );
    original["limit"] = json!(0);
    assert_eq!(
        rest_route(&app, NET_ROUTE, Some(SCREEN_TOKEN), &original)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        stream_frames(&server, NET_ROUTE, &original).await[0]["status"],
        400
    );
    assert_eq!(
        grpc.get_sector_net_total_return_heatmap(grpc_request(&original, Some(SCREEN_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::InvalidArgument
    );
}

#[tokio::test]
async fn gross_heatmap_preserves_snapshot_and_sector_attribution_on_every_transport() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let app = router();
    for (effective, known, known_weight, covered, contribution) in [
        ("14:00:00", "14:00:00", 600000, 600000, Some("0")),
        ("14:05:00", "14:05:00", 600000, 600000, Some("1000000")),
        ("14:10:00", "14:11:59", 1000000, 600000, Some("1200000")),
        ("14:10:00", "14:12:00", 1000000, 1000000, Some("6400000")),
        ("14:10:00", "14:16:00", 1000000, 1000000, Some("2000000")),
        ("14:10:00", "14:18:00", 1000000, 1000000, Some("2800000")),
        ("14:20:00", "14:24:59", 1000000, 1000000, Some("6883168")),
        ("14:20:00", "14:25:00", 400000, 400000, Some("11207921")),
        ("14:30:00", "14:34:59", 400000, 0, None),
        ("14:30:00", "14:35:00", 0, 0, None),
        ("14:45:00", "14:45:00", 0, 0, None),
    ] {
        let mut query = gross_query(effective, known);
        let frames = stream_frames(&server, GROSS_ROUTE, &query).await;
        for (offset, frame) in frames.iter().enumerate() {
            query["offset"] = json!(offset);
            let page = gross_page(&app, &query).await;
            assert_eq!(page["universe"], "DEMO-BASKET");
            assert_eq!(page["currency"], "USD");
            for cutoff in ["baseline_at", "effective_at", "known_at"] {
                assert_eq!(page[cutoff], query[cutoff]);
            }
            assert_eq!(page["known_weight"], known_weight);
            assert_eq!(page["covered_weight"], covered);
            assert_eq!(page["contribution_units"], json!(contribution));
            assert_eq!(
                page["next_offset"],
                json!((offset + 1 < frames.len()).then_some(offset + 1))
            );
            assert_eq!(frame, &json!({"type": "page", "page": page}));
            let typed = grpc
                .get_sector_total_return_heatmap(grpc_request(&query, Some(SCREEN_TOKEN)))
                .await
                .unwrap()
                .into_inner();
            assert_eq!(serde_json::to_value(typed).unwrap(), page);
        }
        assert!(!frames.is_empty());
        if frames.len() > 1 {
            assert_eq!(
                stream_frames(&server, GROSS_ROUTE, &query).await,
                frames[1..]
            );
        }
    }

    let mut original = gross_query("14:10:00", "14:12:00");
    let first = gross_page(&app, &original).await;
    original["offset"] = json!(1);
    let tail = gross_page(&app, &original).await;
    assert_eq!(first["total_groups"], 2);
    assert_eq!(tail["breadth"], first["breadth"]);
    assert_eq!(tail["groups"][0]["weighted_return_units"], "13000000");
    let beta = &tail["groups"][0]["listings"][0];
    assert_eq!(beta["ranking"]["membership_change_id"], "BETA-JOIN");
    assert_eq!(
        beta["ranking"]["current"]["observed_at"],
        second(&utc("14:12:00"))
    );
    assert_eq!(beta["ranking"]["window"]["index_ticks"], "113000000000000");
    assert_eq!(
        beta["classification"]["observed_at"],
        second(&utc("14:09:00"))
    );
    assert_eq!(beta["contribution_units"], "5200000");

    let mut revised = gross_query("14:10:00", "14:18:00");
    let revised_first = gross_page(&app, &revised).await;
    revised["offset"] = json!(1);
    let revised_tail = gross_page(&app, &revised).await;
    for page in [&revised_first, &revised_tail] {
        assert_eq!(page["total_groups"], 1);
        assert_eq!(page["groups"][0]["sector"], "Technology");
        assert_eq!(page["groups"][0]["weighted_return_units"], "2800000");
        assert_eq!(page["groups"][0]["breadth"], page["breadth"]);
        assert_eq!(page["groups"][0]["listings"].as_array().unwrap().len(), 1);
    }
    let beta = &revised_first["groups"][0]["listings"][0];
    assert_eq!(
        beta["ranking"]["window"]["dividend_report_at"],
        second(&utc("14:18:00"))
    );
    assert_eq!(
        beta["classification"]["observed_at"],
        second(&utc("14:16:00"))
    );
    assert_eq!(gross_page(&app, &original).await, tail);

    let gap = gross_page(&app, &gross_query("14:30:00", "14:34:59")).await;
    let ranking = &gap["groups"][0]["listings"][0]["ranking"];
    assert_eq!(ranking["status"], "missing-interior");
    assert_eq!(ranking["missing_close_at"], second(&utc("14:25:00")));
    assert!(ranking["window"].is_null());
    assert!(gap["groups"][0]["weighted_return_units"].is_null());
    let delisted = gross_page(&app, &gross_query("14:30:00", "14:35:00")).await;
    assert_eq!(delisted["groups"], json!([]));
    let reused = gross_page(&app, &gross_query("14:45:00", "14:45:00")).await;
    assert_eq!(
        reused["groups"][0]["listings"][0]["ranking"]["listing_id"],
        "BETA-002"
    );
    assert!(reused["groups"][0]["listings"][0]["classification"].is_null());

    original["offset"] = json!(5000);
    let exhausted = gross_page(&app, &original).await;
    assert_eq!(exhausted["offset"], 5000);
    assert_eq!(exhausted["groups"], json!([]));
    assert_eq!(exhausted["total_listings"], first["total_listings"]);
    assert_eq!(exhausted["breadth"], first["breadth"]);

    let mut wide = gross_query("14:05:00", "14:05:00");
    wide["prices_csv"] = json!(concat!(
        "universe,listing_id,price_at,observed_at,close\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,0.000001\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,2000000000\n",
    ));
    let page = gross_page(&app, &wide).await;
    let percent = ((2 * 10_i128.pow(15) - 1) * 100_000_000).to_string();
    assert_eq!(page["contribution_units"], percent);
    let group = &page["groups"][0];
    assert_eq!(group["weighted_return_units"], percent);
    assert_eq!(group["listings"][0]["contribution_units"], percent);
    let window = &group["listings"][0]["ranking"]["window"];
    assert_eq!(window["index_ticks"], (2 * 10_u128.pow(29)).to_string());
    assert_eq!(window["percent_ticks"], percent);
    assert_eq!(
        stream_frames(&server, GROSS_ROUTE, &wide).await,
        [json!({"type": "page", "page": page})]
    );
    let typed = grpc
        .get_sector_total_return_heatmap(grpc_request(&wide, Some(SCREEN_TOKEN)))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), page);
}

#[tokio::test]
async fn gross_heatmap_checks_scope_and_rejects_invalid_cutoffs_and_fields() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let app = router();
    let query = gross_query("14:10:00", "14:12:00");
    for (token, http_status, grpc_status) in [
        (None, StatusCode::UNAUTHORIZED, Code::Unauthenticated),
        (
            Some(FORMULA_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
        (
            Some(OPTIONS_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
    ] {
        assert_eq!(
            rest_route(&app, GROSS_ROUTE, token, &query).await.0,
            http_status
        );
        assert!(matches!(
            timeout(IO_DEADLINE, connect_async(socket_request(&server, GROSS_ROUTE, token))).await.unwrap(),
            Err(Error::Http(response)) if response.status() == http_status
        ));
        let error = grpc
            .get_sector_total_return_heatmap(grpc_request(&query, token))
            .await
            .unwrap_err();
        assert_eq!(error.code(), grpc_status);
    }
    for (field, value, status) in [
        ("offset", json!(5001), StatusCode::BAD_REQUEST),
        ("limit", json!(0), StatusCode::BAD_REQUEST),
        (
            "known_at",
            json!("2025-06-02T14:12:00+00:00"),
            StatusCode::BAD_REQUEST,
        ),
        (
            "effective_at",
            json!(utc("14:10:01")),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "sectors_csv",
            json!("invalid"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let mut invalid = query.clone();
        invalid[field] = value;
        assert_eq!(
            rest_route(&app, GROSS_ROUTE, Some(SCREEN_TOKEN), &invalid)
                .await
                .0,
            status
        );
        let error = &stream_frames(&server, GROSS_ROUTE, &invalid).await[0];
        assert_eq!(error["type"], "error");
        assert_eq!(error["status"], status.as_u16());
        let error = grpc
            .get_sector_total_return_heatmap(grpc_request(&invalid, Some(SCREEN_TOKEN)))
            .await
            .unwrap_err();
        assert_eq!(error.code(), Code::InvalidArgument);
    }
    for (field, value) in [
        ("sectors_path", json!("sectors.csv")),
        ("dividends_csv", Value::Null),
    ] {
        let mut invalid = query.clone();
        invalid[field] = value;
        assert_eq!(
            rest_route(&app, GROSS_ROUTE, Some(SCREEN_TOKEN), &invalid)
                .await
                .0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            stream_frames(&server, GROSS_ROUTE, &invalid).await[0]["status"],
            400
        );
    }
    let mut price_only = query;
    price_only.as_object_mut().unwrap().remove("dividends_csv");
    price_only["splits_csv"] = json!("");
    price_only["offset"] = json!(1);
    let report = gross_page(&app, &price_only).await;
    assert_eq!(report["groups"][0]["weighted_return_units"], "-44000000");
}

const COMPARE_ROUTE: &str = "/v1/universe/sector-total-return-comparison";
const NET_COMPARE_ROUTE: &str = "/v1/universe/sector-net-total-return-comparison";

fn comparison_query(before: (&str, &str), after: (&str, &str)) -> Value {
    let mut query = gross_query(before.0, before.1);
    let fields = query.as_object_mut().unwrap();
    let effective = fields.remove("effective_at").unwrap();
    let known = fields.remove("known_at").unwrap();
    fields.insert("before_effective_at".into(), effective);
    fields.insert("before_known_at".into(), known);
    fields.insert("after_effective_at".into(), json!(utc(after.0)));
    fields.insert("after_known_at".into(), json!(utc(after.1)));
    query
}

async fn comparison_page(app: &Router, query: &Value) -> Value {
    let (status, page) = rest_route(app, COMPARE_ROUTE, Some(SCREEN_TOKEN), query).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}

#[tokio::test]
async fn comparison_pages_keep_both_snapshots_and_resume_after_either_side_ends() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let app = router();
    let missing_target = ("14:10:00", "14:11:59");
    let original = ("14:10:00", "14:12:00");
    let revised = ("14:10:00", "14:18:00");
    let removed = ("14:20:00", "14:25:00");
    let gap = ("14:30:00", "14:34:59");
    let empty = ("14:30:00", "14:35:00");
    let reused = ("14:45:00", "14:45:00");
    for (route, single, reports) in [
        (COMPARE_ROUTE, GROSS_ROUTE, DIVIDENDS),
        (NET_COMPARE_ROUTE, NET_ROUTE, WITHHOLDING),
    ] {
        for (left, right, count) in [
            (("14:00:00", "14:00:00"), missing_target, 2),
            (missing_target, original, 2),
            (original, ("14:10:00", "14:16:00"), 2),
            (original, revised, 2),
            (revised, original, 2),
            (("14:20:00", "14:24:59"), removed, 2),
            (removed, gap, 1),
            (gap, empty, 1),
            (empty, empty, 1),
            (original, reused, 2),
            (reused, original, 2),
        ] {
            let mut comparison = comparison_query(left, right);
            let mut left_query = gross_query(left.0, left.1);
            let mut right_query = gross_query(right.0, right.1);
            for request in [&mut comparison, &mut left_query, &mut right_query] {
                request["dividends_csv"] = json!(reports);
            }
            let frames = stream_frames(&server, route, &comparison).await;
            assert_eq!(frames.len(), count);
            for (offset, frame) in frames.iter().enumerate() {
                comparison["offset"] = json!(offset);
                left_query["offset"] = json!(offset);
                right_query["offset"] = json!(offset);
                let (left_status, left_page) =
                    rest_route(&app, single, Some(SCREEN_TOKEN), &left_query).await;
                let (right_status, right_page) =
                    rest_route(&app, single, Some(SCREEN_TOKEN), &right_query).await;
                assert_eq!(
                    (left_status, right_status),
                    (StatusCode::OK, StatusCode::OK)
                );
                let expected = json!({
                    "offset": offset,
                    "next_offset": (offset + 1 < count).then_some(offset + 1),
                    "before": left_page,
                    "after": right_page,
                });
                let (status, rest) = rest_route(&app, route, Some(SCREEN_TOKEN), &comparison).await;
                assert_eq!(status, StatusCode::OK, "{rest}");
                assert_eq!(rest, expected);
                let request = grpc_request(&comparison, Some(SCREEN_TOKEN));
                let typed = if route == NET_COMPARE_ROUTE {
                    grpc.compare_sector_net_total_return_heatmaps(request).await
                } else {
                    grpc.compare_sector_total_return_heatmaps(request).await
                }
                .unwrap()
                .into_inner();
                assert_eq!(serde_json::to_value(typed).unwrap(), expected);
                assert_eq!(frame, &json!({"type": "page", "page": expected}));
            }
            if count > 1 {
                assert_eq!(
                    stream_frames(&server, route, &comparison).await,
                    frames[1..]
                );
            }
        }
    }

    let mut query = comparison_query(original, revised);
    let first = comparison_page(&app, &query).await;
    assert_eq!(first["before"]["contribution_units"], "6400000");
    assert_eq!(first["after"]["contribution_units"], "2800000");
    query["offset"] = json!(1);
    let tail = comparison_page(&app, &query).await;
    assert_eq!(
        tail["before"]["groups"][0]["weighted_return_units"],
        "13000000"
    );
    assert_eq!(
        tail["after"]["groups"][0]["weighted_return_units"],
        "2800000"
    );
    assert_eq!(
        tail["after"]["groups"][0]["breadth"],
        first["after"]["groups"][0]["breadth"]
    );
    query["offset"] = json!(5000);
    let exhausted = comparison_page(&app, &query).await;
    assert!(exhausted["next_offset"].is_null());
    for side in ["before", "after"] {
        assert_eq!(exhausted[side]["groups"], json!([]));
        assert_eq!(exhausted[side]["breadth"], first[side]["breadth"]);
    }
    query["offset"] = json!(0);
    assert_eq!(comparison_page(&app, &query).await, first);

    query["dividends_csv"] = json!(WITHHOLDING);
    query["offset"] = json!(1);
    let (status, net) = rest_route(&app, NET_COMPARE_ROUTE, Some(SCREEN_TOKEN), &query).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(net["before"]["contribution_units"], "1200000");
    assert_eq!(net["after"]["contribution_units"], "1840000");
    let before = &net["before"]["groups"][0]["listings"][0]["ranking"];
    assert_eq!(before["missing_withholding_at"], second(ACTIVE));
    assert!(before["missing_close_at"].is_null());
    assert_eq!(
        net["after"]["groups"][0]["listings"][0]["ranking"]["rank"],
        2
    );
    for (token, http, rpc) in [
        (None, StatusCode::UNAUTHORIZED, Code::Unauthenticated),
        (
            Some(FORMULA_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
    ] {
        assert_eq!(
            rest_route(&app, NET_COMPARE_ROUTE, token, &query).await.0,
            http
        );
        assert!(matches!(
            timeout(IO_DEADLINE, connect_async(socket_request(&server, NET_COMPARE_ROUTE, token))).await.unwrap(),
            Err(Error::Http(response)) if response.status() == http
        ));
        let error = grpc
            .compare_sector_net_total_return_heatmaps(grpc_request(&query, token))
            .await
            .unwrap_err();
        assert_eq!(error.code(), rpc);
    }
}

#[tokio::test]
async fn comparison_requires_screen_authorization_and_validates_both_legs() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let app = router();
    let query = comparison_query(("14:10:00", "14:12:00"), ("14:10:00", "14:18:00"));
    for (token, http, grpc_code) in [
        (None, StatusCode::UNAUTHORIZED, Code::Unauthenticated),
        (
            Some(FORMULA_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
        (
            Some(OPTIONS_TOKEN),
            StatusCode::FORBIDDEN,
            Code::PermissionDenied,
        ),
    ] {
        assert_eq!(rest_route(&app, COMPARE_ROUTE, token, &query).await.0, http);
        assert!(matches!(
            timeout(IO_DEADLINE, connect_async(socket_request(&server, COMPARE_ROUTE, token))).await.unwrap(),
            Err(Error::Http(response)) if response.status() == http
        ));
        assert_eq!(
            grpc.compare_sector_total_return_heatmaps(grpc_request(&query, token))
                .await
                .unwrap_err()
                .code(),
            grpc_code
        );
    }
    for (field, value, status) in [
        ("before_known_at", json!("invalid"), StatusCode::BAD_REQUEST),
        (
            "after_known_at",
            json!("2025-06-02T14:18:00+00:00"),
            StatusCode::BAD_REQUEST,
        ),
        (
            "after_effective_at",
            json!(utc("14:10:01")),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        ("offset", json!(5001), StatusCode::BAD_REQUEST),
        ("limit", json!(1001), StatusCode::BAD_REQUEST),
    ] {
        let mut invalid = query.clone();
        invalid[field] = value;
        assert_eq!(
            rest_route(&app, COMPARE_ROUTE, Some(SCREEN_TOKEN), &invalid)
                .await
                .0,
            status
        );
        let actual = stream_frames(&server, COMPARE_ROUTE, &invalid).await;
        assert_eq!(actual.len(), 1);
        assert_eq!(actual[0]["type"], "error");
        assert_eq!(actual[0]["status"], status.as_u16());
        assert_eq!(
            grpc.compare_sector_total_return_heatmaps(grpc_request(&invalid, Some(SCREEN_TOKEN)))
                .await
                .unwrap_err()
                .code(),
            Code::InvalidArgument
        );
    }
    for (field, value) in [
        ("sectors_path", json!("supplied.csv")),
        ("splits_csv", Value::Null),
    ] {
        let mut invalid = query.clone();
        invalid[field] = value;
        assert_eq!(
            rest_route(&app, COMPARE_ROUTE, Some(SCREEN_TOKEN), &invalid)
                .await
                .0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            stream_frames(&server, COMPARE_ROUTE, &invalid).await[0]["status"],
            400
        );
    }
    let mut optional = query;
    optional.as_object_mut().unwrap().remove("dividends_csv");
    optional["splits_csv"] = json!("");
    optional["offset"] = json!(1);
    assert_eq!(
        comparison_page(&app, &optional).await["before"]["groups"][0]["weighted_return_units"],
        "-44000000"
    );
}
