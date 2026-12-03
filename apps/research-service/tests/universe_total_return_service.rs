mod support;

use axum::{body::Body, http::StatusCode};
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use hyper::{client::conn::http1, Request};
use hyper_util::rt::TokioIo;
use marketweft_research_service::proto::{
    research_client::ResearchClient, SectorValuationQuery, UniverseReturnComparisonQuery,
    UniverseTotalReturnScreenQuery, UniverseValuationQuery,
};
use serde_json::{json, Value};
use support::{ResearchProcess, Settings, FORMULA_TOKEN, IO_DEADLINE, OPTIONS_TOKEN, SCREEN_TOKEN};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Error, Message},
};
use tonic::{transport::Endpoint, Code};

const ROUTE: &str = "/v1/universe/total-return";
const NET_ROUTE: &str = "/v1/universe/net-total-return";
const MEMBERSHIP: &str = include_str!("../../../crates/core/tests/fixtures/synthetic-universe.csv");
const PRICES: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-universe-total-return-prices.csv");
const CALENDAR: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-universe-total-return-calendar.csv"
);
const SPLITS: &str =
    include_str!("../../../crates/core/tests/fixtures/synthetic-universe-total-return-splits.csv");
const DIVIDENDS: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-universe-total-return-dividends.csv"
);

const NET_DIVIDENDS: &str = include_str!(
    "../../../crates/core/tests/fixtures/synthetic-universe-net-total-return-dividends.csv"
);

fn utc(time: &str) -> String {
    format!("2025-06-02T{time}Z")
}

fn second(time: &str) -> i64 {
    marketweft_core::parse_exact_utc(&utc(time)).unwrap()
}

fn query(effective: &str, known: &str) -> Value {
    json!({
        "membership_csv": MEMBERSHIP,
        "prices_csv": PRICES,
        "calendar_csv": CALENDAR,
        "splits_csv": SPLITS,
        "dividends_csv": DIVIDENDS,
        "currency": "USD",
        "baseline_at": utc("14:00:00"),
        "effective_at": utc(effective),
        "known_at": utc(known),
    })
}

