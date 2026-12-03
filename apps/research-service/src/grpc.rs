use crate::{
    analytics,
    audit::{Outcome, Transport},
    proto::{
        research_server::{Research, ResearchServer},
        AmericanOptionQuery, AmericanOptionResponse, CandlePatternPage, CandlePatternQuery,
        DividendLedgerPage, DividendLedgerQuery, EquityConcentrationPage, EquityConcentrationQuery,
        EquityTargetDriftPage, EquityTargetDriftQuery, FormulaPage, FormulaQuery,
        ListingDownsideRiskPage, ListingDownsideRiskQuery, MacroCalendarPage, MacroCalendarQuery,
        MarketBreadthSeriesPage, MarketBreadthSeriesQuery, MonthlyReturnsPage, MonthlyReturnsQuery,
        ObservedSessionTotalReturnsPage, ObservedSessionTotalReturnsQuery, OptionPage, OptionQuery,
        PortfolioAllocationQuery, PortfolioAllocationResponse, PortfolioFxPage, PortfolioFxQuery,
        PortfolioScenariosPage, PortfolioScenariosQuery, RankComparisonPage, RankComparisonQuery,
        RecordedNotionalBarsPage, RecordedNotionalBarsQuery, RecordedPriceProfilePage,
        RecordedPriceProfileQuery, RecordedTradeMarkoutsPage, RecordedTradeMarkoutsQuery,
        RecordedTradePrintsPage, RecordedTradePrintsQuery, ReturnDistributionPage,
        ReturnDistributionQuery, ScreenPage, ScreenQuery, SectorHeatmapPage, SectorHeatmapQuery,
        SectorTotalReturnComparisonPage, SectorTotalReturnComparisonQuery,
        SectorTotalReturnHeatmapPage, SectorTotalReturnHeatmapQuery, SectorValuationPage,
        SectorValuationQuery, SessionRelativeVolumePage, SessionRelativeVolumeQuery,
        SessionTotalReturnComparisonPage, SessionTotalReturnComparisonQuery,
        SessionTotalReturnsPage, SessionTotalReturnsQuery, SessionWeekdayReturnsPage,
        SessionWeekdayReturnsQuery, UniverseReturnComparisonPage, UniverseReturnComparisonQuery,
        UniverseTotalReturnPage, UniverseTotalReturnScreenQuery, UniverseValuationPage,
        UniverseValuationQuery,
    },
    shutdown::ResearchPermit,
    ApiError, Scope, Server, BODY_LIMIT,
};
use axum::{
    body::Body,
    extract::{Request, State},
    http::{Method, StatusCode, Version},
    middleware::{from_fn_with_state, Next},
    response::Response,
    Router,
};
use std::{sync::Arc, time::Duration};
use tokio::time::timeout;
use tonic::{Code, Request as GrpcRequest, Response as GrpcResponse, Status};

const CALL_TIMEOUT: Duration = Duration::from_secs(15);

