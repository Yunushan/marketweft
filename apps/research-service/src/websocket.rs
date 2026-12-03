use crate::{
    analytics,
    audit::{Outcome, Transport},
    shutdown::ResearchPermit,
    Admission, ApiError, Operation, Scope, Server, BODY_LIMIT, BODY_TIMEOUT,
};
use axum::extract::{
    ws::{Message, WebSocket, WebSocketUpgrade},
    State,
};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;

const STREAM_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) async fn formula(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(state, &headers, ws, Scope::Formula, analytics::formula).await
}

pub(crate) async fn candle_patterns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Formula,
        analytics::candle_patterns,
    )
    .await
}

pub(crate) async fn return_distribution(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Formula,
        analytics::return_distribution,
    )
    .await
}

pub(crate) async fn monthly_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Formula,
        analytics::monthly_return_page,
    )
    .await
}

pub(crate) async fn macro_calendar(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Formula,
        analytics::macro_calendar,
    )
    .await
}

pub(crate) async fn screen(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(state, &headers, ws, Scope::Screen, analytics::screen).await
}

pub(crate) async fn sector_heatmap(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::sector_heatmap,
    )
    .await
}

pub(crate) async fn sector_total_return_heatmap(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::sector_total_return_heatmap,
    )
    .await
}

pub(crate) async fn sector_net_total_return_heatmap(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::sector_net_total_return_heatmap,
    )
    .await
}

pub(crate) async fn sector_total_return_comparison(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::sector_total_return_comparison,
    )
    .await
}

pub(crate) async fn sector_net_total_return_comparison(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::sector_net_total_return_comparison,
    )
    .await
}

pub(crate) async fn market_breadth_series(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::market_breadth_series,
    )
    .await
}

pub(crate) async fn sector_valuation(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::sector_valuation,
    )
    .await
}

pub(crate) async fn universe_valuation(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::universe_valuation,
    )
    .await
}

pub(crate) async fn universe_total_return(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::universe_total_return,
    )
    .await
}

pub(crate) async fn universe_net_total_return(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::universe_net_total_return,
    )
    .await
}

pub(crate) async fn universe_total_return_comparison(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::universe_total_return_comparison,
    )
    .await
}

pub(crate) async fn universe_net_total_return_comparison(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::universe_net_total_return_comparison,
    )
    .await
}

pub(crate) async fn rank_comparison(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::rank_comparison,
    )
    .await
}

pub(crate) async fn recorded_notional_bars(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::recorded_notional_bars,
    )
    .await
}

pub(crate) async fn recorded_trade_prints(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::recorded_trade_prints,
    )
    .await
}

pub(crate) async fn recorded_price_profile(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::recorded_price_profile,
    )
    .await
}

pub(crate) async fn recorded_trade_markouts(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::recorded_trade_markouts,
    )
    .await
}

pub(crate) async fn dividend_ledger(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::dividend_ledger,
    )
    .await
}

pub(crate) async fn session_volume(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::session_volume,
    )
    .await
}

pub(crate) async fn session_total_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::session_total_returns,
    )
    .await
}

pub(crate) async fn session_net_total_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::session_net_total_returns,
    )
    .await
}

pub(crate) async fn session_weekday_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::session_weekday_returns,
    )
    .await
}

pub(crate) async fn compare_session_total_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::compare_session_total_returns,
    )
    .await
}

pub(crate) async fn compare_session_net_total_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::compare_session_net_total_returns,
    )
    .await
}

pub(crate) async fn observed_session_total_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::observed_session_total_returns,
    )
    .await
}

pub(crate) async fn observed_session_net_total_returns(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::observed_session_net_total_returns,
    )
    .await
}

pub(crate) async fn listing_downside_risk(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::listing_downside_risk,
    )
    .await
}

pub(crate) async fn portfolio_allocation(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::portfolio_allocation,
    )
    .await
}

pub(crate) async fn portfolio_scenarios(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::portfolio_scenarios,
    )
    .await
}