async fn rest(
    server: &ResearchProcess,
    route: &str,
    token: Option<&str>,
    settings: &Value,
) -> (StatusCode, Vec<u8>) {
    timeout(IO_DEADLINE, async {
        let address = server.origin.strip_prefix("http://").unwrap();
        let socket = TcpStream::connect(address).await.unwrap();
        let (mut client, connection) = http1::handshake(TokioIo::new(socket)).await.unwrap();
        tokio::spawn(connection);
        let mut request = Request::post(route)
            .header("host", address)
            .header("content-type", "application/json");
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = client
            .send_request(request.body(Body::from(settings.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, body.to_vec())
    })
    .await
    .unwrap()
}

async fn page(server: &ResearchProcess, route: &str, query: &Value) -> (Value, Vec<u8>) {
    let (status, bytes) = rest(server, route, Some(SCREEN_TOKEN), query).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );
    (serde_json::from_slice(&bytes).unwrap(), bytes)
}

fn websocket_request(server: &ResearchProcess, route: &str, token: Option<&str>) -> Request<()> {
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

async fn frames(server: &ResearchProcess, route: &str, settings: &Value) -> Vec<Value> {
    let (mut stream, _) = timeout(
        IO_DEADLINE,
        connect_async(websocket_request(server, route, Some(SCREEN_TOKEN))),
    )
    .await
    .unwrap()
    .unwrap();
    stream
        .send(Message::Text(settings.to_string().into()))
        .await
        .unwrap();
    let mut result = Vec::new();
    loop {
        let message = timeout(IO_DEADLINE, stream.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        match message {
            Message::Text(text) => result.push(serde_json::from_str(&text).unwrap()),
            Message::Close(_) => return result,
            unexpected => panic!("Unexpected research frame: {unexpected:?}"),
        }
    }
}

fn grpc_request(
    settings: &Value,
    token: Option<&str>,
) -> tonic::Request<UniverseTotalReturnScreenQuery> {
    let mut request = tonic::Request::new(serde_json::from_value(settings.clone()).unwrap());
    if let Some(token) = token {
        request
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
    }
    request
}

#[tokio::test]
async fn rest_returns_membership_revisions_ties_and_exact_missing_evidence() {
    let server = ResearchProcess::start(Settings::default());
    let before = page(&server, ROUTE, &query("14:05:00", "14:05:00")).await.0;
    assert_eq!(before["total_rows"], 1);
    assert_eq!(before["rows"][0]["listing_id"], "ALFA-001");
    let added = page(&server, ROUTE, &query("14:10:00", "14:11:59")).await.0;
    assert_eq!(added["total_rows"], 2);
    let pending = &added["rows"][1];
    assert_eq!(pending["listing_id"], "BETA-001");
    assert_eq!(pending["status"], "missing-target");
    assert_eq!(pending["missing_close_at"], second("14:10:00"));
    assert_eq!(pending["baseline"]["ticks"], "50000000");
    assert!(
        pending["rank"].is_null() && pending["current"].is_null() && pending["window"].is_null()
    );

    let original_settings = query("14:10:00", "14:12:00");
    let (original, original_bytes) = page(&server, ROUTE, &original_settings).await;
    assert_eq!(original["universe"], "DEMO-BASKET");
    assert_eq!(original["currency"], "USD");
    assert_eq!(original["baseline_at"], utc("14:00:00"));
    assert_eq!(original["effective_at"], utc("14:10:00"));
    assert_eq!(original["known_at"], utc("14:12:00"));
    assert_eq!(
        original["rows"][0],
        json!({
            "listing_id": "BETA-001", "instrument": "DEMO:BETA", "membership_change_id": "BETA-JOIN",
            "membership_effective_at": second("14:10:00"), "membership_observed_at": second("14:05:00"),
            "rank": 1, "status": "complete", "missing_close_at": null,
            "baseline": {"ticks": "50000000", "observed_at": second("14:00:00")},
            "current": {"ticks": "28000000", "observed_at": second("14:12:00")},
            "window": {
                "index_ticks": "113000000000000", "percent_ticks": "13000000", "split_count": 1, "dividend_count": 1,
                "split_report_at": second("14:01:00"), "dividend_report_at": second("14:02:00")
            }
        })
    );
    let tied = page(&server, ROUTE, &query("14:10:00", "14:16:00")).await.0;
    assert_eq!(tied["rows"][0]["listing_id"], "ALFA-001");
    for row in tied["rows"].as_array().unwrap() {
        assert_eq!(row["rank"], 1);
        assert_eq!(row["window"]["percent_ticks"], "2000000");
    }
    let revised = page(&server, ROUTE, &query("14:10:00", "14:18:00")).await.0;
    assert_eq!(revised["rows"][0]["listing_id"], "BETA-001");
    assert_eq!(revised["rows"][0]["window"]["percent_ticks"], "4000000");
    assert_eq!(
        revised["rows"][0]["window"]["dividend_report_at"],
        second("14:18:00")
    );

    let prior = page(&server, ROUTE, &query("14:20:00", "14:24:59")).await.0;
    assert_eq!(prior["total_rows"], 2);
    assert_eq!(prior["rows"][0]["window"]["percent_ticks"], "11207921");
    let removed = page(&server, ROUTE, &query("14:20:00", "14:25:00")).await.0;
    assert_eq!(removed["total_rows"], 1);
    assert_eq!(removed["rows"][0]["listing_id"], "BETA-001");
    let gap = page(&server, ROUTE, &query("14:30:00", "14:34:59")).await.0;
    assert_eq!(gap["rows"][0]["status"], "missing-interior");
    assert_eq!(gap["rows"][0]["missing_close_at"], second("14:25:00"));
    assert_eq!(gap["rows"][0]["current"]["ticks"], "29000000");
    assert!(gap["rows"][0]["window"].is_null());
    let delisted = page(&server, ROUTE, &query("14:30:00", "14:35:00")).await.0;
    assert_eq!(delisted["rows"], json!([]));
    assert_eq!(delisted["total_rows"], 0);
    let reused = page(&server, ROUTE, &query("14:45:00", "14:45:00")).await.0;
    assert_eq!(reused["rows"][0]["listing_id"], "BETA-002");
    assert_eq!(reused["rows"][0]["status"], "missing-baseline");
    assert!(reused["rows"][0]["baseline"].is_null());
    assert_eq!(
        page(&server, ROUTE, &original_settings).await.1,
        original_bytes
    );
}

#[tokio::test]
async fn grpc_and_websocket_match_rest_across_cutoffs_and_resumed_pages() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    for (effective, known) in [
        ("14:05:00", "14:05:00"),
        ("14:10:00", "14:11:59"),
        ("14:10:00", "14:12:00"),
        ("14:10:00", "14:16:00"),
        ("14:10:00", "14:18:00"),
        ("14:20:00", "14:24:59"),
        ("14:20:00", "14:25:00"),
        ("14:30:00", "14:34:59"),
        ("14:30:00", "14:35:00"),
        ("14:45:00", "14:45:00"),
    ] {
        let mut settings = query(effective, known);
        settings["limit"] = json!(1);
        let expected_frames = frames(&server, ROUTE, &settings).await;
        let mut actual_frames = Vec::new();
        loop {
            let (rest_page, _) = page(&server, ROUTE, &settings).await;
            let grpc_page = grpc
                .screen_universe_total_return(grpc_request(&settings, Some(SCREEN_TOKEN)))
                .await
                .unwrap()
                .into_inner();
            assert_eq!(serde_json::to_value(grpc_page).unwrap(), rest_page);
            let next = rest_page["next_offset"].as_u64();
            actual_frames.push(json!({"type": "page", "page": rest_page}));
            let Some(next) = next else { break };
            settings["offset"] = json!(next);
        }
        assert_eq!(
            expected_frames, actual_frames,
            "effective {effective}, known {known}"
        );
        if actual_frames.len() > 1 {
            assert_eq!(frames(&server, ROUTE, &settings).await, actual_frames[1..]);
        }
    }
}

#[tokio::test]
async fn scope_and_validation_are_enforced_on_all_transports() {
    let server = ResearchProcess::start(Settings::default());
    let original = query("14:10:00", "14:12:00");
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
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
        assert_eq!(rest(&server, ROUTE, token, &original).await.0, http_status);
        assert!(
            matches!(timeout(IO_DEADLINE, connect_async(websocket_request(&server, ROUTE, token))).await.unwrap(),
            Err(Error::Http(response)) if response.status() == http_status)
        );
        let error = grpc
            .screen_universe_total_return(grpc_request(&original, token))
            .await
            .unwrap_err();
        assert_eq!(error.code(), grpc_status);
    }

    let mut wrong = original.clone();
    wrong["limit"] = json!(0);
    assert_eq!(
        rest(&server, ROUTE, Some(SCREEN_TOKEN), &wrong).await.0,
        StatusCode::BAD_REQUEST
    );
    let errors = frames(&server, ROUTE, &wrong).await;
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["type"], "error");
    assert_eq!(errors[0]["status"], 400);
    assert_eq!(
        grpc.screen_universe_total_return(grpc_request(&wrong, Some(SCREEN_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::InvalidArgument
    );

    wrong = original.clone();
    wrong["effective_at"] = json!(utc("14:10:01"));
    assert_eq!(
        rest(&server, ROUTE, Some(SCREEN_TOKEN), &wrong).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(frames(&server, ROUTE, &wrong).await[0]["status"], 422);
    assert_eq!(
        grpc.screen_universe_total_return(grpc_request(&wrong, Some(SCREEN_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::InvalidArgument
    );

    wrong = original.clone();
    wrong["price_path"] = json!("pricedata.csv");
    assert_eq!(
        rest(&server, ROUTE, Some(SCREEN_TOKEN), &wrong).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(frames(&server, ROUTE, &wrong).await[0]["status"], 400);
    wrong = original.clone();
    wrong["splits_csv"] = Value::Null;
    assert_eq!(
        rest(&server, ROUTE, Some(SCREEN_TOKEN), &wrong).await.0,
        StatusCode::BAD_REQUEST
    );

    let mut optional = original.clone();
    optional.as_object_mut().unwrap().remove("dividends_csv");
    optional["splits_csv"] = json!("");
    let price_only = page(&server, ROUTE, &optional).await.0;
    assert_eq!(
        price_only["rows"][1]["window"]["percent_ticks"],
        "-44000000"
    );
    let mut foreign = original.clone();
    foreign["dividends_csv"] = json!(DIVIDENDS.replace("USD", "EUR"));
    let report = page(&server, ROUTE, &foreign).await.0;
    assert_eq!(report["rows"][1]["status"], "currency-mismatch");
    assert!(report["rows"][1]["missing_close_at"].is_null());
    let mut past_end = original;
    past_end["offset"] = json!(5000);
    let report = page(&server, ROUTE, &past_end).await.0;
    assert_eq!(report["offset"], 5000);
    assert_eq!(report["total_rows"], 2);
    assert_eq!(report["rows"], json!([]));
    assert!(report["next_offset"].is_null());
}

#[tokio::test]
async fn wide_linked_index_and_signed_percentage_keep_exact_decimal_text() {
    let server = ResearchProcess::start(Settings::default());
    let mut settings = query("14:05:00", "14:05:00");
    settings["prices_csv"] = json!(concat!(
        "universe,listing_id,price_at,observed_at,close\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,0.000001\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,2000000000\n",
    ));
    let report = page(&server, ROUTE, &settings).await.0;
    let wide = &report["rows"][0]["window"];
    assert_eq!(wide["index_ticks"], (2 * 10_u128.pow(29)).to_string());
    assert_eq!(
        wide["percent_ticks"],
        ((2 * 10_i128.pow(15) - 1) * 100_000_000).to_string()
    );
    assert_eq!(
        frames(&server, ROUTE, &settings).await,
        [json!({"type": "page", "page": report})]
    );
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let typed = ResearchClient::new(channel)
        .screen_universe_total_return(grpc_request(&settings, Some(SCREEN_TOKEN)))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), report);
}

#[tokio::test]
async fn reported_net_ranks_and_withholding_evidence_match_across_transports() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let net_query = |effective, known| {
        let mut settings = query(effective, known);
        settings["dividends_csv"] = json!(NET_DIVIDENDS);
        settings
    };
    let original = net_query("14:10:00", "14:12:00");
    let (pending, original_bytes) = page(&server, NET_ROUTE, &original).await;
    let row = &pending["rows"][1];
    assert_eq!(row["listing_id"], "BETA-001");
    assert_eq!(row["status"], "missing-withholding");
    assert_eq!(row["missing_withholding_at"], second("14:10:00"));
    assert_eq!(row["current"]["ticks"], "28000000");
    assert!(row["rank"].is_null() && row["window"].is_null() && row["missing_close_at"].is_null());
    let gross = page(&server, ROUTE, &original).await.0;
    assert_eq!(gross["rows"][0]["window"]["percent_ticks"], "13000000");
    assert!(gross["rows"][0].get("missing_withholding_at").is_none());

    for (effective, known, listings, beta_status, beta_percent, beta_rank) in [
        ("14:05:00", "14:05:00", &["ALFA-001"][..], None, None, None),
        (
            "14:10:00",
            "14:11:59",
            &["ALFA-001", "BETA-001"][..],
            Some("missing-target"),
            None,
            None,
        ),
        (
            "14:10:00",
            "14:12:00",
            &["ALFA-001", "BETA-001"][..],
            Some("missing-withholding"),
            None,
            None,
        ),
        (
            "14:10:00",
            "14:13:00",
            &["BETA-001", "ALFA-001"][..],
            Some("complete"),
            Some("12600000"),
            Some(1),
        ),
        (
            "14:10:00",
            "14:16:00",
            &["ALFA-001", "BETA-001"][..],
            Some("complete"),
            Some("2000000"),
            Some(1),
        ),
        (
            "14:10:00",
            "14:18:00",
            &["ALFA-001", "BETA-001"][..],
            Some("complete"),
            Some("1600000"),
            Some(2),
        ),
        (
            "14:10:00",
            "14:19:00",
            &["ALFA-001", "BETA-001"][..],
            Some("complete"),
            Some("1000000"),
            Some(2),
        ),
        (
            "14:10:00",
            "14:21:00",
            &["ALFA-001", "BETA-001"][..],
            Some("missing-withholding"),
            None,
            None,
        ),
        (
            "14:10:00",
            "14:23:00",
            &["BETA-001", "ALFA-001"][..],
            Some("complete"),
            Some("3400000"),
            Some(1),
        ),
        (
            "14:20:00",
            "14:24:59",
            &["BETA-001", "ALFA-001"][..],
            Some("complete"),
            None,
            Some(1),
        ),
        (
            "14:20:00",
            "14:25:00",
            &["BETA-001"][..],
            Some("complete"),
            None,
            Some(1),
        ),
        (
            "14:30:00",
            "14:34:59",
            &["BETA-001"][..],
            Some("missing-interior"),
            None,
            None,
        ),
        ("14:30:00", "14:35:00", &[][..], None, None, None),
        ("14:45:00", "14:45:00", &["BETA-002"][..], None, None, None),
    ] {
        let mut settings = net_query(effective, known);
        settings["limit"] = json!(1);
        let stream = frames(&server, NET_ROUTE, &settings).await;
        let mut expected_frames = Vec::new();
        let mut actual_listings = Vec::new();
        loop {
            let (rest_page, _) = page(&server, NET_ROUTE, &settings).await;
            let typed = grpc
                .screen_universe_net_total_return(grpc_request(&settings, Some(SCREEN_TOKEN)))
                .await
                .unwrap()
                .into_inner();
            assert_eq!(serde_json::to_value(&typed).unwrap(), rest_page);
            for row in typed.rows {
                if row.listing_id == "BETA-001" {
                    assert_eq!(Some(row.status.as_str()), beta_status);
                    assert_eq!(row.rank, beta_rank);
                    let missing = (row.status == "missing-withholding").then(|| second("14:10:00"));
                    assert_eq!(row.missing_withholding_at, missing);
                    if let Some(percent) = beta_percent {
                        assert_eq!(row.window.as_ref().unwrap().percent_ticks, percent);
                    }
                    if row.status == "missing-interior" {
                        assert_eq!(row.missing_close_at, Some(second("14:25:00")));
                    }
                    if known == "14:18:00" {
                        assert_eq!(row.window.unwrap().dividend_report_at, Some(second(known)));
                    }
                }
                actual_listings.push(row.listing_id);
            }
            expected_frames.push(json!({"type": "page", "page": rest_page}));
            let Some(next) = typed.next_offset else { break };
            settings["offset"] = json!(next);
        }
        assert_eq!(
            actual_listings, listings,
            "effective {effective}, known {known}"
        );
        assert_eq!(stream, expected_frames);
        if stream.len() > 1 {
            assert_eq!(frames(&server, NET_ROUTE, &settings).await, stream[1..]);
        }
    }
    assert_eq!(page(&server, NET_ROUTE, &original).await.1, original_bytes);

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
            rest(&server, NET_ROUTE, token, &original).await.0,
            http_status
        );
        assert!(
            matches!(timeout(IO_DEADLINE, connect_async(websocket_request(&server, NET_ROUTE, token))).await.unwrap(),
            Err(Error::Http(response)) if response.status() == http_status)
        );
        assert_eq!(
            grpc.screen_universe_net_total_return(grpc_request(&original, token))
                .await
                .unwrap_err()
                .code(),
            grpc_status
        );
    }
    let mut bad = original;
    bad["limit"] = json!(0);
    assert_eq!(
        rest(&server, NET_ROUTE, Some(SCREEN_TOKEN), &bad).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(frames(&server, NET_ROUTE, &bad).await[0]["status"], 400);
    assert_eq!(
        grpc.screen_universe_net_total_return(grpc_request(&bad, Some(SCREEN_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::InvalidArgument
    );
}

#[tokio::test]
async fn linked_close_withdrawal_survives_resumed_pages_and_clears_on_replacement() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    for route in [ROUTE, NET_ROUTE] {
        let mut settings = query("14:20:00", "14:23:00");
        settings["prices_csv"] = json!(include_str!(
            "../../../crates/core/tests/fixtures/synthetic-universe-close-withdrawals.csv"
        ));
        settings.as_object_mut().unwrap().remove("splits_csv");
        settings.as_object_mut().unwrap().remove("dividends_csv");
        settings["limit"] = json!(1);
        settings["offset"] = json!(1);
        let withdrawn = page(&server, route, &settings).await.0;
        let beta = &withdrawn["rows"][0];
        assert_eq!(beta["listing_id"], "BETA-001");
        assert_eq!(beta["status"], "missing-interior");
        assert_eq!(beta["missing_close_at"], second("14:10:00"));
        assert_eq!(beta["missing_close_withdrawn_at"], second("14:23:00"));
        assert!(beta["rank"].is_null());
        assert!(beta.get("missing_withholding_at").is_none());
        let request = grpc_request(&settings, Some(SCREEN_TOKEN));
        let typed = if route == ROUTE {
            grpc.screen_universe_total_return(request).await
        } else {
            grpc.screen_universe_net_total_return(request).await
        }
        .unwrap()
        .into_inner();
        assert_eq!(serde_json::to_value(typed).unwrap(), withdrawn);
        assert_eq!(
            frames(&server, route, &settings).await,
            [json!({"type": "page", "page": withdrawn})]
        );
        settings["known_at"] = json!(utc("14:24:00"));
        settings["offset"] = json!(0);
        let restored = page(&server, route, &settings).await.0;
        assert_eq!(restored["rows"][0]["listing_id"], "BETA-001");
        assert_eq!(restored["rows"][0]["window"]["percent_ticks"], "5882353");
        assert!(restored["rows"][0]
            .get("missing_close_withdrawn_at")
            .is_none());
    }
}

#[tokio::test]
async fn linked_rank_comparison_matches_rest_websocket_and_grpc_at_resumed_offsets() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    for net in [false, true] {
        let route = if net {
            "/v1/universe/net-total-return-comparison"
        } else {
            "/v1/universe/total-return-comparison"
        };
        let mut settings = json!({
            "membership_csv": MEMBERSHIP,
            "prices_csv": if net { PRICES } else { include_str!("../../../crates/core/tests/fixtures/synthetic-universe-close-withdrawals.csv") },
            "calendar_csv": CALENDAR, "currency": "USD", "baseline_at": utc("14:00:00"),
            "before_effective_at": utc(if net { "14:10:00" } else { "14:20:00" }),
            "after_effective_at": utc(if net { "14:10:00" } else { "14:20:00" }),
            "before_known_at": utc(if net { "14:13:00" } else { "14:22:59" }),
            "after_known_at": utc(if net { "14:18:00" } else { "14:23:00" }),
            "limit": 1,
        });
        if net {
            settings["splits_csv"] = json!(SPLITS);
            settings["dividends_csv"] = json!(NET_DIVIDENDS);
        }
        assert_eq!(
            rest(&server, route, Some(FORMULA_TOKEN), &settings).await.0,
            StatusCode::FORBIDDEN
        );
        let stream = frames(&server, route, &settings).await;
        assert_eq!(stream.len(), 2);
        let first = page(&server, route, &settings).await.0;
        assert_eq!(first, stream[0]["page"]);
        settings["offset"] = first["next_offset"].clone();
        let resumed = page(&server, route, &settings).await.0;
        assert_eq!(resumed, stream[1]["page"]);
        assert_eq!(frames(&server, route, &settings).await, stream[1..]);
        let mut request = tonic::Request::new(
            serde_json::from_value::<UniverseReturnComparisonQuery>(settings.clone()).unwrap(),
        );
        request.metadata_mut().insert(
            "authorization",
            format!("Bearer {SCREEN_TOKEN}").parse().unwrap(),
        );
        let actual = if net {
            grpc.compare_universe_net_total_return_ranks(request).await
        } else {
            grpc.compare_universe_total_return_ranks(request).await
        }
        .unwrap()
        .into_inner();
        assert_eq!(serde_json::to_value(actual).unwrap(), resumed);
        let beta = &resumed["rows"][0];
        assert_eq!(beta["listing_id"], "BETA-001");
        assert_eq!(beta["before"]["ranking"]["rank"], 1);
        assert!(resumed["next_offset"].is_null());
        if net {
            assert_eq!(beta["after"]["ranking"]["rank"], 2);
            assert_eq!(beta["return_change_ticks"], "-11000000");
            assert_eq!(beta["rank_move"], -1);
        } else {
            assert_eq!(
                beta["after"]["ranking"]["missing_close_withdrawn_at"],
                second("14:23:00")
            );
            assert_eq!(
                beta["after"]["ranking"]["missing_close_at"],
                second("14:10:00")
            );
            assert!(beta["return_change_ticks"].is_null());
        }
    }
}

#[tokio::test]
async fn valuation_preserves_missing_caps_and_exact_ranks_across_resumed_transports() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let route = "/v1/universe/valuation";
    let mut settings = json!({
        "membership_csv": MEMBERSHIP,
        "issuer_links_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-valuation-links.csv"),
        "filings_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-valuation-filings.csv"),
        "capitalization_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-valuation-market-caps.csv"),
        "effective_at": utc("14:20:00"), "known_at": utc("14:23:00"),
        "metric": "price-earnings", "basis": "annual", "limit": 1,
    });
    assert_eq!(
        rest(&server, route, Some(FORMULA_TOKEN), &settings).await.0,
        StatusCode::FORBIDDEN
    );
    let expected = frames(&server, route, &settings).await;
    assert_eq!(expected.len(), 2);
    for offset in [0, 1] {
        settings["offset"] = json!(offset);
        let rest_page = page(&server, route, &settings).await.0;
        assert_eq!(expected[offset]["page"], rest_page);
        let mut request = tonic::Request::new(
            serde_json::from_value::<UniverseValuationQuery>(settings.clone()).unwrap(),
        );
        request.metadata_mut().insert(
            "authorization",
            format!("Bearer {SCREEN_TOKEN}").parse().unwrap(),
        );
        let typed = grpc
            .screen_universe_valuation(request)
            .await
            .unwrap()
            .into_inner();
        assert_eq!(serde_json::to_value(typed).unwrap(), rest_page);
        assert_eq!(rest_page["rows"][0]["multiple_ticks"], "15000000");
        assert_eq!(rest_page["rows"][0]["rank"], 1);
    }
    assert_eq!(frames(&server, route, &settings).await, expected[1..]);
    settings["effective_at"] = json!(utc("14:10:00"));
    settings["known_at"] = json!(utc("14:11:59"));
    let beta = &page(&server, route, &settings).await.0["rows"][0];
    assert_eq!(beta["status"], "missing-cap");
    assert_eq!(beta["filings"][0]["source_id"], "BETA-FY24");
    assert!(beta["market_cap"].is_null());
    settings["effective_at"] = json!(utc("14:20:00"));
    settings["known_at"] = json!(utc("14:25:00"));
    settings["offset"] = json!(0);
    let after = page(&server, route, &settings).await.0;
    assert_eq!(after["total_rows"], 1);
    assert_eq!(after["rows"][0]["listing_id"], "BETA-001");
}

#[tokio::test]
async fn sector_valuation_retains_peer_ranks_and_full_median_on_resumed_pages() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut grpc = ResearchClient::new(channel);
    let route = "/v1/universe/sector-valuation";
    let mut settings = json!({
        "membership_csv": MEMBERSHIP,
        "issuer_links_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-valuation-links.csv"),
        "filings_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-valuation-filings.csv"),
        "capitalization_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-valuation-market-caps.csv"),
        "sectors_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-universe-sectors.csv"),
        "effective_at": utc("14:10:00"), "known_at": utc("14:16:00"),
        "metric": "price-earnings", "basis": "annual", "limit": 1,
    });
    assert_eq!(
        rest(&server, route, Some(FORMULA_TOKEN), &settings).await.0,
        StatusCode::FORBIDDEN
    );
    let expected = frames(&server, route, &settings).await;
    assert_eq!(expected.len(), 2);
    for offset in [0, 1] {
        settings["offset"] = json!(offset);
        let rest_page = page(&server, route, &settings).await.0;
        assert_eq!(expected[offset]["page"], rest_page);
        let mut request = tonic::Request::new(
            serde_json::from_value::<SectorValuationQuery>(settings.clone()).unwrap(),
        );
        request.metadata_mut().insert(
            "authorization",
            format!("Bearer {SCREEN_TOKEN}").parse().unwrap(),
        );
        let typed = grpc
            .screen_sector_valuation(request)
            .await
            .unwrap()
            .into_inner();
        assert_eq!(serde_json::to_value(typed).unwrap(), rest_page);
        let group = &rest_page["groups"][0];
        assert_eq!(group["member_count"], 2);
        assert_eq!(group["covered_count"], 2);
        assert_eq!(group["median_ticks"], "9500000");
        assert_eq!(group["listings"][0]["sector_rank"], offset + 1);
    }
    assert_eq!(frames(&server, route, &settings).await, expected[1..]);
    settings["offset"] = json!(0);
    settings["known_at"] = json!(utc("14:11:59"));
    let no_cap = page(&server, route, &settings).await.0;
    let group = &no_cap["groups"][0];
    assert_eq!(group["sector"], "Financials");
    assert_eq!(group["covered_count"], 0);
    assert!(group["median_ticks"].is_null());
    assert_eq!(group["listings"][0]["ranking"]["status"], "missing-cap");
}