pub(crate) fn routes(state: Arc<Server>) -> Router {
    let service = ResearchServer::new(LocalResearch)
        .max_decoding_message_size(BODY_LIMIT)
        .max_encoding_message_size(BODY_LIMIT);
    Router::new()
        .route_service(
            "/marketweft.research.v1.Research/EvaluateFormula",
            service.clone(),
        )
        .route_service(
            "/marketweft.research.v1.Research/GetMonthlyReturns",
            service.clone(),
        )
        .route_service(
            "/marketweft.research.v1.Research/GetReturnDistribution",
            service.clone(),
        )
        .route_service(
            "/marketweft.research.v1.Research/ScanCandlePatterns",
            service.clone(),
        )
        .route_service(
            "/marketweft.research.v1.Research/GetMacroCalendar",
            service.clone(),
        )
        .route_layer(from_fn_with_state(
            (Arc::clone(&state), Scope::Formula),
            guard,
        ))
        .merge(
            Router::new()
                .route_service(
                    "/marketweft.research.v1.Research/ScreenUniverse",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSectorHeatmap",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSectorTotalReturnHeatmap",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSectorNetTotalReturnHeatmap",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareSectorTotalReturnHeatmaps",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareSectorNetTotalReturnHeatmaps",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetMarketBreadthSeries",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/ScreenSectorValuation",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/ScreenUniverseValuation",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/ScreenUniverseTotalReturn",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/ScreenUniverseNetTotalReturn",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareUniverseTotalReturnRanks",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareUniverseNetTotalReturnRanks",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareUniverseRanks",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetRecordedNotionalBars",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetRecordedTradePrints",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetRecordedPriceProfile",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetRecordedTradeMarkouts",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetDividendLedger",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSessionRelativeVolume",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSessionTotalReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSessionNetTotalReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareSessionTotalReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/CompareSessionNetTotalReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetObservedSessionTotalReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetObservedSessionNetTotalReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetSessionWeekdayReturns",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetListingDownsideRisk",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetPortfolioAllocation",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetPortfolioScenarios",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetPortfolioFx",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetEquityConcentration",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/GetEquityTargetDrift",
                    service.clone(),
                )
                .route_layer(from_fn_with_state(
                    (Arc::clone(&state), Scope::Screen),
                    guard,
                )),
        )
        .merge(
            Router::new()
                .route_service(
                    "/marketweft.research.v1.Research/SnapshotOptions",
                    service.clone(),
                )
                .route_service(
                    "/marketweft.research.v1.Research/ValueAmericanOption",
                    service,
                )
                .route_layer(from_fn_with_state((state, Scope::Options), guard)),
        )
}

async fn guard(
    State((state, scope)): State<(Arc<Server>, Scope)>,
    mut request: Request,
    next: Next,
) -> Response {
    if request.version() != Version::HTTP_2 {
        return grpc_error(Status::unimplemented("Use HTTP/2 for gRPC research."));
    }
    if request.method() != Method::POST {
        return grpc_error(Status::unimplemented("Use POST for gRPC research."));
    }
    let authority = request
        .uri()
        .authority()
        .map(|authority| authority.as_str());
    let credential = match state.authorize(request.headers(), authority, scope).await {
        Ok(credential) => credential,
        Err(error) => return grpc_error(status(error)),
    };
    let admission = match state.admit(scope, Transport::Grpc, credential).await {
        Ok(admission) => admission,
        Err(error) => return grpc_error(status(error)),
    };
    request
        .extensions_mut()
        .insert(Arc::clone(&admission.permit));
    let response = timeout(CALL_TIMEOUT, next.run(request))
        .await
        .unwrap_or_else(|_| {
            grpc_error(Status::deadline_exceeded(
                "Research call exceeded its deadline.",
            ))
        });
    let outcome = match response
        .headers()
        .get("grpc-status")
        .map(|code| code.as_bytes())
    {
        None => Outcome::from_http(response.status()),
        Some(b"0") => Outcome::Completed,
        Some(b"1") => Outcome::Interrupted,
        Some(b"4") => Outcome::TimedOut,
        Some(b"3" | b"7" | b"8" | b"9" | b"11" | b"12" | b"16") => Outcome::Rejected,
        Some(_) => Outcome::Failed,
    };
    match admission.finish(outcome).await {
        Ok(()) => response,
        Err(error) => grpc_error(status(error)),
    }
}

fn grpc_error(status: Status) -> Response {
    status.into_http::<tonic::body::Body>().map(Body::new)
}

fn status(error: ApiError) -> Status {
    let code = match error.status {
        StatusCode::UNAUTHORIZED => Code::Unauthenticated,
        StatusCode::FORBIDDEN => Code::PermissionDenied,
        StatusCode::TOO_MANY_REQUESTS | StatusCode::PAYLOAD_TOO_LARGE => Code::ResourceExhausted,
        StatusCode::SERVICE_UNAVAILABLE => Code::Unavailable,
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => Code::InvalidArgument,
        _ => Code::Internal,
    };
    let mut status = Status::new(code, error.message);
    if let Some(retry) = error.retry_after {
        status.metadata_mut().insert(
            "retry-after",
            retry
                .to_string()
                .parse()
                .expect("integer retry delay is valid metadata"),
        );
    }
    status
}