pub(crate) async fn equity_target_drift(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::equity_target_drift,
    )
    .await
}

pub(crate) async fn equity_concentration(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Screen,
        analytics::equity_concentration,
    )
    .await
}

pub(crate) async fn portfolio_fx(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(state, &headers, ws, Scope::Screen, analytics::portfolio_fx).await
}

pub(crate) async fn options(
    State(state): State<Arc<Server>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    upgrade(
        state,
        &headers,
        ws,
        Scope::Options,
        analytics::option_snapshot,
    )
    .await
}

async fn upgrade(
    state: Arc<Server>,
    headers: &HeaderMap,
    ws: WebSocketUpgrade,
    scope: Scope,
    operation: Operation,
) -> Result<Response, ApiError> {
    let credential = state.authorize(headers, None, scope).await?;
    let admission = state.admit(scope, Transport::WebSocket, credential).await?;
    Ok(ws
        .max_message_size(BODY_LIMIT)
        .max_frame_size(BODY_LIMIT)
        .max_write_buffer_size(BODY_LIMIT)
        .on_upgrade(move |socket| stream(socket, operation, admission)))
}

async fn send_error(socket: &mut WebSocket, error: ApiError) {
    let frame = json!({
        "type": "error", "status": error.status.as_u16(), "error": error.message,
    });
    let _ = timeout(
        BODY_TIMEOUT,
        socket.send(Message::Text(frame.to_string().into())),
    )
    .await;
}

async fn stream(mut socket: WebSocket, operation: Operation, admission: Admission) {
    let result = stream_query(&mut socket, operation, Arc::clone(&admission.permit)).await;
    let outcome = match &result {
        Ok(outcome) => *outcome,
        Err(error) => Outcome::from_http(error.status),
    };
    if let Err(error) = admission.finish(outcome).await.and(result) {
        send_error(&mut socket, error).await;
    }
    let _ = timeout(BODY_TIMEOUT, socket.send(Message::Close(None))).await;
}

async fn stream_query(
    socket: &mut WebSocket,
    operation: Operation,
    permit: Arc<ResearchPermit>,
) -> Result<Outcome, ApiError> {
    let query = timeout(BODY_TIMEOUT, async {
        loop {
            match socket.recv().await {
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                other => break other,
            }
        }
    })
    .await;
    let input = match query {
        Ok(Some(Ok(Message::Text(input)))) => input,
        Ok(Some(Ok(Message::Binary(_)))) => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "Send the research query as JSON text.",
            ));
        }
        Err(_) => return Ok(Outcome::TimedOut),
        _ => return Ok(Outcome::Interrupted),
    };

    let (sender, mut receiver) = mpsc::channel(1);
    let worker = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        operation(input.as_bytes(), &mut |page| {
            let frame = json!({"type": "page", "page": page});
            sender.blocking_send(frame.to_string()).is_ok()
        })
    });
    let delivery = timeout(STREAM_TIMEOUT, async {
        loop {
            tokio::select! {
                reply = receiver.recv() => match reply {
                    Some(frame) => {
                        if socket.send(Message::Text(frame.into())).await.is_err() {
                            return Ok(false);
                        }
                    }
                    None => return Ok(true),
                },
                received = socket.recv() => match received {
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                    Some(Ok(Message::Text(_) | Message::Binary(_))) => {
                        return Err(ApiError::new(StatusCode::BAD_REQUEST, "Send one query per connection."));
                    }
                    _ => return Ok(false),
                },
            }
        }
    })
    .await;
    drop(receiver);

    match delivery {
        Err(_) => Ok(Outcome::TimedOut),
        Ok(Ok(false)) => Ok(Outcome::Interrupted),
        Ok(Err(error)) => Err(error),
        Ok(Ok(true)) => {
            worker.await.map_err(|_| {
                ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "Research worker failed.")
            })??;
            Ok(Outcome::Completed)
        }
    }
}
