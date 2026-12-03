mod support;

use axum::{body::Body, http::StatusCode};
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use hyper::{client::conn::http1, Request};
use hyper_util::rt::TokioIo;
use marketweft_research_service::proto::research_client::ResearchClient;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use support::{ResearchProcess, Settings, FORMULA_TOKEN, IO_DEADLINE, SCREEN_TOKEN};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Error, Message},
};
use tonic::{transport::Endpoint, Code};

const ROUTE: &str = "/v1/session-total-returns/compare";
const NET_ROUTE: &str = "/v1/session-net-total-returns/compare";
const OBSERVED: &str = "/v1/session-total-returns/observed";
const NET_OBSERVED: &str = "/v1/session-net-total-returns/observed";
const ORIGINAL: &str = "2025-06-03T14:01:30Z";
const PRIMARY_REVISION: &str = "2025-06-04T14:00:15Z";
const BENCHMARK_REVISION: &str = "2025-06-04T14:01:00Z";
const COMPLETE: &str = "2025-06-09T14:02:00Z";
const FIRST_PRICE: &str = "2025-06-03T14:01:40Z";
const CORRECTED_PRICE: &str = "2025-06-03T14:01:50Z";
const WITHDRAWN_PRICE: &str = "2025-06-03T14:02:00Z";
const REPLACED_PRICE: &str = "2025-06-03T14:02:10Z";

fn query(known_at: &str) -> Value {
    json!({
        "calendar_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-sessions.csv"),
        "currency": "USD",
        "interval_seconds": 60,
        "known_at": known_at,
        "series": {
            "instrument": "DEMO:TOTAL",
            "bars_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-bars.csv"),
            "splits_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-splits.csv"),
            "dividends_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-dividends.csv"),
        },
        "benchmark": {
            "instrument": "DEMO:BENCHMARK",
            "bars_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-benchmark-bars.csv"),
            "dividends_csv": include_str!("../../../crates/core/tests/fixtures/synthetic-total-return-benchmark-dividends.csv"),
        },
    })
}

fn observed_query(known_at: &str) -> Value {
    let mut settings = query(known_at);
    for (leg, csv) in [
        (
            "series",
            include_str!(
                "../../../crates/core/tests/fixtures/synthetic-total-return-provider-series.csv"
            ),
        ),
        (
            "benchmark",
            include_str!(
                "../../../crates/core/tests/fixtures/synthetic-total-return-provider-benchmark.csv"
            ),
        ),
    ] {
        settings[leg].as_object_mut().unwrap().remove("bars_csv");
        settings[leg]["price_kind"] = json!("provider");
        settings[leg]["prices_csv"] = json!(csv);
    }
    settings
}

fn net_query(known_at: &str) -> Value {
    let mut settings = query(known_at);
    settings["series"]["dividends_csv"] = json!(include_str!(
        "../../../crates/core/tests/fixtures/synthetic-session-net-total-return-dividends.csv"
    ));
    settings["benchmark"]["dividends_csv"] = json!(include_str!(
        "../../../crates/core/tests/fixtures/synthetic-session-net-total-return-benchmark-dividends.csv"
    ));
    settings["limit"] = json!(2);
    settings
}

fn net_observed_query(known_at: &str) -> Value {
    let mut settings = observed_query(known_at);
    let net = net_query(known_at);
    settings["series"]["dividends_csv"] = net["series"]["dividends_csv"].clone();
    settings["benchmark"]["dividends_csv"] = net["benchmark"]["dividends_csv"].clone();
    settings
}