#[derive(Clone)]
struct LocalResearch;

#[tonic::async_trait]
impl Research for LocalResearch {
    async fn evaluate_formula(
        &self,
        request: GrpcRequest<FormulaQuery>,
    ) -> Result<GrpcResponse<FormulaPage>, Status> {
        unary(request, analytics::evaluate_formula).await
    }

    async fn scan_candle_patterns(
        &self,
        request: GrpcRequest<CandlePatternQuery>,
    ) -> Result<GrpcResponse<CandlePatternPage>, Status> {
        unary(request, analytics::evaluate_candle_patterns).await
    }

    async fn get_return_distribution(
        &self,
        request: GrpcRequest<ReturnDistributionQuery>,
    ) -> Result<GrpcResponse<ReturnDistributionPage>, Status> {
        unary(request, analytics::evaluate_return_distribution).await
    }

    async fn get_monthly_returns(
        &self,
        request: GrpcRequest<MonthlyReturnsQuery>,
    ) -> Result<GrpcResponse<MonthlyReturnsPage>, Status> {
        unary(request, analytics::evaluate_monthly_returns).await
    }

    async fn get_macro_calendar(
        &self,
        request: GrpcRequest<MacroCalendarQuery>,
    ) -> Result<GrpcResponse<MacroCalendarPage>, Status> {
        unary(request, analytics::evaluate_macro_calendar).await
    }

    async fn screen_universe(
        &self,
        request: GrpcRequest<ScreenQuery>,
    ) -> Result<GrpcResponse<ScreenPage>, Status> {
        unary(request, analytics::evaluate_screen).await
    }

    async fn get_sector_heatmap(
        &self,
        request: GrpcRequest<SectorHeatmapQuery>,
    ) -> Result<GrpcResponse<SectorHeatmapPage>, Status> {
        unary(request, analytics::evaluate_sector_heatmap).await
    }

    async fn get_sector_total_return_heatmap(
        &self,
        request: GrpcRequest<SectorTotalReturnHeatmapQuery>,
    ) -> Result<GrpcResponse<SectorTotalReturnHeatmapPage>, Status> {
        unary(request, analytics::evaluate_sector_total_return_heatmap).await
    }

    async fn get_sector_net_total_return_heatmap(
        &self,
        request: GrpcRequest<SectorTotalReturnHeatmapQuery>,
    ) -> Result<GrpcResponse<SectorTotalReturnHeatmapPage>, Status> {
        unary(request, analytics::evaluate_sector_net_total_return_heatmap).await
    }

    async fn compare_sector_total_return_heatmaps(
        &self,
        request: GrpcRequest<SectorTotalReturnComparisonQuery>,
    ) -> Result<GrpcResponse<SectorTotalReturnComparisonPage>, Status> {
        unary(request, analytics::evaluate_sector_total_return_comparison).await
    }

    async fn compare_sector_net_total_return_heatmaps(
        &self,
        request: GrpcRequest<SectorTotalReturnComparisonQuery>,
    ) -> Result<GrpcResponse<SectorTotalReturnComparisonPage>, Status> {
        unary(
            request,
            analytics::evaluate_sector_net_total_return_comparison,
        )
        .await
    }

    async fn get_market_breadth_series(
        &self,
        request: GrpcRequest<MarketBreadthSeriesQuery>,
    ) -> Result<GrpcResponse<MarketBreadthSeriesPage>, Status> {
        unary(request, analytics::evaluate_market_breadth_series).await
    }

    async fn screen_sector_valuation(
        &self,
        request: GrpcRequest<SectorValuationQuery>,
    ) -> Result<GrpcResponse<SectorValuationPage>, Status> {
        unary(request, analytics::evaluate_sector_valuation).await
    }

    async fn screen_universe_valuation(
        &self,
        request: GrpcRequest<UniverseValuationQuery>,
    ) -> Result<GrpcResponse<UniverseValuationPage>, Status> {
        unary(request, analytics::evaluate_universe_valuation).await
    }

    async fn screen_universe_total_return(
        &self,
        request: GrpcRequest<UniverseTotalReturnScreenQuery>,
    ) -> Result<GrpcResponse<UniverseTotalReturnPage>, Status> {
        unary(request, analytics::evaluate_universe_total_return).await
    }

    async fn screen_universe_net_total_return(
        &self,
        request: GrpcRequest<UniverseTotalReturnScreenQuery>,
    ) -> Result<GrpcResponse<UniverseTotalReturnPage>, Status> {
        unary(request, analytics::evaluate_universe_net_total_return).await
    }

    async fn compare_universe_total_return_ranks(
        &self,
        request: GrpcRequest<UniverseReturnComparisonQuery>,
    ) -> Result<GrpcResponse<UniverseReturnComparisonPage>, Status> {
        unary(
            request,
            analytics::evaluate_universe_total_return_comparison,
        )
        .await
    }

    async fn compare_universe_net_total_return_ranks(
        &self,
        request: GrpcRequest<UniverseReturnComparisonQuery>,
    ) -> Result<GrpcResponse<UniverseReturnComparisonPage>, Status> {
        unary(
            request,
            analytics::evaluate_universe_net_total_return_comparison,
        )
        .await
    }

    async fn compare_universe_ranks(
        &self,
        request: GrpcRequest<RankComparisonQuery>,
    ) -> Result<GrpcResponse<RankComparisonPage>, Status> {
        unary(request, analytics::evaluate_rank_comparison).await
    }

    async fn get_recorded_notional_bars(
        &self,
        request: GrpcRequest<RecordedNotionalBarsQuery>,
    ) -> Result<GrpcResponse<RecordedNotionalBarsPage>, Status> {
        unary(request, analytics::evaluate_recorded_notional_bars).await
    }

    async fn get_recorded_trade_prints(
        &self,
        request: GrpcRequest<RecordedTradePrintsQuery>,
    ) -> Result<GrpcResponse<RecordedTradePrintsPage>, Status> {
        unary(request, analytics::evaluate_recorded_trade_prints).await
    }

    async fn get_recorded_price_profile(
        &self,
        request: GrpcRequest<RecordedPriceProfileQuery>,
    ) -> Result<GrpcResponse<RecordedPriceProfilePage>, Status> {
        unary(request, analytics::evaluate_recorded_price_profile).await
    }

    async fn get_recorded_trade_markouts(
        &self,
        request: GrpcRequest<RecordedTradeMarkoutsQuery>,
    ) -> Result<GrpcResponse<RecordedTradeMarkoutsPage>, Status> {
        unary(request, analytics::evaluate_recorded_trade_markouts).await
    }

    async fn get_dividend_ledger(
        &self,
        request: GrpcRequest<DividendLedgerQuery>,
    ) -> Result<GrpcResponse<DividendLedgerPage>, Status> {
        unary(request, analytics::evaluate_dividend_ledger).await
    }

    async fn get_session_relative_volume(
        &self,
        request: GrpcRequest<SessionRelativeVolumeQuery>,
    ) -> Result<GrpcResponse<SessionRelativeVolumePage>, Status> {
        unary(request, analytics::evaluate_session_volume).await
    }

    async fn get_session_total_returns(
        &self,
        request: GrpcRequest<SessionTotalReturnsQuery>,
    ) -> Result<GrpcResponse<SessionTotalReturnsPage>, Status> {
        unary(request, analytics::evaluate_session_total_returns).await
    }

    async fn get_session_net_total_returns(
        &self,
        request: GrpcRequest<SessionTotalReturnsQuery>,
    ) -> Result<GrpcResponse<SessionTotalReturnsPage>, Status> {
        unary(request, analytics::evaluate_session_net_total_returns).await
    }

    async fn get_session_weekday_returns(
        &self,
        request: GrpcRequest<SessionWeekdayReturnsQuery>,
    ) -> Result<GrpcResponse<SessionWeekdayReturnsPage>, Status> {
        unary(request, analytics::evaluate_session_weekday_returns).await
    }