async fn rest(
    server: &ResearchProcess,
    route: &str,
    token: Option<&str>,
    query: &Value,
) -> (StatusCode, Vec<u8>) {
    timeout(IO_DEADLINE, async {
        let address = server.origin.strip_prefix("http://").unwrap();
        let socket = TcpStream::connect(address).await.unwrap();
        let (mut sender, connection) = http1::handshake(TokioIo::new(socket)).await.unwrap();
        tokio::spawn(connection);
        let mut request = Request::post(route)
            .header("host", address)
            .header("content-type", "application/json");
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = sender
            .send_request(request.body(Body::from(query.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, body.to_vec())
    })
    .await
    .unwrap()
}

async fn authorized_rest(server: &ResearchProcess, route: &str, query: &Value) -> (Value, Vec<u8>) {
    let (status, body) = rest(server, route, Some(SCREEN_TOKEN), query).await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    (serde_json::from_slice(&body).unwrap(), body)
}

fn grpc<T: DeserializeOwned>(query: &Value, token: Option<&str>) -> tonic::Request<T> {
    let mut request = tonic::Request::new(serde_json::from_value(query.clone()).unwrap());
    if let Some(token) = token {
        request
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
    }
    request
}

fn stream_request(server: &ResearchProcess, route: &str, token: &str) -> Request<()> {
    let address = server.origin.replace("http://", "ws://");
    let mut request = format!("{address}{route}/stream")
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert("authorization", format!("Bearer {token}").parse().unwrap());
    request
}

#[tokio::test]
async fn observed_rest_replays_provider_arrivals_and_retains_withdrawn_evidence() {
    let server = ResearchProcess::start(Settings::default());
    let settings = observed_query(FIRST_PRICE);
    assert_eq!(
        rest(&server, OBSERVED, None, &settings).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        rest(&server, OBSERVED, Some(FORMULA_TOKEN), &settings)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let at = |value| marketweft_core::parse_exact_utc(value).unwrap();
    let early = authorized_rest(&server, OBSERVED, &observed_query("2025-06-03T14:01:29Z"))
        .await
        .0;
    assert_eq!(early["total_rows"], 1);
    let late = authorized_rest(&server, OBSERVED, &observed_query(ORIGINAL))
        .await
        .0;
    assert_eq!(
        late["rows"][1]["series"]["total_return"]["status"],
        "missing-close"
    );
    assert!(late["rows"][1]["series"]["current_price_observation"].is_null());
    assert_eq!(
        late["rows"][1]["benchmark"]["total_return"]["closed_at"],
        at(ORIGINAL)
    );
    assert_eq!(
        late["rows"][1]["benchmark"]["current_price_observation"]["observed_at"],
        at("2025-06-03T14:01:20Z")
    );
    let (original, original_bytes) = authorized_rest(&server, OBSERVED, &settings).await;
    let observed = &original["rows"][1]["series"]["current_price_observation"];
    assert_eq!(
        *observed,
        json!({"bar_at": at("2025-06-03T14:01:00Z"), "observed_at": at(FIRST_PRICE), "action": "upsert"})
    );
    assert_eq!(original["rows"][1]["active_percent"], "250000");
    let (corrected, _) = authorized_rest(&server, OBSERVED, &observed_query(CORRECTED_PRICE)).await;
    assert_eq!(corrected["rows"][1]["active_percent"], "1250000");
    assert_eq!(
        corrected["rows"][1]["benchmark"],
        original["rows"][1]["benchmark"]
    );
    let (withdrawn, _) = authorized_rest(&server, OBSERVED, &observed_query(WITHDRAWN_PRICE)).await;
    let row = &withdrawn["rows"][1];
    assert!(row["active_percent"].is_null());
    assert!(row["benchmark"]["total_return"]["current"].is_null());
    assert_eq!(
        row["benchmark"]["current_price_observation"]["action"],
        "withdraw"
    );
    assert_eq!(
        row["benchmark"]["current_price_observation"]["observed_at"],
        at(WITHDRAWN_PRICE)
    );
    let (restored, _) = authorized_rest(&server, OBSERVED, &observed_query(REPLACED_PRICE)).await;
    assert_eq!(restored["rows"][1]["active_percent"], "750000");
    assert_eq!(
        authorized_rest(&server, OBSERVED, &settings).await.1,
        original_bytes
    );

    let mut single = settings.clone();
    single.as_object_mut().unwrap().remove("benchmark");
    let (single, _) = authorized_rest(&server, OBSERVED, &single).await;
    assert!(single["benchmark_instrument"].is_null());
    assert!(single["rows"][1]["active_percent"].is_null());
    assert_eq!(single["rows"][1]["series"], original["rows"][1]["series"]);
    let mut mixed = observed_query(REPLACED_PRICE);
    mixed["series"]["price_kind"] = json!("raw");
    mixed["series"]["prices_csv"] = query(REPLACED_PRICE)["series"]["bars_csv"].clone();
    let (mixed, _) = authorized_rest(&server, OBSERVED, &mixed).await;
    assert_eq!(mixed["rows"][1]["active_percent"], "-250000");
    assert!(mixed["rows"][1]["series"]["current_price_observation"].is_null());

    for (field, invalid, status) in [
        ("price_kind", json!("snapshot"), StatusCode::BAD_REQUEST),
        ("prices_path", json!("history.csv"), StatusCode::BAD_REQUEST),
        (
            "instrument",
            json!("DEMO:OTHER"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        ("splits_csv", Value::Null, StatusCode::BAD_REQUEST),
    ] {
        let mut malformed = settings.clone();
        malformed["series"][field] = invalid;
        assert_eq!(
            rest(&server, OBSERVED, Some(SCREEN_TOKEN), &malformed)
                .await
                .0,
            status
        );
    }
    let mut malformed = settings;
    malformed["benchmark"] = Value::Null;
    assert_eq!(
        rest(&server, OBSERVED, Some(SCREEN_TOKEN), &malformed)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn observed_websocket_and_grpc_match_each_rest_cutoff_and_replay_offset() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut client = ResearchClient::new(channel);
    let first = observed_query(FIRST_PRICE);
    assert_eq!(
        client
            .get_observed_session_total_returns(grpc(&first, None))
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .get_observed_session_total_returns(grpc(&first, Some(FORMULA_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    assert!(
        matches!(connect_async(stream_request(&server, OBSERVED, FORMULA_TOKEN)).await,
        Err(Error::Http(response)) if response.status() == StatusCode::FORBIDDEN)
    );

    let mut initial = first;
    initial["limit"] = json!(1);
    let (page, _) = authorized_rest(&server, OBSERVED, &initial).await;
    assert_eq!(page["next_offset"], 1);
    let (mut stream, _) = connect_async(stream_request(&server, OBSERVED, SCREEN_TOKEN))
        .await
        .unwrap();
    stream
        .send(Message::Text(initial.to_string().into()))
        .await
        .unwrap();
    let frame = timeout(IO_DEADLINE, stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(frame.to_text().unwrap()).unwrap(),
        json!({"type": "page", "page": page})
    );
    drop(stream);

    for known in [
        ORIGINAL,
        FIRST_PRICE,
        CORRECTED_PRICE,
        WITHDRAWN_PRICE,
        REPLACED_PRICE,
        FIRST_PRICE,
    ] {
        let mut settings = observed_query(known);
        settings["limit"] = json!(1);
        settings["offset"] = page["next_offset"].clone();
        let (expected, _) = authorized_rest(&server, OBSERVED, &settings).await;
        assert!(expected["next_offset"].is_null());
        for leg in ["series", "benchmark"] {
            assert_eq!(
                expected["rows"][0][leg]["prior_price_observation"],
                page["rows"][0][leg]["current_price_observation"],
            );
        }
        let actual = client
            .get_observed_session_total_returns(grpc(&settings, Some(SCREEN_TOKEN)))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(serde_json::to_value(actual).unwrap(), expected);
        let (mut resumed, _) = connect_async(stream_request(&server, OBSERVED, SCREEN_TOKEN))
            .await
            .unwrap();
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
            json!({"type": "page", "page": expected})
        );
        let end = timeout(IO_DEADLINE, resumed.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(matches!(end, Message::Close(_)));
    }
}

#[tokio::test]
async fn rest_reconstructs_independent_observations_and_rejects_ambiguous_inputs() {
    let server = ResearchProcess::start(Settings::default());
    let request = query(ORIGINAL);
    assert_eq!(
        rest(&server, ROUTE, None, &request).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        rest(&server, ROUTE, Some(FORMULA_TOKEN), &request).await.0,
        StatusCode::FORBIDDEN
    );
    let (empty, _) = authorized_rest(&server, ROUTE, &query("2025-06-02T14:01:59Z")).await;
    assert_eq!(empty["total_rows"], 0);
    assert_eq!(empty["rows"], json!([]));
    let (early, _) = authorized_rest(&server, ROUTE, &query("2025-06-03T14:01:29Z")).await;
    assert_eq!(early["total_rows"], 1);
    let (original, original_bytes) = authorized_rest(&server, ROUTE, &request).await;
    assert_eq!(original["series_instrument"], "DEMO:TOTAL");
    assert_eq!(original["benchmark_instrument"], "DEMO:BENCHMARK");
    assert_eq!(original["total_rows"], 2);
    assert!(original["rows"][0]["active_percent"].is_null());
    let row = &original["rows"][1];
    assert_eq!(row["series"]["split_numerator"], "2");
    assert_eq!(row["series"]["cash_ticks"], "3000000");
    assert_eq!(row["series"]["index_ticks"], "101000000");
    assert_eq!(row["benchmark"]["cash_ticks"], "500000");
    assert_eq!(row["benchmark"]["index_ticks"], "100750000");
    assert_eq!(row["active_percent"], "250000");

    let (series, _) = authorized_rest(&server, ROUTE, &query(PRIMARY_REVISION)).await;
    assert_eq!(series["rows"][1]["series"]["cash_ticks"], "3500000");
    assert_eq!(series["rows"][1]["benchmark"], row["benchmark"]);
    assert_eq!(series["rows"][1]["active_percent"], "750000");
    let (benchmark, _) = authorized_rest(&server, ROUTE, &query(BENCHMARK_REVISION)).await;
    assert_eq!(benchmark["rows"][1]["series"], series["rows"][1]["series"]);
    assert_eq!(benchmark["rows"][1]["benchmark"]["cash_ticks"], "2500000");
    assert_eq!(benchmark["rows"][1]["active_percent"], "-250000");
    assert_eq!(
        authorized_rest(&server, ROUTE, &request).await.1,
        original_bytes
    );

    let mut missing = request.clone();
    missing.as_object_mut().unwrap().remove("benchmark");
    let mut duplicate = request.clone();
    duplicate["benchmark"]["instrument"] = json!("DEMO:TOTAL");
    let mut unexpected = request.clone();
    unexpected["benchmark"]["bars_path"] = json!("data.csv");
    let mut null_action = request.clone();
    null_action["series"]["splits_csv"] = Value::Null;
    let mut invalid_limit = request.clone();
    invalid_limit["limit"] = json!(1001);
    let mut invalid_offset = request.clone();
    invalid_offset["offset"] = json!(10001);
    for (invalid, status) in [
        (missing, StatusCode::BAD_REQUEST),
        (duplicate, StatusCode::UNPROCESSABLE_ENTITY),
        (unexpected, StatusCode::BAD_REQUEST),
        (null_action, StatusCode::BAD_REQUEST),
        (invalid_limit, StatusCode::BAD_REQUEST),
        (invalid_offset, StatusCode::BAD_REQUEST),
    ] {
        assert_eq!(
            rest(&server, ROUTE, Some(SCREEN_TOKEN), &invalid).await.0,
            status
        );
    }
}

#[tokio::test]
async fn websocket_and_grpc_resume_the_same_pages_as_rest() {
    let server = ResearchProcess::start(Settings::default());
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut client = ResearchClient::new(channel);
    let mut settings = query(COMPLETE);
    settings["limit"] = json!(2);
    assert_eq!(
        client
            .compare_session_total_returns(grpc(&settings, None))
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    assert_eq!(
        client
            .compare_session_total_returns(grpc(&settings, Some(FORMULA_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    assert!(matches!(
        connect_async(stream_request(&server, ROUTE, FORMULA_TOKEN)).await,
        Err(Error::Http(response)) if response.status() == StatusCode::FORBIDDEN
    ));

    let mut pages = Vec::new();
    for offset in [0, 2, 4] {
        settings["offset"] = json!(offset);
        let (rest, _) = authorized_rest(&server, ROUTE, &settings).await;
        let typed = client
            .compare_session_total_returns(grpc(&settings, Some(SCREEN_TOKEN)))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(serde_json::to_value(typed).unwrap(), rest);
        pages.push(rest);
    }
    assert_eq!(pages[0]["next_offset"], 2);
    assert_eq!(pages[1]["next_offset"], 4);
    assert!(pages[2]["next_offset"].is_null());
    assert_eq!(pages[0]["rows"][1]["active_percent"], "-250000");
    assert_eq!(pages[1]["rows"][0]["series"]["index_ticks"], "113928571");
    assert!(pages[1]["rows"][0]["benchmark"]["index_ticks"].is_string());
    assert_eq!(pages[1]["rows"][1]["series"]["status"], "missing-close");
    assert!(pages[1]["rows"][1]["active_percent"].is_null());
    assert_eq!(pages[2]["rows"][0]["benchmark"]["status"], "missing-close");
    assert!(pages[2]["rows"][0]["active_percent"].is_null());
    assert_eq!(pages[2]["rows"][1]["series"]["percent"], "5000000");
    assert_eq!(pages[2]["rows"][1]["benchmark"]["status"], "missing-prior");
    assert!(pages[2]["rows"][1]["active_percent"].is_null());

    settings["offset"] = pages[0]["next_offset"].clone();
    let (mut resumed, _) = connect_async(stream_request(&server, ROUTE, SCREEN_TOKEN))
        .await
        .unwrap();
    resumed
        .send(Message::Text(settings.to_string().into()))
        .await
        .unwrap();
    for page in &pages[1..] {
        let frame = timeout(IO_DEADLINE, resumed.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let response: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
        assert_eq!(response, json!({"type": "page", "page": page}));
    }
    let end = timeout(IO_DEADLINE, resumed.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(matches!(end, Message::Close(_)));
}

#[tokio::test]
async fn net_benchmark_replays_both_withholding_histories_and_matches_resumed_pages() {
    let server = ResearchProcess::start(Settings::default());
    let first_query = net_query(ORIGINAL);
    assert_eq!(
        rest(&server, NET_ROUTE, Some(FORMULA_TOKEN), &first_query)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert!(matches!(
        connect_async(stream_request(&server, NET_ROUTE, FORMULA_TOKEN)).await,
        Err(Error::Http(response)) if response.status() == StatusCode::FORBIDDEN
    ));
    let (first, bytes) = authorized_rest(&server, NET_ROUTE, &first_query).await;
    assert_eq!(first["rows"][1]["series"]["status"], "missing-withholding");
    assert_eq!(first["rows"][1]["benchmark"]["cash_ticks"], "200000");
    assert!(first["rows"][1]["active_percent"].is_null());
    let (primary, _) = authorized_rest(&server, NET_ROUTE, &net_query(PRIMARY_REVISION)).await;
    assert_eq!(primary["rows"][1]["active_percent"], "400000");
    let (gap, _) = authorized_rest(&server, NET_ROUTE, &net_query(BENCHMARK_REVISION)).await;
    assert_eq!(gap["rows"][1]["series"]["index_ticks"], "101500000");
    assert_eq!(gap["rows"][1]["benchmark"]["status"], "missing-withholding");
    assert!(gap["rows"][1]["active_percent"].is_null());
    let (recovered, _) =
        authorized_rest(&server, NET_ROUTE, &net_query("2025-06-04T14:02:00Z")).await;
    assert_eq!(recovered["rows"][1]["active_percent"], "0");
    assert_eq!(
        authorized_rest(&server, NET_ROUTE, &first_query).await.1,
        bytes
    );

    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut client = ResearchClient::new(channel);
    let mut complete = net_query(COMPLETE);
    let (head, _) = authorized_rest(&server, NET_ROUTE, &complete).await;
    assert_eq!(head["rows"][1]["active_percent"], "-1000000");
    complete["offset"] = head["next_offset"].clone();
    let (next, _) = authorized_rest(&server, NET_ROUTE, &complete).await;
    assert_eq!(next["rows"][1]["series"]["status"], "missing-close");
    assert!(next["rows"][1]["active_percent"].is_null());
    assert_eq!(
        client
            .compare_session_net_total_returns(grpc(&complete, Some(FORMULA_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .compare_session_net_total_returns(grpc(&complete, Some(SCREEN_TOKEN)))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), next);
    let (mut stream, _) = connect_async(stream_request(&server, NET_ROUTE, SCREEN_TOKEN))
        .await
        .unwrap();
    stream
        .send(Message::Text(complete.to_string().into()))
        .await
        .unwrap();
    let frame = timeout(IO_DEADLINE, stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let page: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
    assert_eq!(page, json!({"type": "page", "page": next}));
}

#[tokio::test]
async fn observed_net_returns_match_rest_stream_resume_and_typed_rpc() {
    let server = ResearchProcess::start(Settings::default());
    let initial_query = net_observed_query(FIRST_PRICE);
    assert_eq!(
        rest(&server, NET_OBSERVED, Some(FORMULA_TOKEN), &initial_query)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let (initial, initial_bytes) = authorized_rest(&server, NET_OBSERVED, &initial_query).await;
    let initial_row = &initial["rows"][1];
    assert_eq!(
        initial_row["series"]["total_return"]["status"],
        "missing-withholding"
    );
    assert_eq!(
        initial_row["series"]["total_return"]["current"]["ticks"],
        "49000000"
    );
    let (withdrawn, _) =
        authorized_rest(&server, NET_OBSERVED, &net_observed_query(WITHDRAWN_PRICE)).await;
    assert_eq!(
        withdrawn["rows"][1]["benchmark"]["current_price_observation"]["action"],
        "withdraw"
    );
    let (gap, _) = authorized_rest(
        &server,
        NET_OBSERVED,
        &net_observed_query(BENCHMARK_REVISION),
    )
    .await;
    assert_eq!(
        gap["rows"][1]["benchmark"]["total_return"]["status"],
        "missing-withholding"
    );
    assert!(gap["rows"][1]["active_percent"].is_null());
    assert_eq!(
        authorized_rest(&server, NET_OBSERVED, &initial_query)
            .await
            .1,
        initial_bytes
    );

    let mut settings = net_observed_query("2025-06-04T14:02:00Z");
    settings["limit"] = json!(1);
    let (first, _) = authorized_rest(&server, NET_OBSERVED, &settings).await;
    settings["offset"] = first["next_offset"].clone();
    let (rest_page, _) = authorized_rest(&server, NET_OBSERVED, &settings).await;
    assert_eq!(rest_page["rows"][0]["active_percent"], "500000");
    let channel = Endpoint::from_shared(server.origin.clone())
        .unwrap()
        .connect_timeout(IO_DEADLINE)
        .timeout(IO_DEADLINE)
        .connect()
        .await
        .unwrap();
    let mut client = ResearchClient::new(channel);
    assert_eq!(
        client
            .get_observed_session_net_total_returns(grpc(&settings, Some(FORMULA_TOKEN)))
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    let typed = client
        .get_observed_session_net_total_returns(grpc(&settings, Some(SCREEN_TOKEN)))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(serde_json::to_value(typed).unwrap(), rest_page);
    let (mut stream, _) = connect_async(stream_request(&server, NET_OBSERVED, SCREEN_TOKEN))
        .await
        .unwrap();
    stream
        .send(Message::Text(settings.to_string().into()))
        .await
        .unwrap();
    let frame = timeout(IO_DEADLINE, stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let page: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
    assert_eq!(page, json!({"type": "page", "page": rest_page}));

    settings.as_object_mut().unwrap().remove("benchmark");
    let (solo, _) = authorized_rest(&server, NET_OBSERVED, &settings).await;
    assert_eq!(solo["rows"][0]["series"], rest_page["rows"][0]["series"]);
    assert!(solo["rows"][0]["benchmark"].is_null());
}