    async fn compare_session_total_returns(
        &self,
        request: GrpcRequest<SessionTotalReturnComparisonQuery>,
    ) -> Result<GrpcResponse<SessionTotalReturnComparisonPage>, Status> {
        unary(request, analytics::evaluate_session_total_return_comparison).await
    }

    async fn compare_session_net_total_returns(
        &self,
        request: GrpcRequest<SessionTotalReturnComparisonQuery>,
    ) -> Result<GrpcResponse<SessionTotalReturnComparisonPage>, Status> {
        unary(
            request,
            analytics::evaluate_session_net_total_return_comparison,
        )
        .await
    }

    async fn get_observed_session_total_returns(
        &self,
        request: GrpcRequest<ObservedSessionTotalReturnsQuery>,
    ) -> Result<GrpcResponse<ObservedSessionTotalReturnsPage>, Status> {
        unary(request, analytics::evaluate_observed_session_total_returns).await
    }

    async fn get_observed_session_net_total_returns(
        &self,
        request: GrpcRequest<ObservedSessionTotalReturnsQuery>,
    ) -> Result<GrpcResponse<ObservedSessionTotalReturnsPage>, Status> {
        unary(
            request,
            analytics::evaluate_observed_session_net_total_returns,
        )
        .await
    }

    async fn get_listing_downside_risk(
        &self,
        request: GrpcRequest<ListingDownsideRiskQuery>,
    ) -> Result<GrpcResponse<ListingDownsideRiskPage>, Status> {
        unary(request, analytics::evaluate_listing_downside_risk).await
    }

    async fn get_portfolio_allocation(
        &self,
        request: GrpcRequest<PortfolioAllocationQuery>,
    ) -> Result<GrpcResponse<PortfolioAllocationResponse>, Status> {
        unary(request, analytics::evaluate_portfolio_allocation).await
    }

    async fn get_portfolio_scenarios(
        &self,
        request: GrpcRequest<PortfolioScenariosQuery>,
    ) -> Result<GrpcResponse<PortfolioScenariosPage>, Status> {
        unary(request, analytics::evaluate_portfolio_scenarios).await
    }

    async fn get_equity_target_drift(
        &self,
        request: GrpcRequest<EquityTargetDriftQuery>,
    ) -> Result<GrpcResponse<EquityTargetDriftPage>, Status> {
        unary(request, analytics::evaluate_equity_target_drift).await
    }

    async fn get_equity_concentration(
        &self,
        request: GrpcRequest<EquityConcentrationQuery>,
    ) -> Result<GrpcResponse<EquityConcentrationPage>, Status> {
        unary(request, analytics::evaluate_equity_concentration).await
    }

    async fn get_portfolio_fx(
        &self,
        request: GrpcRequest<PortfolioFxQuery>,
    ) -> Result<GrpcResponse<PortfolioFxPage>, Status> {
        unary(request, analytics::evaluate_portfolio_fx).await
    }

    async fn snapshot_options(
        &self,
        request: GrpcRequest<OptionQuery>,
    ) -> Result<GrpcResponse<OptionPage>, Status> {
        unary(request, analytics::evaluate_options).await
    }

    async fn value_american_option(
        &self,
        request: GrpcRequest<AmericanOptionQuery>,
    ) -> Result<GrpcResponse<AmericanOptionResponse>, Status> {
        unary(request, analytics::evaluate_american).await
    }
}

type PageOperation<Query, Page> = fn(Query, &mut dyn FnMut(Page) -> bool) -> Result<(), ApiError>;

async fn unary<Query: Send + 'static, Page: Send + 'static>(
    request: GrpcRequest<Query>,
    run: PageOperation<Query, Page>,
) -> Result<GrpcResponse<Page>, Status> {
    let (_, mut extensions, query) = request.into_parts();
    let permit = extensions
        .remove::<Arc<ResearchPermit>>()
        .ok_or_else(|| Status::internal("Research authorization is missing."))?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        analytics::first_page(|emit| run(query, emit))
    })
    .await
    .map_err(|_| Status::internal("Research worker failed."))?
    .map(GrpcResponse::new)
    .map_err(status)
}
