"""Bounded local MCP access to MarketWeft research."""

import argparse
from dataclasses import asdict
import json
from pathlib import Path
import re
import sys
from typing import BinaryIO

from . import (
    FinancialMultiples, FinancialSnapshot, FormulaFunction, FxAmount, ResearchEngine, ResearchError, ScenarioAllocation,
    ObservedSessionTotalReturnLeg, ObservedSessionTotalReturnSnapshot,
    GrossHeatmapListing, RecordedMarkoutQuote, ScreenComparisonLeg, ScreenPrice, SessionTotalReturnLeg,
    SessionTotalReturnPoint, UniverseTotalReturnRow,
)
from . import (
    _MAX_CONCENTRATION_POSITIONS, _MAX_CSV, _MAX_EQUITY_TARGET_ROWS, _MAX_FINANCIAL_CSV, _MAX_FX_CURRENCIES, _MAX_MACRO_CSV, _MAX_MACRO_REPORTS,
    _MAX_MONTHLY_YEARS, _MAX_OPTION_CSV, _MAX_OPTION_DIVIDEND_CSV, _MAX_OPTION_ROWS, _MAX_PRICE_TICKS, _OPTION_STATUSES,
    _CANDLE_CONTEXT, _MAX_CANDLE_PATTERN_HITS, _MAX_SESSION_CALENDAR_BYTES, _PORTFOLIO_START, _TOTAL_RETURN_STATUSES, _UNIVERSE_TOTAL_RETURN_STATUSES, _WIDE,
)


PROTOCOL_VERSION = "2025-11-25"
SERVER_VERSION = "0.48.0"
MAX_FRAME_BYTES = 16 * 1024 * 1024
MAX_ROWS = 1_000
MAX_I64 = (1 << 63) - 1
MIN_I64 = -(1 << 63)
TOOL_NAME = "evaluate_historical_formula"
SCREEN_TOOL_NAME = "screen_universe_as_of"
UNIVERSE_TOTAL_RETURN_TOOL_NAME = "screen_universe_total_return_as_of"
UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME = "screen_universe_net_total_return_as_of"
SECTOR_HEATMAP_TOOL_NAME = "sector_heatmap_as_of"
GROSS_SECTOR_HEATMAP_TOOL_NAME = "sector_total_return_heatmap_as_of"
NET_SECTOR_HEATMAP_TOOL_NAME = "sector_net_total_return_heatmap_as_of"
GROSS_SECTOR_COMPARISON_TOOL_NAME = "compare_sector_total_return_heatmaps_as_of"
NET_SECTOR_COMPARISON_TOOL_NAME = "compare_sector_net_total_return_heatmaps_as_of"
BREADTH_SERIES_TOOL_NAME = "market_breadth_series_as_of"
RANK_COMPARISON_TOOL_NAME = "compare_universe_ranks_as_of"
LINKED_RANK_COMPARISON_TOOL_NAME = "compare_universe_total_return_ranks_as_of"
NET_LINKED_RANK_COMPARISON_TOOL_NAME = "compare_universe_net_total_return_ranks_as_of"
FINANCIAL_TOOL_NAME = "financial_snapshot_as_of"
UNIVERSE_VALUATION_TOOL_NAME = "screen_universe_valuation_as_of"
SECTOR_VALUATION_TOOL_NAME = "screen_sector_valuation_as_of"
OPTION_SNAPSHOT_TOOL_NAME = "option_snapshot_as_of"
AMERICAN_OPTION_TOOL_NAME = "american_option_valuation_as_of"
MONTHLY_RETURNS_TOOL_NAME = "monthly_returns_as_of"
RETURN_DISTRIBUTION_TOOL_NAME = "return_distribution_as_of"
CANDLE_PATTERN_TOOL_NAME = "scan_candle_patterns"
MACRO_CALENDAR_TOOL_NAME = "macro_calendar_as_of"
PORTFOLIO_SCENARIOS_TOOL_NAME = "portfolio_scenarios_as_of"
PORTFOLIO_ALLOCATION_TOOL_NAME = "portfolio_allocation_as_of"
NOTIONAL_BARS_TOOL_NAME = "recorded_notional_bars"
LISTING_DOWNSIDE_RISK_TOOL_NAME = "listing_downside_risk_as_of"
RECORDED_TRADE_PRINTS_TOOL_NAME = "recorded_trade_prints"
RECORDED_PRICE_PROFILE_TOOL_NAME = "recorded_price_profile"
RECORDED_TRADE_MARKOUTS_TOOL_NAME = "recorded_trade_markouts"
DIVIDEND_LEDGER_TOOL_NAME = "dividend_ledger"
SESSION_RELATIVE_VOLUME_TOOL_NAME = "session_relative_volume"
SESSION_TOTAL_RETURN_TOOL_NAME = "session_total_returns"
SESSION_NET_TOTAL_RETURN_TOOL_NAME = "session_net_total_returns"
TOTAL_RETURN_COMPARISON_TOOL_NAME = "compare_session_total_returns"
NET_TOTAL_RETURN_COMPARISON_TOOL_NAME = "compare_session_net_total_returns"
OBSERVED_TOTAL_RETURN_TOOL_NAME = "observed_session_total_returns"
OBSERVED_NET_TOTAL_RETURN_TOOL_NAME = "observed_session_net_total_returns"
SESSION_WEEKDAY_RETURNS_TOOL_NAME = "session_weekday_returns"
PORTFOLIO_FX_TOOL_NAME = "portfolio_fx_as_of"
EQUITY_CONCENTRATION_TOOL_NAME = "equity_concentration_as_of"
EQUITY_TARGET_TOOL_NAME = "equity_target_drift_as_of"
_UTC_SCHEMA = {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$"}
INPUT_SCHEMA = {
    "type": "object",
    "properties": {
        "formula": {"type": "string", "minLength": 1, "maxLength": 2048},
        "history_csv": {"type": "string", "minLength": 1, "maxLength": 8 * 1024 * 1024},
        "observed_through": {"type": "integer", "minimum": MIN_I64, "maximum": MAX_I64},
        "offset": {"type": "integer", "minimum": 0, "maximum": 100_000, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": MAX_ROWS, "default": 200},
        "functions": {
            "type": "array", "maxItems": 16,
            "items": {
                "type": "object",
                "properties": {
                    "name": {"type": "string", "pattern": "^[A-Za-z_][A-Za-z0-9_]{0,31}$"},
                    "parameters": {
                        "type": "array", "minItems": 1, "maxItems": 4,
                        "items": {"type": "string", "pattern": "^[A-Za-z_][A-Za-z0-9_]{0,31}$"},
                    },
                    "body": {"type": "string", "minLength": 1, "maxLength": 2048},
                },
                "required": ["name", "parameters", "body"],
                "additionalProperties": False,
            },
        },
    },
    "required": ["formula", "history_csv"],
    "additionalProperties": False,
}
OUTPUT_SCHEMA = {
    "type": "object",
    "properties": {
        "language_version": {"type": "integer", "minimum": 1},
        "total_rows": {"type": "integer", "minimum": 0, "maximum": 100_000},
        "offset": {"type": "integer", "minimum": 0, "maximum": 100_000},
        "next_offset": {"type": ["integer", "null"], "minimum": 0, "maximum": 100_000},
        "rows": {
            "type": "array", "maxItems": MAX_ROWS,
            "items": {
                "type": "object",
                "properties": {
                    "observed_at": {"type": "integer"},
                    "value_ticks": {"type": ["string", "null"], "pattern": "^-?[0-9]+$"},
                },
                "required": ["observed_at", "value_ticks"],
                "additionalProperties": False,
            },
        },
    },
    "required": ["language_version", "total_rows", "offset", "next_offset", "rows"],
    "additionalProperties": False,
}
TOOL = {
    "name": TOOL_NAME,
    "description": "Evaluate a MarketWeft formula on supplied historical OHLCV CSV and return exact millionths at an optional observed cutoff. Reuse the same inputs with next_offset to retrieve another page.",
    "annotations": {"readOnlyHint": True, "destructiveHint": False, "openWorldHint": False, "idempotentHint": True},
    "inputSchema": INPUT_SCHEMA,
    "outputSchema": OUTPUT_SCHEMA,
}

_MAX_MONTHS = 12 * _MAX_MONTHLY_YEARS
_MAX_MONTHLY_PAGE = 120
_MONTH_YEAR = {"type": "integer", "minimum": 1, "maximum": 9999}
_MONTH_OFFSET = {"type": "integer", "minimum": 0, "maximum": _MAX_MONTHS}
_MONTHLY_INPUT = {
    "history_csv": {"type": "string", "minLength": 1, "maxLength": _MAX_CSV},
    "first_year": _MONTH_YEAR, "last_year": _MONTH_YEAR, "observed_through": _UTC_SCHEMA,
    "offset": {**_MONTH_OFFSET, "default": 0},
    "limit": {"type": "integer", "minimum": 1, "maximum": _MAX_MONTHLY_PAGE, "default": 60},
}
_MONTHLY_CLOSE = {
    "type": ["object", "null"],
    "properties": {"at": {"type": "integer"}, "ticks": {"type": "string", "pattern": "^-?[0-9]+$"}},
    "required": ["at", "ticks"], "additionalProperties": False,
}
_MONTHLY_ROW = {
    "year": _MONTH_YEAR, "month": {"type": "integer", "minimum": 1, "maximum": 12},
    "window": {"enum": ["complete", "month-to-date", "future"]},
    "prior": _MONTHLY_CLOSE, "current": _MONTHLY_CLOSE,
    "percent_micros": {"type": ["string", "null"], "pattern": "^-?[0-9]+$"},
}
_MONTHLY_OUTPUT = {
    "first_year": _MONTH_YEAR, "last_year": _MONTH_YEAR, "observed_through": _UTC_SCHEMA,
    "total_rows": {"type": "integer", "minimum": 12, "maximum": _MAX_MONTHS}, "offset": _MONTH_OFFSET,
    "next_offset": {**_MONTH_OFFSET, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": _MAX_MONTHLY_PAGE, "items": {
        "type": "object", "properties": _MONTHLY_ROW, "required": list(_MONTHLY_ROW), "additionalProperties": False,
    }},
}
MONTHLY_RETURNS_TOOL = {
    "name": MONTHLY_RETURNS_TOOL_NAME,
    "description": "Calculate UTC monthly price returns from supplied OHLCV, with exact close evidence at the requested cutoff. Use next_offset with the same history, years and cutoff for another page.",
    "annotations": TOOL["annotations"],
    "inputSchema": {"type": "object", "properties": _MONTHLY_INPUT,
                    "required": ["history_csv", "first_year", "last_year", "observed_through"], "additionalProperties": False},
    "outputSchema": {"type": "object", "properties": _MONTHLY_OUTPUT,
                     "required": list(_MONTHLY_OUTPUT), "additionalProperties": False},
}
_MAX_MACRO_PAGE = 250
_MACRO_OFFSET = {"type": "integer", "minimum": 0, "maximum": _MAX_MACRO_REPORTS}
_MACRO_ID = {"type": "string", "pattern": "^[A-Za-z0-9._-]{1,40}$"}
_MACRO_INPUT = {
    "csv": {"type": "string", "minLength": 1, "maxLength": _MAX_MACRO_CSV},
    "published_through": _UTC_SCHEMA, "known_at": _UTC_SCHEMA,
    "offset": {**_MACRO_OFFSET, "default": 0},
    "limit": {"type": "integer", "minimum": 1, "maximum": _MAX_MACRO_PAGE, "default": 100},
}
_MACRO_ROW = {
    "release_id": _MACRO_ID, "series_id": _MACRO_ID, "reference_date": {"type": "integer"},
    "unit": _MACRO_ID, "record_id": _MACRO_ID,
    "kind": {"enum": ["schedule", "forecast", "actual", "revision"]},
    "published_at": {"type": "integer"}, "observed_at": {"type": "integer"},
    "scheduled_at": {"type": ["integer", "null"]},
    "value_ticks": {"type": ["string", "null"], "pattern": "^-?(0|[1-9][0-9]{0,27})$"},
    "supersedes": {**_MACRO_ID, "type": ["string", "null"]},
}
_MACRO_OUTPUT = {
    "published_through": _UTC_SCHEMA, "known_at": _UTC_SCHEMA,
    "total_releases": _MACRO_OFFSET, "total_rows": _MACRO_OFFSET, "offset": _MACRO_OFFSET,
    "next_offset": {**_MACRO_OFFSET, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": _MAX_MACRO_PAGE, "items": {
        "type": "object", "properties": _MACRO_ROW, "required": list(_MACRO_ROW), "additionalProperties": False,
    }},
}
MACRO_CALENDAR_TOOL = {
    "name": MACRO_CALENDAR_TOOL_NAME,
    "description": "Replay supplied economic reports through independent publication and observation cutoffs. Follow next_offset with the same CSV and cutoffs to recover every release and revision record.",
    "annotations": TOOL["annotations"],
    "inputSchema": {"type": "object", "properties": _MACRO_INPUT,
                    "required": ["csv", "published_through", "known_at"], "additionalProperties": False},
    "outputSchema": {"type": "object", "properties": _MACRO_OUTPUT,
                     "required": list(_MACRO_OUTPUT), "additionalProperties": False},
}
SCREEN_INPUT_SCHEMA = {
    "type": "object",
    "properties": {
        "membership_csv": {"type": "string", "minLength": 1, "maxLength": 1024 * 1024},
        "prices_csv": {"type": "string", "minLength": 1, "maxLength": 2 * 1024 * 1024},
        "baseline_at": _UTC_SCHEMA, "effective_at": _UTC_SCHEMA, "known_at": _UTC_SCHEMA,
        "include_breadth": {"type": "boolean", "default": False},
        "offset": {"type": "integer", "minimum": 0, "maximum": 5000, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": MAX_ROWS, "default": 200},
    },
    "required": ["membership_csv", "prices_csv", "baseline_at", "effective_at", "known_at"],
    "additionalProperties": False,
}
_CLOSE_SCHEMA = {
    "type": ["object", "null"],
    "properties": {
        "ticks": {"type": "string", "pattern": "^[0-9]+$"},
        "observed_at": {"type": "integer"},
    },
    "required": ["ticks", "observed_at"],
    "additionalProperties": False,
}
_SCREEN_ROW_PROPERTIES = {
    "listing_id": {"type": "string"},
    "instrument": {"type": "string"},
    "membership_change_id": {"type": "string"},
    "membership_effective_at": {"type": "integer"},
    "membership_observed_at": {"type": "integer"},
    "rank": {"type": ["integer", "null"], "minimum": 1, "maximum": 5000},
    "return_units": {"type": ["string", "null"], "pattern": "^-?[0-9]+$"},
    "baseline": _CLOSE_SCHEMA,
    "current": _CLOSE_SCHEMA,
}
_SCREEN_WITHDRAWAL_PROPERTIES = {
    "baseline_withdrawn_at": {"type": "integer"},
    "current_withdrawn_at": {"type": "integer"},
}
_SCREEN_PAGE_PROPERTIES = {
    "universe": {"type": "string"},
    "total_rows": {"type": "integer", "minimum": 0, "maximum": 5000},
    "offset": {"type": "integer", "minimum": 0, "maximum": 5000},
    "next_offset": {"type": ["integer", "null"], "minimum": 0, "maximum": 5000},
    "rows": {
        "type": "array", "maxItems": MAX_ROWS,
        "items": {
            "type": "object",
            "properties": {**_SCREEN_ROW_PROPERTIES, **_SCREEN_WITHDRAWAL_PROPERTIES},
            "required": list(_SCREEN_ROW_PROPERTIES),
            "additionalProperties": False,
        },
    },
}
_SCREEN_BREADTH_PROPERTIES = {
    **{key: {"type": "integer", "minimum": 0, "maximum": 5000}
       for key in ("advancing", "declining", "unchanged", "missing")},
    "net_advances": {"type": ["integer", "null"], "minimum": -5000, "maximum": 5000},
}
SCREEN_OUTPUT_SCHEMA = {
    "type": "object",
    "properties": {
        **_SCREEN_PAGE_PROPERTIES,
        "breadth": {"type": "object", "properties": _SCREEN_BREADTH_PROPERTIES,
                    "required": list(_SCREEN_BREADTH_PROPERTIES), "additionalProperties": False},
    },
    "required": list(_SCREEN_PAGE_PROPERTIES),
    "additionalProperties": False,
}
SCREEN_TOOL = {
    "name": SCREEN_TOOL_NAME,
    "description": "Rank effective universe members by price return at the requested baseline and effective times using only reports visible at the independent knowledge cutoff. Missing close endpoints leave the listing unranked. Select include_breadth for full-snapshot counts on every page.",
    "annotations": TOOL["annotations"],
    "inputSchema": SCREEN_INPUT_SCHEMA,
    "outputSchema": SCREEN_OUTPUT_SCHEMA,
}

_UNIVERSE_TOTAL_RETURN_INPUT_PROPERTIES = {
    **{key: value for key, value in SCREEN_INPUT_SCHEMA["properties"].items() if key != "include_breadth"},
    "calendar_csv": {"type": "string", "minLength": 1, "maxLength": _MAX_SESSION_CALENDAR_BYTES},
    "currency": {"type": "string", "pattern": "^[A-Z]{3}$"},
    **{key: {"type": "string", "maxLength": 1024 * 1024} for key in ("splits_csv", "dividends_csv")},
}
_UNIVERSE_TOTAL_RETURN_REQUIRED = [*SCREEN_INPUT_SCHEMA["required"], "calendar_csv", "currency"]
_UNIVERSE_TOTAL_RETURN_ACTIONS = ("splits_csv", "dividends_csv")
_UNIVERSE_TOTAL_RETURN_WINDOW = {
    "index_ticks": {"type": "string", "pattern": "^(0|[1-9][0-9]{0,38})$"},
    "percent_ticks": {"type": "string", "pattern": "^-?(0|[1-9][0-9]{0,38})$"},
    **{key: {"type": "integer", "minimum": 0, "maximum": 0xffffffff} for key in ("split_count", "dividend_count")},
    **{key: {"type": ["integer", "null"]} for key in ("split_report_at", "dividend_report_at")},
}
_UNIVERSE_TOTAL_RETURN_ROW = {
    **{key: value for key, value in _SCREEN_ROW_PROPERTIES.items() if key != "return_units"},
    "status": {"enum": list(_UNIVERSE_TOTAL_RETURN_STATUSES)},
    "missing_close_at": {"type": ["integer", "null"]},
    "window": {"type": ["object", "null"], "properties": _UNIVERSE_TOTAL_RETURN_WINDOW,
               "required": list(_UNIVERSE_TOTAL_RETURN_WINDOW), "additionalProperties": False},
}
_TOTAL_RETURN_WITHDRAWAL = "missing_close_withdrawn_at"
_TOTAL_RETURN_WITHDRAWAL_PROPERTY = {_TOTAL_RETURN_WITHDRAWAL: {"type": "integer"}}
_UNIVERSE_TOTAL_RETURN_OUTPUT = {
    **_SCREEN_PAGE_PROPERTIES,
    **{key: _UTC_SCHEMA for key in ("baseline_at", "effective_at", "known_at")},
    "currency": _UNIVERSE_TOTAL_RETURN_INPUT_PROPERTIES["currency"],
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": {
        "type": "object", "properties": {**_UNIVERSE_TOTAL_RETURN_ROW, **_TOTAL_RETURN_WITHDRAWAL_PROPERTY},
        "required": list(_UNIVERSE_TOTAL_RETURN_ROW), "additionalProperties": False,
    }},
}
UNIVERSE_TOTAL_RETURN_TOOL = {
    "name": UNIVERSE_TOTAL_RETURN_TOOL_NAME,
    "description": "Rank effective universe members by linked gross return through the selected calendar close. Uses raw close revisions, splits and gross dividends available at the independent knowledge cutoff and identifies any missing close.",
    "annotations": TOOL["annotations"],
    "inputSchema": {"type": "object", "properties": _UNIVERSE_TOTAL_RETURN_INPUT_PROPERTIES,
                    "required": _UNIVERSE_TOTAL_RETURN_REQUIRED, "additionalProperties": False},
    "outputSchema": {"type": "object", "properties": _UNIVERSE_TOTAL_RETURN_OUTPUT,
                     "required": list(_UNIVERSE_TOTAL_RETURN_OUTPUT), "additionalProperties": False},
}

_UNIVERSE_NET_TOTAL_RETURN_OUTPUT = {
    **_UNIVERSE_TOTAL_RETURN_OUTPUT,
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": {
        "type": "object",
        "properties": {
            **_UNIVERSE_TOTAL_RETURN_ROW,
            **_TOTAL_RETURN_WITHDRAWAL_PROPERTY,
            "status": {"enum": [*_UNIVERSE_TOTAL_RETURN_STATUSES, "missing-withholding"]},
            "missing_withholding_at": {"type": "integer"},
        },
        "required": list(_UNIVERSE_TOTAL_RETURN_ROW), "additionalProperties": False,
    }},
}
UNIVERSE_NET_TOTAL_RETURN_TOOL = {
    **UNIVERSE_TOTAL_RETURN_TOOL,
    "name": UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME,
    "description": "Rank effective universe members by linked net return using reported dividend withholding at the independent knowledge cutoff. Identify missing closes and the first close affected by unreported withholding.",
    "outputSchema": {"type": "object", "properties": _UNIVERSE_NET_TOTAL_RETURN_OUTPUT,
                     "required": list(_UNIVERSE_NET_TOTAL_RETURN_OUTPUT), "additionalProperties": False},
}

_RANK_TIMES = ("baseline_at", "before_effective_at", "before_known_at", "after_effective_at", "after_known_at")
RANK_COMPARISON_INPUT_SCHEMA = {
    "type": "object",
    "properties": {
        **{key: SCREEN_INPUT_SCHEMA["properties"][key] for key in ("membership_csv", "prices_csv", "offset", "limit")},
        **{key: _UTC_SCHEMA for key in _RANK_TIMES},
    },
    "required": ["membership_csv", "prices_csv", *_RANK_TIMES],
    "additionalProperties": False,
}
_RANK_LEG_PROPERTIES = {
    "status": {"enum": ["member", "removed", "delisted", None]},
    "change_id": {"type": ["string", "null"]},
    "effective_at": {"type": ["integer", "null"]},
    "observed_at": {"type": ["integer", "null"]},
    **{key: _SCREEN_ROW_PROPERTIES[key] for key in ("rank", "return_units", "baseline", "current")},
}
_RANK_LEG_SCHEMA = {
    "type": "object", "properties": {**_RANK_LEG_PROPERTIES, **_SCREEN_WITHDRAWAL_PROPERTIES},
    "required": list(_RANK_LEG_PROPERTIES), "additionalProperties": False,
}
_RANK_ROW_PROPERTIES = {
    "listing_id": {"type": "string"}, "instrument": {"type": "string"},
    "before": _RANK_LEG_SCHEMA, "after": _RANK_LEG_SCHEMA,
    "rank_move": {"type": ["integer", "null"], "minimum": -4999, "maximum": 4999},
}
_RANK_OUTPUT_PROPERTIES = {
    **_SCREEN_PAGE_PROPERTIES,
    **{key: _UTC_SCHEMA for key in _RANK_TIMES},
    "rows": {
        "type": "array", "maxItems": MAX_ROWS,
        "items": {"type": "object", "properties": _RANK_ROW_PROPERTIES,
                  "required": list(_RANK_ROW_PROPERTIES), "additionalProperties": False},
    },
}
RANK_COMPARISON_TOOL = {
    "name": RANK_COMPARISON_TOOL_NAME,
    "description": "Compare rank snapshots at two independent effective and known cutoffs. Reuse the same inputs with next_offset for the next page.",
    "annotations": TOOL["annotations"],
    "inputSchema": RANK_COMPARISON_INPUT_SCHEMA,
    "outputSchema": {"type": "object", "properties": _RANK_OUTPUT_PROPERTIES,
                     "required": list(_RANK_OUTPUT_PROPERTIES), "additionalProperties": False},
}


_FINANCIAL_CSV_SCHEMA = {"type": "string", "minLength": 1, "maxLength": _MAX_FINANCIAL_CSV}
_IDENTIFIER_SCHEMA = {"type": "string", "pattern": "^[A-Za-z0-9._-]{1,40}$"}
_CURRENCY_SCHEMA = {"type": "string", "pattern": "^[A-Z]{3}$"}
_TIME_SCHEMA = {"type": "integer"}
_TICKS_SCHEMA = {"type": "string", "pattern": "^-?(?:0|[1-9][0-9]{0,38})$"}
_OPTIONAL_TICKS_SCHEMA = {**_TICKS_SCHEMA, "type": ["string", "null"]}
_FLOW_FIELDS = ("revenue", "common_net_income", "operating_cash_flow")
_FILING_FIELDS = (*_FLOW_FIELDS, "common_equity")
_MULTIPLE_STATUSES = ["missing-filing", "missing-cap", "currency", "missing-denominator", "nonpositive-denominator"]
_TRAILING_STATUSES = ["insufficient-quarters", "noncontiguous", "currency"]


def _object_schema(properties: dict, *, nullable: bool = False, optional: tuple[str, ...] = ()) -> dict:
    return {
        "type": ["object", "null"] if nullable else "object",
        "properties": properties,
        "required": [name for name in properties if name not in optional],
        "additionalProperties": False,
    }


_SECTOR_TIMES = ("baseline_at", "effective_at", "known_at")
_SECTOR_HEATMAP_INPUT = _object_schema({
    **{key: SCREEN_INPUT_SCHEMA["properties"][key]
       for key in ("membership_csv", "prices_csv", *_SECTOR_TIMES, "offset", "limit")},
    "sectors_csv": {"type": "string", "minLength": 1, "maxLength": 1024 * 1024},
}, optional=("offset", "limit"))
_SECTOR_LISTING = _object_schema({
    **{key: _SCREEN_ROW_PROPERTIES[key] for key in ("listing_id", "instrument", "rank", "return_units")},
    "weight": {"type": ["integer", "null"], "minimum": 0, "maximum": 1_000_000},
    "classification_effective_at": {"type": ["integer", "null"]},
    "classification_observed_at": {"type": ["integer", "null"]},
    "contribution": _OPTIONAL_TICKS_SCHEMA,
})
_SECTOR_TOTALS = {
    "breadth": _object_schema(_SCREEN_BREADTH_PROPERTIES),
    **{key: {"type": "integer", "minimum": 0, "maximum": 5_000_000_000}
       for key in ("known_weight", "covered_weight")},
    "contribution": _OPTIONAL_TICKS_SCHEMA,
}
_SECTOR_GROUP = _object_schema({
    "sector": {"type": ["string", "null"], "minLength": 1, "maxLength": 40},
    **_SECTOR_TOTALS,
    "weighted_return": _OPTIONAL_TICKS_SCHEMA,
    "listings": {"type": "array", "minItems": 1, "maxItems": MAX_ROWS, "items": _SECTOR_LISTING},
})
SECTOR_HEATMAP_TOOL = {
    "name": SECTOR_HEATMAP_TOOL_NAME,
    "description": "Show exact sector breadth, weights and contributions at independent effective and knowledge cutoffs. Pages keep the full sector and snapshot totals. Reuse the same CSVs and cutoffs with next_offset to continue.",
    "annotations": TOOL["annotations"],
    "inputSchema": _SECTOR_HEATMAP_INPUT,
    "outputSchema": _object_schema({
        **{key: _SCREEN_PAGE_PROPERTIES[key] for key in ("universe", "offset", "next_offset")},
        **{key: _UTC_SCHEMA for key in _SECTOR_TIMES},
        **{key: _SCREEN_PAGE_PROPERTIES["total_rows"] for key in ("total_groups", "total_listings")},
        **_SECTOR_TOTALS,
        "groups": {"type": "array", "maxItems": MAX_ROWS, "items": _SECTOR_GROUP},
    }),
}


_SECTOR_RETURN_PROPERTIES = {
    **_UNIVERSE_TOTAL_RETURN_INPUT_PROPERTIES,
    "sectors_csv": _SECTOR_HEATMAP_INPUT["properties"]["sectors_csv"],
}
_SECTOR_RETURN_REQUIRED = [*_UNIVERSE_TOTAL_RETURN_REQUIRED, "sectors_csv"]

def _sector_return_page_schema(ranking: dict) -> dict:
    listing = _object_schema({
        **{key: _SECTOR_LISTING["properties"][key]
           for key in ("weight", "classification_effective_at", "classification_observed_at", "contribution")},
        "ranking": ranking,
    })
    group = _object_schema({
        **_SECTOR_GROUP["properties"],
        "listings": {**_SECTOR_GROUP["properties"]["listings"], "items": listing},
    })
    return _object_schema({
        **{key: _SCREEN_PAGE_PROPERTIES[key] for key in ("universe", "offset", "next_offset")},
        **{key: _UTC_SCHEMA for key in _SECTOR_TIMES},
        "currency": _CURRENCY_SCHEMA,
        "total_listings": _SCREEN_PAGE_PROPERTIES["total_rows"],
        "total_groups": _SCREEN_PAGE_PROPERTIES["total_rows"],
        **_SECTOR_TOTALS,
        "groups": {"type": "array", "maxItems": MAX_ROWS, "items": group},
    })


_GROSS_SECTOR_PAGE = _sector_return_page_schema(_object_schema(
    {**_UNIVERSE_TOTAL_RETURN_ROW, **_TOTAL_RETURN_WITHDRAWAL_PROPERTY}, optional=(_TOTAL_RETURN_WITHDRAWAL,),
))
_NET_SECTOR_PAGE = _sector_return_page_schema(_UNIVERSE_NET_TOTAL_RETURN_OUTPUT["rows"]["items"])
_SECTOR_RETURN_OPTIONAL = ("offset", "limit", *_UNIVERSE_TOTAL_RETURN_ACTIONS)
GROSS_SECTOR_HEATMAP_TOOL = {
    "name": GROSS_SECTOR_HEATMAP_TOOL_NAME,
    "description": "Attribute point-in-time gross total returns by sector and weight. Each page keeps the full universe and returned sector totals. Reuse the same authorized CSVs and cutoffs with next_offset.",
    "annotations": TOOL["annotations"],
    "inputSchema": _object_schema(_SECTOR_RETURN_PROPERTIES, optional=_SECTOR_RETURN_OPTIONAL),
    "outputSchema": _GROSS_SECTOR_PAGE,
}

NET_SECTOR_HEATMAP_TOOL = {
    **GROSS_SECTOR_HEATMAP_TOOL,
    "name": NET_SECTOR_HEATMAP_TOOL_NAME,
    "description": "Attribute point-in-time net total returns by sector using reported dividend withholding. Each page keeps the full universe and returned sector totals and identifies missing closes and withholding.",
    "outputSchema": _NET_SECTOR_PAGE,
}

_LINKED_RANK_COMPARISON_PROPERTIES = {
    **{key: value for key, value in _UNIVERSE_TOTAL_RETURN_INPUT_PROPERTIES.items()
       if key not in ("effective_at", "known_at")},
    **{key: _UTC_SCHEMA for key in _RANK_TIMES},
}
_LINKED_RANK_COMPARISON_REQUIRED = [
    key for key in _LINKED_RANK_COMPARISON_PROPERTIES if key not in _SECTOR_RETURN_OPTIONAL
]


def _linked_rank_comparison_tool(name: str, basis: str, rank_output: dict) -> dict:
    ranking = {**rank_output["rows"]["items"], "type": ["object", "null"]}
    membership = _object_schema({
        "state": {"enum": ["member", "removed", "delisted"]},
        "change_id": _IDENTIFIER_SCHEMA, "effective_at": _TIME_SCHEMA, "observed_at": _TIME_SCHEMA,
    }, nullable=True)
    leg = _object_schema({"membership": membership, "ranking": ranking})
    rows = _object_schema({
        "listing_id": _IDENTIFIER_SCHEMA, "instrument": {"type": "string"},
        "before": leg, "after": leg, "rank_move": _RANK_ROW_PROPERTIES["rank_move"],
        "return_change_ticks": _OPTIONAL_TICKS_SCHEMA,
    })
    return {
        "name": name,
        "description": f"Compare linked {basis} ranks at independent cutoffs on a common baseline. "
                       "Reuse the same inputs with next_offset to continue by stable listing ID.",
        "annotations": TOOL["annotations"],
        "inputSchema": _object_schema(_LINKED_RANK_COMPARISON_PROPERTIES, optional=_SECTOR_RETURN_OPTIONAL),
        "outputSchema": _object_schema({
            **_SCREEN_PAGE_PROPERTIES, **{key: _UTC_SCHEMA for key in _RANK_TIMES},
            "currency": _CURRENCY_SCHEMA, "rows": {"type": "array", "maxItems": MAX_ROWS, "items": rows},
        }),
    }


LINKED_RANK_COMPARISON_TOOL = _linked_rank_comparison_tool(
    LINKED_RANK_COMPARISON_TOOL_NAME, "gross", _UNIVERSE_TOTAL_RETURN_OUTPUT,
)
NET_LINKED_RANK_COMPARISON_TOOL = _linked_rank_comparison_tool(
    NET_LINKED_RANK_COMPARISON_TOOL_NAME, "net", _UNIVERSE_NET_TOTAL_RETURN_OUTPUT,
)

_SECTOR_COMPARISON_PROPERTIES = {
    **{key: value for key, value in _SECTOR_RETURN_PROPERTIES.items() if key not in ("effective_at", "known_at")},
    **{f"{side}_{key}": _UTC_SCHEMA for side in ("before", "after") for key in ("effective_at", "known_at")},
}
_SECTOR_COMPARISON_REQUIRED = [
    key for key in _SECTOR_COMPARISON_PROPERTIES if key not in _SECTOR_RETURN_OPTIONAL
]

def _sector_comparison_schema(page: dict) -> dict:
    return _object_schema({
        **{key: _SCREEN_PAGE_PROPERTIES[key] for key in ("offset", "next_offset")},
        "before": page,
        "after": page,
    })


GROSS_SECTOR_COMPARISON_TOOL = {
    "name": GROSS_SECTOR_COMPARISON_TOOL_NAME,
    "description": "Compare gross sector snapshots at two independent cutoff pairs. Each side keeps its full aggregates. Use the shared next_offset to continue while either side has listings.",
    "annotations": TOOL["annotations"],
    "inputSchema": _object_schema(_SECTOR_COMPARISON_PROPERTIES, optional=_SECTOR_RETURN_OPTIONAL),
    "outputSchema": _sector_comparison_schema(_GROSS_SECTOR_PAGE),
}
NET_SECTOR_COMPARISON_TOOL = {
    **GROSS_SECTOR_COMPARISON_TOOL,
    "name": NET_SECTOR_COMPARISON_TOOL_NAME,
    "description": "Compare net sector snapshots at two independent cutoff pairs using reported dividend withholding. Both sides retain full aggregates and evidence with a shared continuation offset.",
    "outputSchema": _sector_comparison_schema(_NET_SECTOR_PAGE),
}


_BREADTH_SERIES_TIMES = ("from_at", "through_at", "known_at")
_BREADTH_SERIES_REQUIRED_TEXT = ("membership_csv", "prices_csv", *_BREADTH_SERIES_TIMES)
_BREADTH_SERIES_INPUT = _object_schema({
    **{key: SCREEN_INPUT_SCHEMA["properties"][key] for key in ("membership_csv", "prices_csv")},
    **{key: _UTC_SCHEMA for key in _BREADTH_SERIES_TIMES},
    "interval_seconds": {"type": "integer", "minimum": 1, "maximum": 0xffffffff},
    "offset": {"type": "integer", "minimum": 0, "maximum": MAX_ROWS, "default": 0},
    "limit": SCREEN_INPUT_SCHEMA["properties"]["limit"],
}, optional=("offset", "limit"))
_BREADTH_SERIES_POINT = _object_schema({
    "baseline_at": _TIME_SCHEMA,
    "effective_at": _TIME_SCHEMA,
    "breadth": _object_schema(_SCREEN_BREADTH_PROPERTIES),
    "cumulative_net_advances": {"type": ["integer", "null"]},
})
BREADTH_SERIES_TOOL = {
    "name": BREADTH_SERIES_TOOL_NAME,
    "description": "Count exact close directions in the effective universe over complete UTC intervals using one independent knowledge cutoff. Reuse the same inputs with next_offset to page without resetting cumulative net advances.",
    "annotations": TOOL["annotations"],
    "inputSchema": _BREADTH_SERIES_INPUT,
    "outputSchema": _object_schema({
        "universe": _SCREEN_PAGE_PROPERTIES["universe"],
        "total_points": {"type": "integer", "minimum": 0, "maximum": MAX_ROWS},
        "offset": {"type": "integer", "minimum": 0, "maximum": MAX_ROWS},
        "next_offset": {"type": ["integer", "null"], "minimum": 0, "maximum": MAX_ROWS},
        "points": {"type": "array", "maxItems": MAX_ROWS, "items": _BREADTH_SERIES_POINT},
    }),
}


FINANCIAL_INPUT_SCHEMA = {
    **_object_schema({
        "filings_csv": _FINANCIAL_CSV_SCHEMA,
        "capitalization_csv": _FINANCIAL_CSV_SCHEMA,
        "issuer": _IDENTIFIER_SCHEMA,
        "valuation_at": _UTC_SCHEMA,
        "known_at": _UTC_SCHEMA,
    }),
    "required": ["filings_csv", "issuer", "valuation_at", "known_at"],
}
_FILING_PROPERTIES = {
    "source_id": _IDENTIFIER_SCHEMA,
    "fiscal_start": _TIME_SCHEMA,
    "fiscal_end": _TIME_SCHEMA,
    "published_at": _TIME_SCHEMA,
    "observed_at": _TIME_SCHEMA,
    "currency": _CURRENCY_SCHEMA,
    **{field: _OPTIONAL_TICKS_SCHEMA for field in _FILING_FIELDS},
}
_MULTIPLE_SCHEMAS = [
    _object_schema({"kind": {"const": "value"}, "units": _TICKS_SCHEMA}),
    _object_schema({"kind": {"enum": _MULTIPLE_STATUSES}, "units": {"type": "null"}}),
]
_MULTIPLE_SCHEMA = {"anyOf": _MULTIPLE_SCHEMAS}
_OPTIONAL_MULTIPLE_SCHEMA = {"anyOf": [*_MULTIPLE_SCHEMAS, {"type": "null"}]}
FINANCIAL_OUTPUT_SCHEMA = _object_schema({
    "issuer": _IDENTIFIER_SCHEMA,
    "valuation_at": _UTC_SCHEMA,
    "known_at": _UTC_SCHEMA,
    "filing": _object_schema(_FILING_PROPERTIES, nullable=True),
    "market_cap": _object_schema({
        "source_id": _IDENTIFIER_SCHEMA,
        "at": _TIME_SCHEMA,
        "observed_at": _TIME_SCHEMA,
        "currency": _CURRENCY_SCHEMA,
        "ticks": _TICKS_SCHEMA,
    }, nullable=True),
    "annual_valuation": _object_schema(dict.fromkeys(("price_earnings", "price_sales", "price_book"), _MULTIPLE_SCHEMA)),
    "quarters": {"type": "array", "maxItems": 4, "items": _object_schema(_FILING_PROPERTIES)},
    "trailing": {"anyOf": [
        _object_schema({"kind": {"const": "available"}, "currency": _CURRENCY_SCHEMA,
                        **{field: _OPTIONAL_TICKS_SCHEMA for field in _FLOW_FIELDS}}),
        _object_schema({"kind": {"enum": _TRAILING_STATUSES}, "currency": {"type": "null"},
                        **dict.fromkeys(_FLOW_FIELDS, {"type": "null"})}),
    ]},
    "quarterly_valuation": _object_schema({
        "price_earnings": _OPTIONAL_MULTIPLE_SCHEMA,
        "price_sales": _OPTIONAL_MULTIPLE_SCHEMA,
        "price_book": _MULTIPLE_SCHEMA,
    }),
})
FINANCIAL_TOOL = {
    "name": FINANCIAL_TOOL_NAME,
    "description": "Replay annual and quarterly filings and their valuations at independent UTC cutoffs. Accepts CSV contents and returns exact millionths as decimal strings.",
    "annotations": TOOL["annotations"],
    "inputSchema": FINANCIAL_INPUT_SCHEMA,
    "outputSchema": FINANCIAL_OUTPUT_SCHEMA,
}


_VALUATION_INPUT = _object_schema({
    "membership_csv": _FINANCIAL_CSV_SCHEMA, "issuer_links_csv": _FINANCIAL_CSV_SCHEMA,
    "filings_csv": _FINANCIAL_CSV_SCHEMA, "capitalization_csv": _FINANCIAL_CSV_SCHEMA,
    "effective_at": _UTC_SCHEMA, "known_at": _UTC_SCHEMA,
    "metric": {"enum": ["price-earnings", "price-sales", "price-book"]}, "basis": {"enum": ["annual", "trailing"]},
    **{key: SCREEN_INPUT_SCHEMA["properties"][key] for key in ("offset", "limit")},
}, optional=("offset", "limit"))
_VALUATION_ROW = _object_schema({
    "listing_id": _IDENTIFIER_SCHEMA, "instrument": {"type": "string"},
    **{name: _SCREEN_ROW_PROPERTIES[name] for name in
       ("membership_change_id", "membership_effective_at", "membership_observed_at", "rank")},
    "issuer_link": _object_schema({
        "issuer_id": {**_IDENTIFIER_SCHEMA, "type": ["string", "null"]},
        "effective_at": _TIME_SCHEMA, "observed_at": _TIME_SCHEMA,
    }, nullable=True),
    "status": {"enum": ["complete", "missing-issuer", *_MULTIPLE_STATUSES, "insufficient-quarters", "noncontiguous-quarters"]},
    "multiple_ticks": _OPTIONAL_TICKS_SCHEMA, "denominator_ticks": _OPTIONAL_TICKS_SCHEMA,
    "market_cap": FINANCIAL_OUTPUT_SCHEMA["properties"]["market_cap"],
    "filings": {"type": "array", "maxItems": 4, "items": _object_schema(_FILING_PROPERTIES)},
})
UNIVERSE_VALUATION_TOOL = {
    "name": UNIVERSE_VALUATION_TOOL_NAME,
    "description": "Rank the effective universe by annual or trailing P/E, P/S or P/B using issuer links, filings and capitalization known at the cutoff.",
    "annotations": TOOL["annotations"],
    "inputSchema": _VALUATION_INPUT,
    "outputSchema": _object_schema({
        **_SCREEN_PAGE_PROPERTIES,
        **{key: _VALUATION_INPUT["properties"][key] for key in ("effective_at", "known_at", "metric", "basis")},
        "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _VALUATION_ROW},
    }),
}


_SECTOR_VALUATION_INPUT = _object_schema({
    **_VALUATION_INPUT["properties"], "sectors_csv": _FINANCIAL_CSV_SCHEMA,
}, optional=("offset", "limit"))
_SECTOR_VALUATION_LISTING = _object_schema({
    "ranking": _VALUATION_ROW, "sector_rank": {"type": ["integer", "null"]},
    **{key: {"type": ["integer", "null"]} for key in ("classification_effective_at", "classification_observed_at")},
})
_SECTOR_VALUATION_GROUP = _object_schema({
    "sector": {"type": ["string", "null"]}, "member_count": _TIME_SCHEMA, "covered_count": _TIME_SCHEMA,
    "median_ticks": _OPTIONAL_TICKS_SCHEMA,
    "listings": {"type": "array", "maxItems": MAX_ROWS, "items": _SECTOR_VALUATION_LISTING},
})
SECTOR_VALUATION_TOOL = {
    "name": SECTOR_VALUATION_TOOL_NAME,
    "description": "Group point-in-time valuation by known sectors and return sector ranks, valuation coverage and exact medians with resumable listing pages.",
    "annotations": TOOL["annotations"],
    "inputSchema": _SECTOR_VALUATION_INPUT,
    "outputSchema": _object_schema({
        **_SCREEN_PAGE_PROPERTIES,
        **{key: _VALUATION_INPUT["properties"][key] for key in ("effective_at", "known_at", "metric", "basis")},
        "covered_count": _TIME_SCHEMA,
        "groups": {"type": "array", "maxItems": MAX_ROWS, "items": _SECTOR_VALUATION_GROUP},
    }),
}


_OPTION_CSV_SCHEMA = {"type": "string", "minLength": 1, "maxLength": _MAX_OPTION_CSV}
_U32_MAX = (1 << 32) - 1
_MAX_OPTION_AGE = 300
_DEFAULT_OPTION_PAGE = 200
_OPTION_QUERY_PROPERTIES = {
    "underlying_csv": _OPTION_CSV_SCHEMA,
    "quotes_csv": _OPTION_CSV_SCHEMA,
    "effective_at": _UTC_SCHEMA,
    "known_at": _UTC_SCHEMA,
}
_OPTION_QUERY_FIELDS = list(_OPTION_QUERY_PROPERTIES)
_OPTION_AGE_SCHEMA = {"type": "integer", "minimum": 0, "maximum": _U32_MAX, "default": _MAX_OPTION_AGE}
OPTION_SNAPSHOT_INPUT = {
    **_object_schema({
        **_OPTION_QUERY_PROPERTIES,
        "max_age": _OPTION_AGE_SCHEMA,
        "offset": {"type": "integer", "minimum": 0, "maximum": _MAX_OPTION_ROWS, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": MAX_ROWS, "default": _DEFAULT_OPTION_PAGE},
    }),
    "required": _OPTION_QUERY_FIELDS,
}
_OPTION_QUOTE_CLOCKS = dict.fromkeys(("quote_at", "observed_at"), _TIME_SCHEMA)
_OPTION_QUOTE = _object_schema({
    "contract_id": _IDENTIFIER_SCHEMA,
    "expiration": _TIME_SCHEMA,
    "strike_ticks": _TICKS_SCHEMA,
    "side": {"enum": ["call", "put"]},
    "exercise_style": {"enum": ["european", "american"]},
    **_OPTION_QUOTE_CLOCKS,
    "bid_ticks": _OPTIONAL_TICKS_SCHEMA,
    "ask_ticks": _OPTIONAL_TICKS_SCHEMA,
    "status": {"enum": ["ok", *sorted(_OPTION_STATUSES)]},
    "analytics": _object_schema(
        dict.fromkeys(("volatility", "price", "delta", "gamma", "vega", "theta", "rho"), {"type": "number"}),
        nullable=True,
    ),
})
OPTION_SNAPSHOT_OUTPUT = _object_schema({
    "instrument": {"type": "string", "pattern": "^[A-Z0-9._/-]{1,32}:[A-Z0-9._/-]{1,32}$"},
    "currency": _CURRENCY_SCHEMA,
    "effective_at": _UTC_SCHEMA,
    "known_at": _UTC_SCHEMA,
    "underlying": _object_schema({
        **_OPTION_QUOTE_CLOCKS,
        **dict.fromkeys(("spot_ticks", "rate_units", "dividend_yield_units"), _TICKS_SCHEMA),
    }, nullable=True),
    "total_rows": {"type": "integer", "minimum": 0, "maximum": _MAX_OPTION_ROWS},
    "offset": {"type": "integer", "minimum": 0, "maximum": _MAX_OPTION_ROWS},
    "next_offset": {"type": ["integer", "null"], "minimum": 0, "maximum": _MAX_OPTION_ROWS},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _OPTION_QUOTE},
})
OPTION_SNAPSHOT_TOOL = {
    "name": OPTION_SNAPSHOT_TOOL_NAME,
    "description": (
        "Replay option quotes and European analytics from supplied underlying and option CSV contents at "
        "independent effective and known UTC times. Reuse the same inputs with next_offset for another page."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": OPTION_SNAPSHOT_INPUT,
    "outputSchema": OPTION_SNAPSHOT_OUTPUT,
}


_AMERICAN_OPTION_FIELDS = [*_OPTION_QUERY_FIELDS, "contract_id"]
AMERICAN_OPTION_INPUT = {
    **_object_schema({
        **_OPTION_QUERY_PROPERTIES,
        "contract_id": _IDENTIFIER_SCHEMA,
        "max_age": _OPTION_AGE_SCHEMA,
        "steps": {"type": "integer", "minimum": 1, "maximum": 256, "default": 128},
        "volatility": {"type": "number", "minimum": 0, "maximum": 10},
        "cash_dividends_csv": {"type": "string", "minLength": 1, "maxLength": _MAX_OPTION_DIVIDEND_CSV},
    }),
    "required": _AMERICAN_OPTION_FIELDS,
}
AMERICAN_OPTION_OUTPUT = _object_schema({
    "contract_id": _IDENTIFIER_SCHEMA,
    "currency": _CURRENCY_SCHEMA,
    "effective_at": _UTC_SCHEMA,
    "known_at": _UTC_SCHEMA,
    "status": {"enum": ["value", "missing-contract", "european-contract", *sorted(_OPTION_STATUSES)]},
    "price": {"type": ["number", "null"], "minimum": 0},
    "volatility": {"type": ["number", "null"], "minimum": 0, "maximum": 10},
    "dividends": {
        "type": "array", "maxItems": 1000,
        "items": _object_schema({
            "id": _IDENTIFIER_SCHEMA,
            **dict.fromkeys(("announced_at", "ex_at", "pay_at", "observed_at"), _TIME_SCHEMA),
            "currency": _CURRENCY_SCHEMA,
            "amount_per_share_ticks": _TICKS_SCHEMA,
        }),
    },
})
AMERICAN_OPTION_TOOL = {
    "name": AMERICAN_OPTION_TOOL_NAME,
    "description": (
        "Price an observed American option at the supplied annual volatility or solve its bid-ask midpoint. "
        "An optional cash CSV applies dividend reports known at the requested cutoffs and returns their provenance."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": AMERICAN_OPTION_INPUT,
    "outputSchema": AMERICAN_OPTION_OUTPUT,
}

_PORTFOLIO_TIMES = dict.fromkeys(("from_at", "through_at", "known_at"), _UTC_SCHEMA)
_PORTFOLIO_MAX_PAGE = 250
_PORTFOLIO_MAX_PATHS = 10_000
_PORTFOLIO_INTEGERS = {
    "interval_seconds": (1, _U32_MAX), "fee_basis_points": (0, 10_000),
    "paths": (1, _PORTFOLIO_MAX_PATHS), "horizon": (1, 1_000),
}
_PORTFOLIO_VALUE_FIELDS = ("ending_value", "drawdown_millionths", "fees")
_PORTFOLIO_SEED = r"(?:0|[1-9][0-9]{0,19})"
_PORTFOLIO_TEXT = {
    **{name: SCREEN_INPUT_SCHEMA["properties"][name] for name in ("membership_csv", "prices_csv")},
    **_PORTFOLIO_TIMES,
    "starting_value": {"type": "string", "pattern": f"^{_PORTFOLIO_START}$"},
    "seed": {"type": "string", "pattern": f"^{_PORTFOLIO_SEED}$"},
}
_PORTFOLIO_ALLOCATION = {
    "listing_id": _IDENTIFIER_SCHEMA,
    "weight_basis_points": {"type": "integer", "minimum": 1, "maximum": 10_000},
}
PORTFOLIO_SCENARIOS_INPUT = {
    **_object_schema({
        **_PORTFOLIO_TEXT,
        **{name: {"type": "integer", "minimum": low, "maximum": high}
           for name, (low, high) in _PORTFOLIO_INTEGERS.items()},
        "allocations": {"type": "array", "minItems": 2, "maxItems": 16, "items": _object_schema(_PORTFOLIO_ALLOCATION)},
        "block_size": {"type": "integer", "minimum": 1, "maximum": 1_000, "default": 1},
        "offset": {"type": "integer", "minimum": 0, "maximum": _PORTFOLIO_MAX_PATHS, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": _PORTFOLIO_MAX_PAGE, "default": 100},
    }),
    "required": [*_PORTFOLIO_TEXT, *_PORTFOLIO_INTEGERS, "allocations"],
}
PORTFOLIO_SCENARIOS_OUTPUT = _object_schema({
    **_PORTFOLIO_TIMES,
    "seed": _PORTFOLIO_TEXT["seed"],
    "horizon": PORTFOLIO_SCENARIOS_INPUT["properties"]["horizon"],
    "block_size": {"type": "integer", "minimum": 1, "maximum": 1_000},
    **dict.fromkeys(("expected_vectors", "eligible_vectors", "eligible_blocks"),
                    {"type": "integer", "minimum": 1, "maximum": 100_000}),
    "loss_paths": {"type": "integer", "minimum": 0, "maximum": _PORTFOLIO_MAX_PATHS},
    "total_paths": PORTFOLIO_SCENARIOS_INPUT["properties"]["paths"],
    "offset": {"type": "integer", "minimum": 0, "maximum": _PORTFOLIO_MAX_PATHS},
    "next_offset": {"type": ["integer", "null"], "minimum": 0, "maximum": _PORTFOLIO_MAX_PATHS},
    "coverage": {"type": "array", "minItems": 2, "maxItems": 16, "items": _object_schema({
        **_PORTFOLIO_ALLOCATION, "known_returns": {"type": "integer", "minimum": 1, "maximum": 100_000},
    })},
    "percentiles": _object_schema(dict.fromkeys(
        _PORTFOLIO_VALUE_FIELDS, {"type": "array", "minItems": 3, "maxItems": 3, "items": _TICKS_SCHEMA},
    )),
    "paths": {"type": "array", "maxItems": _PORTFOLIO_MAX_PAGE, "items": _object_schema({
        "path_number": {"type": "integer", "minimum": 1, "maximum": _PORTFOLIO_MAX_PATHS},
        **dict.fromkeys(_PORTFOLIO_VALUE_FIELDS, _TICKS_SCHEMA),
    })},
})
PORTFOLIO_SCENARIOS_TOOL = {
    "name": PORTFOLIO_SCENARIOS_TOOL_NAME,
    "description": (
        "Sample seeded joint portfolio return paths from supplied membership and close CSV contents at independent UTC "
        "cutoffs. Choose consecutive moves per block and reuse the same inputs with next_offset for another page."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": PORTFOLIO_SCENARIOS_INPUT,
    "outputSchema": PORTFOLIO_SCENARIOS_OUTPUT,
}


_FX_CURRENCY = {"type": "string", "pattern": "^[A-Z]{3}$"}
_FX_TIMES = dict.fromkeys(("effective_at", "known_at"), _UTC_SCHEMA)
_FX_TEXT = {**_FX_TIMES, "reporting_currency": _FX_CURRENCY}
_FX_OFFSET = {"type": "integer", "minimum": 0, "maximum": _MAX_FX_CURRENCIES}
_FX_AMOUNT = {"currency": _FX_CURRENCY, "subtotal_ticks": _TICKS_SCHEMA}
PORTFOLIO_FX_INPUT = {
    **_object_schema({
        **_FX_TEXT,
        "rates_csv": {"type": "string", "minLength": 1, "maxLength": 1024 * 1024},
        "amounts": {"type": "array", "maxItems": _MAX_FX_CURRENCIES, "items": _object_schema(_FX_AMOUNT)},
        "offset": {**_FX_OFFSET, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": MAX_ROWS, "default": 200},
    }),
    "required": [*_FX_TEXT, "rates_csv", "amounts"],
}
PORTFOLIO_FX_OUTPUT = _object_schema({
    **_FX_TEXT,
    "known_subtotal_ticks": _OPTIONAL_TICKS_SCHEMA,
    "total_rows": _FX_OFFSET,
    "offset": _FX_OFFSET,
    "next_offset": {**_FX_OFFSET, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        **_FX_AMOUNT,
        "converted_ticks": _OPTIONAL_TICKS_SCHEMA,
        "rate": _object_schema({
            "base_currency": _FX_CURRENCY, "quote_currency": _FX_CURRENCY,
            "rate_at": {"type": "integer"}, "observed_at": {"type": "integer"},
            "rate_ticks": _TICKS_SCHEMA, "inverted": {"type": "boolean"},
        }, nullable=True),
    })},
})
PORTFOLIO_FX_TOOL = {
    "name": PORTFOLIO_FX_TOOL_NAME,
    "description": (
        "Translate supplied exact currency subtotals using an FX CSV and independent effective and observation "
        "cutoffs. Read missing rates and direct or reciprocal quote evidence. Reuse the input and next_offset to page."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": PORTFOLIO_FX_INPUT,
    "outputSchema": PORTFOLIO_FX_OUTPUT,
}


_CONCENTRATION_TEXT = {
    **{name: SCREEN_INPUT_SCHEMA["properties"][name] for name in ("membership_csv", "prices_csv")},
    "holdings_csv": {"type": "string", "minLength": 1, "maxLength": 2 * 1024 * 1024},
    **_FX_TIMES,
}
_CONCENTRATION_OFFSET = {"type": "integer", "minimum": 0, "maximum": _MAX_CONCENTRATION_POSITIONS}
EQUITY_CONCENTRATION_INPUT = {
    **_object_schema({
        **_CONCENTRATION_TEXT,
        "offset": {**_CONCENTRATION_OFFSET, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": MAX_ROWS, "default": 200},
    }),
    "required": list(_CONCENTRATION_TEXT),
}
EQUITY_CONCENTRATION_OUTPUT = _object_schema({
    **_FX_TIMES,
    "total_rows": _CONCENTRATION_OFFSET,
    "offset": _CONCENTRATION_OFFSET,
    "next_offset": {**_CONCENTRATION_OFFSET, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "currency": {**_FX_CURRENCY, "type": ["string", "null"]},
        "gross_mark_ticks": _OPTIONAL_TICKS_SCHEMA,
        "listing_id": _IDENTIFIER_SCHEMA,
        "mark_ticks": _OPTIONAL_TICKS_SCHEMA,
        "rank": {"type": ["integer", "null"], "minimum": 1, "maximum": _MAX_CONCENTRATION_POSITIONS},
        "weight_micros": _OPTIONAL_TICKS_SCHEMA,
    })},
})
EQUITY_CONCENTRATION_TOOL = {
    "name": EQUITY_CONCENTRATION_TOOL_NAME,
    "description": (
        "Rank supplied portfolio holdings by absolute share marks within each quote currency at independent UTC "
        "cutoffs. Return missing prices, known gross and exact weights. Reuse the input and next_offset to page."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": EQUITY_CONCENTRATION_INPUT,
    "outputSchema": EQUITY_CONCENTRATION_OUTPUT,
}


_TARGET_REQUIRED = {
    **_CONCENTRATION_TEXT,
    "targets_csv": {"type": "string", "minLength": 1, "maxLength": 2 * 1024 * 1024},
}
_TARGET_OFFSET = {"type": "integer", "minimum": 0, "maximum": _MAX_EQUITY_TARGET_ROWS}
EQUITY_TARGET_INPUT = {
    **_object_schema({
        **_TARGET_REQUIRED,
        "terms_csv": {"type": "string", "maxLength": 1024 * 1024, "default": ""},
        "offset": {**_TARGET_OFFSET, "default": 0},
        "limit": {"type": "integer", "minimum": 1, "maximum": MAX_ROWS, "default": 200},
    }),
    "required": list(_TARGET_REQUIRED),
}
EQUITY_TARGET_OUTPUT = _object_schema({
    **_FX_TIMES,
    "total_rows": _TARGET_OFFSET,
    "offset": _TARGET_OFFSET,
    "next_offset": {**_TARGET_OFFSET, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "currency": {**_FX_CURRENCY, "type": ["string", "null"]},
        "listing_id": _IDENTIFIER_SCHEMA,
        "in_equity": {"type": "boolean"},
        "actual_weight_micros": _OPTIONAL_TICKS_SCHEMA,
        "target": _object_schema({
            "effective_at": {"type": "integer"},
            "observed_at": {"type": "integer"},
            "weight_micros": _OPTIONAL_TICKS_SCHEMA,
        }, nullable=True),
        "drift_micros": _OPTIONAL_TICKS_SCHEMA,
    })},
})
EQUITY_TARGET_TOOL = {
    "name": EQUITY_TARGET_TOOL_NAME,
    "description": (
        "Compare known gross equity weights against allocation targets by stable listing and quote currency. "
        "Use separate effective and knowledge cutoffs. Return exact signed drift and withdrawal evidence."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": EQUITY_TARGET_INPUT,
    "outputSchema": EQUITY_TARGET_OUTPUT,
}


_ALLOCATION_QUERY_TEXT = {
    **{name: _PORTFOLIO_TEXT[name] for name in ("membership_csv", "prices_csv")},
    **_PORTFOLIO_TIMES,
}
_ALLOCATION_COUNT = {"type": "integer", "minimum": 0, "maximum": 100_000}
_ALLOCATION_WEIGHT = {"type": ["integer", "null"], "minimum": 0, "maximum": 10_000}
_ALLOCATION_MAXIMUM = "maximum_weight_basis_points"
PORTFOLIO_ALLOCATION_INPUT = _object_schema({
    **_ALLOCATION_QUERY_TEXT,
    "listing_ids": {"type": "array", "minItems": 2, "maxItems": 16, "uniqueItems": True, "items": _IDENTIFIER_SCHEMA},
    "interval_seconds": PORTFOLIO_SCENARIOS_INPUT["properties"]["interval_seconds"],
    _ALLOCATION_MAXIMUM: {"type": "integer", "minimum": 1, "maximum": 10_000},
}, optional=(_ALLOCATION_MAXIMUM,))
PORTFOLIO_ALLOCATION_OUTPUT = _object_schema({
    **_PORTFOLIO_TIMES,
    "interval_seconds": PORTFOLIO_ALLOCATION_INPUT["properties"]["interval_seconds"],
    _ALLOCATION_MAXIMUM: PORTFOLIO_ALLOCATION_INPUT["properties"][_ALLOCATION_MAXIMUM],
    "expected_returns": _ALLOCATION_COUNT,
    "common_returns": _ALLOCATION_COUNT,
    "listings": {"type": "array", "minItems": 2, "maxItems": 16, "items": _object_schema({
        "listing_id": _IDENTIFIER_SCHEMA, "known_returns": _ALLOCATION_COUNT,
        "equal_basis_points": _ALLOCATION_WEIGHT, "optimized_basis_points": _ALLOCATION_WEIGHT,
    })},
    "sample": _object_schema({
        "equal_mean": {"type": "number"}, "equal_volatility": {"type": "number", "minimum": 0},
        "optimized_mean": {"type": "number"}, "optimized_volatility": {"type": "number", "minimum": 0},
        "variance_gap": {"type": "number", "minimum": 0},
        "iterations": {"type": "integer", "minimum": 0, "maximum": 20_000},
    }, nullable=True),
}, optional=(_ALLOCATION_MAXIMUM,))
PORTFOLIO_ALLOCATION_TOOL = {
    "name": PORTFOLIO_ALLOCATION_TOOL_NAME,
    "description": (
        "Estimate long-only minimum-variance weights on a common sample of historical returns for 2 to 16 listings. "
        "Return observed coverage and exact basis-point weights, with an optional per-listing maximum."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": PORTFOLIO_ALLOCATION_INPUT,
    "outputSchema": PORTFOLIO_ALLOCATION_OUTPUT,
}

_NOTIONAL_TARGET = {"type": "integer", "minimum": 1, "maximum": _MAX_PRICE_TICKS}
_CAPTURE_SEQUENCE = {"type": "string", "pattern": "^[1-9][0-9]{0,19}$"}
_NOTIONAL_BAR_COUNT = {"type": "integer", "minimum": 0, "maximum": 100_000}
_CANONICAL_INSTRUMENT = {"type": "string", "pattern": "^[A-Z0-9._/-]{1,32}:[A-Z0-9._/-]{1,32}$"}
NOTIONAL_BARS_INPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    "trades_csv": INPUT_SCHEMA["properties"]["history_csv"],
    "target_notional_ticks": _NOTIONAL_TARGET,
    "known_at": _UTC_SCHEMA,
    "offset": INPUT_SCHEMA["properties"]["offset"],
    "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("known_at", "offset", "limit"))
NOTIONAL_BARS_OUTPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    "target_notional_ticks": _NOTIONAL_TARGET,
    "known_at": {**_UTC_SCHEMA, "type": ["string", "null"]},
    "total_bars": _NOTIONAL_BAR_COUNT,
    "offset": _NOTIONAL_BAR_COUNT,
    "next_offset": {**_NOTIONAL_BAR_COUNT, "type": ["integer", "null"]},
    "bars": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "first_observed_at": _TIME_SCHEMA, "available_at": _TIME_SCHEMA,
        "first_sequence": _CAPTURE_SEQUENCE, "last_sequence": _CAPTURE_SEQUENCE,
        "observed_trades": {**_NOTIONAL_BAR_COUNT, "minimum": 1}, "complete": {"type": "boolean"},
        "gross_notional_trillionths": {"type": "string", "pattern": "^(?:0|[1-9][0-9]{0,38})$"},
        **dict.fromkeys(("open_ticks", "high_ticks", "low_ticks", "close_ticks"), {
            "type": "integer", "minimum": -_MAX_PRICE_TICKS, "maximum": _MAX_PRICE_TICKS,
        }),
        "volume_ticks": _NOTIONAL_TARGET,
    })},
})
NOTIONAL_BARS_TOOL = {
    "name": NOTIONAL_BARS_TOOL_NAME,
    "description": (
        "Group whole recorded trades into quote-notional bars at an inclusive observation cutoff. "
        "Return one page of exact OHLCV, capture boundaries, and gross notional."
    ),
    "annotations": TOOL["annotations"],
    "inputSchema": NOTIONAL_BARS_INPUT,
    "outputSchema": NOTIONAL_BARS_OUTPUT,
}

_RISK_QUERY_TEXT = {
    **_ALLOCATION_QUERY_TEXT,
    "left_listing_id": _IDENTIFIER_SCHEMA,
    "right_listing_id": _IDENTIFIER_SCHEMA,
}
_RISK_GRID = {
    "interval_seconds": {"type": "integer", "minimum": 1, "maximum": _U32_MAX},
    "window_periods": {"type": "integer", "minimum": 2, "maximum": 100_000},
    "volatility_periods": {"type": "integer", "minimum": 1, "maximum": _U32_MAX},
}
LISTING_DOWNSIDE_RISK_INPUT = _object_schema({
    **_RISK_QUERY_TEXT,
    **_RISK_GRID,
    "offset": INPUT_SCHEMA["properties"]["offset"],
    "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("volatility_periods", "offset", "limit"))
_RISK_METRIC = {"type": ["number", "null"], "minimum": 0}
_RISK_COUNT = {"type": "integer", "minimum": 0, "maximum": 100_000}
LISTING_DOWNSIDE_RISK_OUTPUT = _object_schema({
    **_PORTFOLIO_TIMES,
    **_RISK_GRID,
    "left_listing_id": _IDENTIFIER_SCHEMA,
    "right_listing_id": _IDENTIFIER_SCHEMA,
    "total_windows": _RISK_COUNT,
    "offset": _RISK_COUNT,
    "next_offset": {**_RISK_COUNT, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "from_at": _TIME_SCHEMA, "through_at": _TIME_SCHEMA,
        **dict.fromkeys(("expected_returns", "left_returns", "right_returns", "paired_returns",
                         "left_loss_returns", "right_loss_returns"), _RISK_COUNT),
        **dict.fromkeys(("left_volatility", "right_volatility", "left_downside", "right_downside"), _RISK_METRIC),
        "correlation": {"type": ["number", "null"], "minimum": -1, "maximum": 1},
    })},
})
LISTING_DOWNSIDE_RISK_TOOL = {
    "name": LISTING_DOWNSIDE_RISK_TOOL_NAME,
    "description": "Calculate rolling listing risk and downside deviation from returns known at a selected UTC cutoff.",
    "annotations": TOOL["annotations"],
    "inputSchema": LISTING_DOWNSIDE_RISK_INPUT,
    "outputSchema": LISTING_DOWNSIDE_RISK_OUTPUT,
}

RECORDED_TRADE_PRINTS_INPUT = _object_schema({
    name: NOTIONAL_BARS_INPUT["properties"][name]
    for name in ("instrument", "trades_csv", "known_at", "offset", "limit")
}, optional=("known_at", "offset", "limit"))
RECORDED_TRADE_PRINTS_OUTPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    "known_at": {**_UTC_SCHEMA, "type": ["string", "null"]},
    "total_prints": _NOTIONAL_BAR_COUNT,
    "offset": _NOTIONAL_BAR_COUNT,
    "next_offset": {**_NOTIONAL_BAR_COUNT, "type": ["integer", "null"]},
    "prints": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "executed_at": _TIME_SCHEMA,
        "observed_at": _TIME_SCHEMA,
        "sequence": _CAPTURE_SEQUENCE,
        "price_ticks": {"type": "string", "pattern": "^-?(?:0|[1-9][0-9]{0,15})$"},
        "size_ticks": {"type": "string", "pattern": "^[1-9][0-9]{0,15}$"},
        "reported_side": {"type": "string", "enum": ["buy", "sell", "unknown"]},
    })},
})
RECORDED_TRADE_PRINTS_TOOL = {
    "name": RECORDED_TRADE_PRINTS_TOOL_NAME,
    "description": "Read one page of exact trade prints in capture order through an inclusive UTC observation cutoff.",
    "annotations": TOOL["annotations"],
    "inputSchema": RECORDED_TRADE_PRINTS_INPUT,
    "outputSchema": RECORDED_TRADE_PRINTS_OUTPUT,
}

_CANDLE_MATCH_COUNT = {"type": "integer", "minimum": 0, "maximum": _MAX_CANDLE_PATTERN_HITS}
_CANDLE_BAR_INDEX = {"type": "integer", "minimum": 0, "maximum": 99_999}
_CANDLE_SELECTION = {"type": "string", "enum": list(_CANDLE_CONTEXT)}
_CANDLE_PARAMETERS = {
    "selection": _CANDLE_SELECTION, "known_at": _UTC_SCHEMA,
    "interval_seconds": {"type": "integer", "minimum": 1, "maximum": _U32_MAX},
}
CANDLE_PATTERN_INPUT = _object_schema({
    "calendar_csv": {"type": "string", "minLength": 1, "maxLength": _MAX_SESSION_CALENDAR_BYTES},
    "history_csv": _MONTHLY_INPUT["history_csv"], **_CANDLE_PARAMETERS,
    "offset": _CANDLE_MATCH_COUNT, "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("offset", "limit"))
CANDLE_PATTERN_OUTPUT = _object_schema({
    **_CANDLE_PARAMETERS, "total_hits": _CANDLE_MATCH_COUNT, "offset": _CANDLE_MATCH_COUNT,
    "next_offset": {**_CANDLE_MATCH_COUNT, "type": ["integer", "null"]},
    "hits": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "kind": {"type": "string", "enum": [kind for group in _CANDLE_CONTEXT.values() for kind in group]},
        "bar_index": _CANDLE_BAR_INDEX, "context_start_index": _CANDLE_BAR_INDEX,
        **dict.fromkeys(("opened_at", "context_start_at", "observed_at"), _TIME_SCHEMA),
    })},
})
CANDLE_PATTERN_TOOL = {
    "name": CANDLE_PATTERN_TOOL_NAME,
    "description": "Scan completed candlesticks through a UTC cutoff and return exact source context indexes and observed closes.",
    "annotations": TOOL["annotations"],
    "inputSchema": CANDLE_PATTERN_INPUT,
    "outputSchema": CANDLE_PATTERN_OUTPUT,
}

_RETURN_WIDTH = {"type": "integer", "minimum": 1, "maximum": 10_000}
_RETURN_BIN_COUNT = {"type": "integer", "minimum": 0, "maximum": 99_999}
RETURN_DISTRIBUTION_INPUT = _object_schema({
    "history_csv": _MONTHLY_INPUT["history_csv"], "known_through": _UTC_SCHEMA,
    "width_basis_points": _RETURN_WIDTH, "offset": _NOTIONAL_BAR_COUNT,
    "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("offset", "limit"))
RETURN_DISTRIBUTION_OUTPUT = _object_schema({
    "known_through": _UTC_SCHEMA, "width_basis_points": _RETURN_WIDTH,
    **dict.fromkeys(("pairs", "unavailable", "unchanged", "total_bins"), _RETURN_BIN_COUNT),
    "offset": _NOTIONAL_BAR_COUNT,
    "next_offset": {**_RETURN_BIN_COUNT, "type": ["integer", "null"]},
    "bins": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "lower": _TICKS_SCHEMA, "upper": _TICKS_SCHEMA,
        "count": {**_RETURN_BIN_COUNT, "minimum": 1},
        "first_at": _TIME_SCHEMA, "last_at": _TIME_SCHEMA,
    })},
})
RETURN_DISTRIBUTION_TOOL = {
    "name": RETURN_DISTRIBUTION_TOOL_NAME,
    "description": "Page exact signed close-return bins through an inclusive UTC cutoff, with full coverage counts on every page.",
    "annotations": TOOL["annotations"],
    "inputSchema": RETURN_DISTRIBUTION_INPUT,
    "outputSchema": RETURN_DISTRIBUTION_OUTPUT,
}

_TRADE_WINDOW = dict.fromkeys(("from_at", "through_at", "known_at"), _UTC_SCHEMA)
_PROFILE_SETTINGS = {
    "bracket_seconds": {"type": "integer", "minimum": 1, "maximum": _U32_MAX},
    "price_width_ticks": {"type": "integer", "minimum": 1, "maximum": _MAX_PRICE_TICKS},
    "value_area_basis_points": {"type": "integer", "minimum": 1, "maximum": 10_000},
}
_PROFILE_INPUT_TEXT = ("instrument", "trades_csv", *_TRADE_WINDOW)
_PROFILE_PRICE_FIELDS = ("price_from", "price_to")
_PROFILE_AREA_FIELDS = ("point_of_control_from", "point_of_control_to", "value_from", "value_to", "covered", "total")
_PROFILE_VOLUME_FIELDS = ("buy", "sell", "unknown")
_PROFILE_AREA = _object_schema(dict.fromkeys(_PROFILE_AREA_FIELDS, _TICKS_SCHEMA), nullable=True)
RECORDED_PRICE_PROFILE_INPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    "trades_csv": NOTIONAL_BARS_INPUT["properties"]["trades_csv"],
    **_TRADE_WINDOW, **_PROFILE_SETTINGS,
    "offset": _NOTIONAL_BAR_COUNT, "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("offset", "limit"))
RECORDED_PRICE_PROFILE_OUTPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT, **_TRADE_WINDOW, **_PROFILE_SETTINGS,
    "observed_brackets": _NOTIONAL_BAR_COUNT, "total_levels": _NOTIONAL_BAR_COUNT,
    "offset": _NOTIONAL_BAR_COUNT, "next_offset": {**_NOTIONAL_BAR_COUNT, "type": ["integer", "null"]},
    "volume": _PROFILE_AREA, "time_opportunities": _PROFILE_AREA,
    "levels": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        **dict.fromkeys((*_PROFILE_PRICE_FIELDS, *_PROFILE_VOLUME_FIELDS), _TICKS_SCHEMA),
        "trades": _NOTIONAL_BAR_COUNT, "opportunities": _NOTIONAL_BAR_COUNT,
    })},
})
RECORDED_PRICE_PROFILE_TOOL = {
    "name": RECORDED_PRICE_PROFILE_TOOL_NAME,
    "description": "Read exact recorded volume and time-price opportunity bins at an inclusive observation cutoff. Both areas cover the entire snapshot on every page.",
    "annotations": TOOL["annotations"],
    "inputSchema": RECORDED_PRICE_PROFILE_INPUT,
    "outputSchema": RECORDED_PRICE_PROFILE_OUTPUT,
}

_MARKOUT_PARAMETERS = {
    "horizon_seconds": {"type": "integer", "minimum": 1, "maximum": 86_400},
    "max_quote_age_seconds": {"type": "integer", "minimum": 1, "maximum": _U32_MAX},
}
_MARKOUT_QUOTE_UNAVAILABLE = ("no-depth", "unsynchronized-depth", "incomplete-quote", "stale-quote", "locked-quote")
_MARKOUT_LEVEL = {**_object_schema({
    "sequence": _CAPTURE_SEQUENCE, "event_at": _TIME_SCHEMA, "observed_at": _TIME_SCHEMA,
    "price_ticks": _TICKS_SCHEMA,
}), "type": ["object", "null"]}
_MARKOUT_QUOTE = {**_object_schema({
    "sequence": _CAPTURE_SEQUENCE, "event_at": _TIME_SCHEMA, "observed_at": _TIME_SCHEMA,
    "status": {"type": "string", "enum": ["no-observation", "awaiting-snapshot", "synchronized", "sequence-gap", "crossed"]},
    "expected_sequence": {**_CAPTURE_SEQUENCE, "type": ["string", "null"]},
    "failed_sequence": {**_CAPTURE_SEQUENCE, "type": ["string", "null"]},
    "bid": _MARKOUT_LEVEL, "ask": _MARKOUT_LEVEL,
}), "type": ["object", "null"]}
_MARKOUT_INPUT_TEXT = ("instrument", "trades_csv", "depth_csv", "from_at", "through_at", "known_at")
RECORDED_TRADE_MARKOUTS_INPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    **dict.fromkeys(("trades_csv", "depth_csv"), NOTIONAL_BARS_INPUT["properties"]["trades_csv"]),
    **_TRADE_WINDOW, **_MARKOUT_PARAMETERS,
    "offset": _NOTIONAL_BAR_COUNT, "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("offset", "limit"))
RECORDED_TRADE_MARKOUTS_OUTPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT, **_TRADE_WINDOW, **_MARKOUT_PARAMETERS,
    "total_rows": _NOTIONAL_BAR_COUNT, "offset": _NOTIONAL_BAR_COUNT,
    "next_offset": {**_NOTIONAL_BAR_COUNT, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "executed_at": _TIME_SCHEMA, "observed_at": _TIME_SCHEMA, "sequence": _CAPTURE_SEQUENCE,
        "price_ticks": _TICKS_SCHEMA, "size_ticks": _TICKS_SCHEMA,
        "side": {"type": "string", "enum": ["buy", "sell", "unknown"]},
        "side_basis": {"type": "string", "enum": ["reported", "quote-midpoint", "at-midpoint", *_MARKOUT_QUOTE_UNAVAILABLE]},
        "classification_quote": _MARKOUT_QUOTE,
        "horizon_at": _TIME_SCHEMA,
        "status": {"type": "string", "enum": ["pending", "available", "unknown-side", *_MARKOUT_QUOTE_UNAVAILABLE]},
        "markout_half_ticks": _OPTIONAL_TICKS_SCHEMA,
        "horizon_quote": _MARKOUT_QUOTE,
    })},
})
RECORDED_TRADE_MARKOUTS_TOOL = {
    "name": RECORDED_TRADE_MARKOUTS_TOOL_NAME,
    "description": "Replay one page of signed trade markouts using the original quotes known at each horizon.",
    "annotations": TOOL["annotations"],
    "inputSchema": RECORDED_TRADE_MARKOUTS_INPUT,
    "outputSchema": RECORDED_TRADE_MARKOUTS_OUTPUT,
}

_DIVIDEND_CSV = {"type": "string", "minLength": 1, "maxLength": 1024 * 1024}
_DIVIDEND_SHARES = {"type": "integer", "minimum": 0, "maximum": 1_000_000}
_DIVIDEND_EVENT_COUNT = {"type": "integer", "minimum": 0, "maximum": 50_000}
_DIVIDEND_NULLABLE_SHARES = {**_DIVIDEND_SHARES, "type": ["integer", "null"]}
DIVIDEND_LEDGER_INPUT = {
    **_object_schema({
        "instrument": _CANONICAL_INSTRUMENT,
        "dividends_csv": _DIVIDEND_CSV,
        "positions_csv": _DIVIDEND_CSV,
        "shares": _DIVIDEND_SHARES,
        "known_at": _UTC_SCHEMA,
        "offset": _DIVIDEND_EVENT_COUNT,
        "limit": INPUT_SCHEMA["properties"]["limit"],
    }, optional=("positions_csv", "shares", "known_at", "offset", "limit")),
    "oneOf": [{"required": ["shares"]}, {"required": ["positions_csv"]}],
}
DIVIDEND_LEDGER_OUTPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    "known_at": {**_UTC_SCHEMA, "type": ["string", "null"]},
    "fixed_shares": _DIVIDEND_NULLABLE_SHARES,
    "total_events": _DIVIDEND_EVENT_COUNT,
    "offset": _DIVIDEND_EVENT_COUNT,
    "next_offset": {**_DIVIDEND_EVENT_COUNT, "type": ["integer", "null"]},
    "events": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        **dict.fromkeys(("at", "announced_at", "ex_at", "pay_at", "observed_at"), _TIME_SCHEMA),
        "kind": {"type": "string", "enum": ["report", "ex", "pay", "entitlement"]},
        "dividend_id": _IDENTIFIER_SCHEMA,
        "currency": _CURRENCY_SCHEMA,
        "amount_per_share": _TICKS_SCHEMA,
        "entitled_shares": _DIVIDEND_NULLABLE_SHARES,
        "withholding_per_share": _OPTIONAL_TICKS_SCHEMA,
        "movements": {"type": "array", "maxItems": 2, "items": _object_schema({
            "currency": _CURRENCY_SCHEMA,
            **dict.fromkeys(("receivable_delta", "cash_delta", "receivable", "cash"), _TICKS_SCHEMA),
            "withholding_delta": _OPTIONAL_TICKS_SCHEMA,
            "withholding": _OPTIONAL_TICKS_SCHEMA,
        })},
    })},
})
DIVIDEND_LEDGER_TOOL = {
    "name": DIVIDEND_LEDGER_TOOL_NAME,
    "description": "Replay one page of cash dividend events with fixed or dated holdings and reported withholding.",
    "annotations": TOOL["annotations"],
    "inputSchema": DIVIDEND_LEDGER_INPUT,
    "outputSchema": DIVIDEND_LEDGER_OUTPUT,
}

_SESSION_VOLUME_INTERVAL = {"type": "integer", "minimum": 1, "maximum": 86_400}
_SESSION_VOLUME_LOOKBACK = {"type": "integer", "minimum": 1, "maximum": 10_000}
_SESSION_CALENDAR_FIELDS = ("calendar_csv", "bars_csv", "known_at")
SESSION_RELATIVE_VOLUME_INPUT = _object_schema({
    "calendar_csv": {"type": "string", "minLength": 1, "maxLength": 1024 * 1024},
    "bars_csv": {"type": "string", "minLength": 1, "maxLength": 8 * 1024 * 1024},
    "known_at": _UTC_SCHEMA,
    "interval_seconds": _SESSION_VOLUME_INTERVAL,
    "lookback_sessions": _SESSION_VOLUME_LOOKBACK,
    "offset": _NOTIONAL_BAR_COUNT,
    "limit": INPUT_SCHEMA["properties"]["limit"],
}, optional=("offset", "limit"))
SESSION_RELATIVE_VOLUME_OUTPUT = _object_schema({
    "known_at": _UTC_SCHEMA,
    "interval_seconds": _SESSION_VOLUME_INTERVAL,
    "lookback_sessions": _SESSION_VOLUME_LOOKBACK,
    "total_rows": _NOTIONAL_BAR_COUNT,
    "offset": _NOTIONAL_BAR_COUNT,
    "next_offset": {**_NOTIONAL_BAR_COUNT, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "bar_index": _NOTIONAL_BAR_COUNT,
        "observed_at": _TIME_SCHEMA,
        "offset_seconds": {"type": "integer", "minimum": 0, "maximum": 86_399},
        "duration_seconds": _SESSION_VOLUME_INTERVAL,
        **dict.fromkeys(("previous_sessions", "contributing_sessions"),
                         {"type": "integer", "minimum": 0, "maximum": 10_000}),
        "volume_ticks": _TICKS_SCHEMA,
        "baseline_sum_ticks": _TICKS_SCHEMA,
        "average_ticks": _OPTIONAL_TICKS_SCHEMA,
        "relative_ticks": _OPTIONAL_TICKS_SCHEMA,
    })},
})
SESSION_RELATIVE_VOLUME_TOOL = {
    "name": SESSION_RELATIVE_VOLUME_TOOL_NAME,
    "description": "Compare one page of known bar volumes with like-duration intervals in prior sessions.",
    "annotations": TOOL["annotations"],
    "inputSchema": SESSION_RELATIVE_VOLUME_INPUT,
    "outputSchema": SESSION_RELATIVE_VOLUME_OUTPUT,
}


_SESSION_COUNT = {"type": "integer", "minimum": 0, "maximum": 10_000}
_ISO_WEEKDAY = {"type": "integer", "minimum": 1, "maximum": 7}
_WEEKDAY_DISTRIBUTION_FIELDS = ("minimum", "lower_quartile", "median", "upper_quartile", "maximum")
_SESSION_CLOSE = _object_schema({"observed_at": _TIME_SCHEMA, "ticks": _TICKS_SCHEMA}, nullable=True)
SESSION_WEEKDAY_RETURNS_INPUT = _object_schema({
    **{key: SESSION_RELATIVE_VOLUME_INPUT["properties"][key]
       for key in (*_SESSION_CALENDAR_FIELDS, "interval_seconds", "limit")},
    "offset": _SESSION_COUNT,
}, optional=("offset", "limit"))
SESSION_WEEKDAY_RETURNS_OUTPUT = _object_schema({
    "known_at": _UTC_SCHEMA,
    "interval_seconds": _SESSION_VOLUME_INTERVAL,
    "total_rows": _SESSION_COUNT,
    "offset": _SESSION_COUNT,
    "next_offset": {**_SESSION_COUNT, "type": ["integer", "null"]},
    "weekdays": {"type": "array", "minItems": 7, "maxItems": 7, "items": _object_schema({
        "weekday": _ISO_WEEKDAY,
        **dict.fromkeys(("observed", "unavailable", "pending", "positive", "negative", "unchanged"), _SESSION_COUNT),
        "distribution": _object_schema(dict.fromkeys(_WEEKDAY_DISTRIBUTION_FIELDS, _TICKS_SCHEMA), nullable=True),
    })},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "trading_date": {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"},
        "closed_at": _TIME_SCHEMA,
        "weekday": _ISO_WEEKDAY,
        "early_close": {"type": "boolean"},
        "prior": _SESSION_CLOSE,
        "current": _SESSION_CLOSE,
        "percent": _OPTIONAL_TICKS_SCHEMA,
    })},
})
SESSION_WEEKDAY_RETURNS_TOOL = {
    "name": SESSION_WEEKDAY_RETURNS_TOOL_NAME,
    "description": "Summarize completed raw session returns by local trading weekday at a UTC cutoff.",
    "annotations": TOOL["annotations"],
    "inputSchema": SESSION_WEEKDAY_RETURNS_INPUT,
    "outputSchema": SESSION_WEEKDAY_RETURNS_OUTPUT,
}


_TOTAL_RETURN_TEXT = (*_SESSION_CALENDAR_FIELDS, "instrument", "currency")
_TOTAL_RETURN_REPORTS = ("splits_csv", "dividends_csv")
_TOTAL_RETURN_EXACT = ("split_numerator", "split_denominator", "cash_ticks", "percent", "index_ticks")
SESSION_TOTAL_RETURN_INPUT = _object_schema({
    **SESSION_WEEKDAY_RETURNS_INPUT["properties"],
    "instrument": _CANONICAL_INSTRUMENT,
    "currency": _CURRENCY_SCHEMA,
    **dict.fromkeys(_TOTAL_RETURN_REPORTS, {"type": "string", "maxLength": _MAX_SESSION_CALENDAR_BYTES}),
}, optional=("offset", "limit", *_TOTAL_RETURN_REPORTS))
SESSION_TOTAL_RETURN_OUTPUT = _object_schema({
    "instrument": _CANONICAL_INSTRUMENT,
    "currency": _CURRENCY_SCHEMA,
    "known_at": _UTC_SCHEMA,
    "interval_seconds": _SESSION_VOLUME_INTERVAL,
    "total_rows": _SESSION_COUNT,
    "offset": _SESSION_COUNT,
    "next_offset": {**_SESSION_COUNT, "type": ["integer", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "trading_date": {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"},
        "closed_at": _TIME_SCHEMA,
        "prior": _SESSION_CLOSE,
        "current": _SESSION_CLOSE,
        **dict.fromkeys(("split_numerator", "split_denominator"), {"type": "string", "pattern": "^[1-9][0-9]{0,38}$"}),
        **dict.fromkeys(("split_count", "dividend_count"), {"type": "integer", "minimum": 0, "maximum": 1000}),
        **dict.fromkeys(("split_report_at", "dividend_report_at"), {"type": ["integer", "null"]}),
        **dict.fromkeys(("cash_ticks", "percent", "index_ticks"), _OPTIONAL_TICKS_SCHEMA),
        "status": {"type": "string", "enum": _TOTAL_RETURN_STATUSES},
    })},
})
SESSION_TOTAL_RETURN_TOOL = {
    "name": SESSION_TOTAL_RETURN_TOOL_NAME,
    "description": "Read a page of gross session total returns from an observation cutoff and authorized source CSVs.",
    "annotations": TOOL["annotations"],
    "inputSchema": SESSION_TOTAL_RETURN_INPUT,
    "outputSchema": SESSION_TOTAL_RETURN_OUTPUT,
}

_TOTAL_RETURN_LEG_INPUT = _object_schema({
    key: SESSION_TOTAL_RETURN_INPUT["properties"][key]
    for key in ("instrument", "bars_csv", *_TOTAL_RETURN_REPORTS)
}, optional=_TOTAL_RETURN_REPORTS)
TOTAL_RETURN_COMPARISON_INPUT = _object_schema({
    **{key: SESSION_TOTAL_RETURN_INPUT["properties"][key]
       for key in ("calendar_csv", "currency", "known_at", "interval_seconds", "offset", "limit")},
    "series": _TOTAL_RETURN_LEG_INPUT,
    "benchmark": _TOTAL_RETURN_LEG_INPUT,
}, optional=("offset", "limit"))
_TOTAL_RETURN_ROWS = SESSION_TOTAL_RETURN_OUTPUT["properties"]["rows"]
_TOTAL_RETURN_ROW_OUTPUT = _TOTAL_RETURN_ROWS["items"]
_NET_TOTAL_RETURN_ROW_OUTPUT = _object_schema({
    **_TOTAL_RETURN_ROW_OUTPUT["properties"],
    "status": {"type": "string", "enum": [*_TOTAL_RETURN_STATUSES, "missing-withholding"]},
})
SESSION_NET_TOTAL_RETURN_TOOL = {
    **SESSION_TOTAL_RETURN_TOOL,
    "name": SESSION_NET_TOTAL_RETURN_TOOL_NAME,
    "description": "Read net session total returns at an observation cutoff using reported dividend withholding. Cases with missing withholding keep their close evidence.",
    "outputSchema": _object_schema({
        **SESSION_TOTAL_RETURN_OUTPUT["properties"],
        "rows": {**_TOTAL_RETURN_ROWS, "items": _NET_TOTAL_RETURN_ROW_OUTPUT},
    }),
}
TOTAL_RETURN_COMPARISON_OUTPUT = _object_schema({
    **SESSION_TOTAL_RETURN_OUTPUT["properties"],
    "benchmark": _CANONICAL_INSTRUMENT,
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "series": _TOTAL_RETURN_ROW_OUTPUT,
        "benchmark": _TOTAL_RETURN_ROW_OUTPUT,
        "active_percent": _OPTIONAL_TICKS_SCHEMA,
    })},
})
TOTAL_RETURN_COMPARISON_TOOL = {
    "name": TOTAL_RETURN_COMPARISON_TOOL_NAME,
    "description": "Compare gross session total returns of two authorized raw histories on one calendar and cutoff.",
    "annotations": TOOL["annotations"],
    "inputSchema": TOTAL_RETURN_COMPARISON_INPUT,
    "outputSchema": TOTAL_RETURN_COMPARISON_OUTPUT,
}
NET_TOTAL_RETURN_COMPARISON_TOOL = {
    **TOTAL_RETURN_COMPARISON_TOOL,
    "name": NET_TOTAL_RETURN_COMPARISON_TOOL_NAME,
    "description": "Compare net session returns using the reported withholding for each authorized raw history.",
    "outputSchema": _object_schema({
        **TOTAL_RETURN_COMPARISON_OUTPUT["properties"],
        "rows": {**_TOTAL_RETURN_ROWS, "items": _object_schema({
            "series": _NET_TOTAL_RETURN_ROW_OUTPUT,
            "benchmark": _NET_TOTAL_RETURN_ROW_OUTPUT,
            "active_percent": _OPTIONAL_TICKS_SCHEMA,
        })},
    }),
}

_OBSERVED_TOTAL_RETURN_LEG = _object_schema({
    **{key: _TOTAL_RETURN_LEG_INPUT["properties"][key] for key in ("instrument", *_TOTAL_RETURN_REPORTS)},
    "price_kind": {"type": "string", "enum": ["raw", "provider"]},
    "prices_csv": _TOTAL_RETURN_LEG_INPUT["properties"]["bars_csv"],
}, optional=_TOTAL_RETURN_REPORTS)
OBSERVED_TOTAL_RETURN_INPUT = _object_schema({
    **{key: TOTAL_RETURN_COMPARISON_INPUT["properties"][key]
       for key in ("calendar_csv", "currency", "known_at", "interval_seconds", "offset", "limit")},
    "series": _OBSERVED_TOTAL_RETURN_LEG,
    "benchmark": _OBSERVED_TOTAL_RETURN_LEG,
}, optional=("benchmark", "offset", "limit"))
_CLOSE_PRICE_OBSERVATION = _object_schema({
    "bar_at": _TIME_SCHEMA,
    "observed_at": _TIME_SCHEMA,
    "action": {"type": "string", "enum": ["upsert", "withdraw"]},
}, nullable=True)
_OBSERVED_TOTAL_RETURN_ROW = {
    **_TOTAL_RETURN_ROW_OUTPUT["properties"],
    "prior_price_observation": _CLOSE_PRICE_OBSERVATION,
    "current_price_observation": _CLOSE_PRICE_OBSERVATION,
}
OBSERVED_TOTAL_RETURN_OUTPUT = _object_schema({
    **SESSION_TOTAL_RETURN_OUTPUT["properties"],
    "benchmark": {**_CANONICAL_INSTRUMENT, "type": ["string", "null"]},
    "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
        "series": _object_schema(_OBSERVED_TOTAL_RETURN_ROW),
        "benchmark": _object_schema(_OBSERVED_TOTAL_RETURN_ROW, nullable=True),
        "active_percent": _OPTIONAL_TICKS_SCHEMA,
    })},
})
OBSERVED_TOTAL_RETURN_TOOL = {
    "name": OBSERVED_TOTAL_RETURN_TOOL_NAME,
    "description": "Replay one or two authorized price histories, including late, corrected and withdrawn provider closes.",
    "annotations": TOOL["annotations"],
    "inputSchema": OBSERVED_TOTAL_RETURN_INPUT,
    "outputSchema": OBSERVED_TOTAL_RETURN_OUTPUT,
}

_OBSERVED_NET_TOTAL_RETURN_ROW = {
    **_OBSERVED_TOTAL_RETURN_ROW,
    "status": _NET_TOTAL_RETURN_ROW_OUTPUT["properties"]["status"],
}
OBSERVED_NET_TOTAL_RETURN_TOOL = {
    **OBSERVED_TOTAL_RETURN_TOOL,
    "name": OBSERVED_NET_TOTAL_RETURN_TOOL_NAME,
    "description": "Replay net returns from authorized price and withholding reports, preserving corrections and withdrawals.",
    "outputSchema": _object_schema({
        **OBSERVED_TOTAL_RETURN_OUTPUT["properties"],
        "rows": {"type": "array", "maxItems": MAX_ROWS, "items": _object_schema({
            "series": _object_schema(_OBSERVED_NET_TOTAL_RETURN_ROW),
            "benchmark": _object_schema(_OBSERVED_NET_TOTAL_RETURN_ROW, nullable=True),
            "active_percent": _OPTIONAL_TICKS_SCHEMA,
        })},
    }),
}


class RequestError(Exception):
    def __init__(self, code: int, message: str):
        super().__init__(message)
        self.code = code


def _error(request_id, code: int, message: str) -> dict:
    return {"jsonrpc": "2.0", "id": request_id, "error": {"code": code, "message": message}}


def _text(value: str) -> list[dict]:
    return [{"type": "text", "text": value}]


def _structured(data: dict) -> dict:
    return {"content": _text(json.dumps(data, separators=(",", ":"))), "structuredContent": data}


def _universe_return_inputs(arguments, properties: dict, required: list[str]) -> dict:
    if not isinstance(arguments, dict) or set(arguments) - properties.keys():
        raise RequestError(-32602, "Supply only the documented total-return arguments.")
    inputs = {key: arguments.get(key) for key in required}
    if not all(isinstance(value, str) and value for value in inputs.values()):
        raise RequestError(-32602, "Supply the required CSVs, quote currency and UTC cutoffs.")
    for key in _UNIVERSE_TOTAL_RETURN_ACTIONS:
        if key in arguments:
            if not isinstance(arguments[key], str):
                raise RequestError(-32602, "Provide optional corporate reports as CSV text.")
            inputs[key] = arguments[key]
    return inputs


def _total_return_rank_payload(item: UniverseTotalReturnRow) -> dict:
    row = asdict(item)
    if row[_TOTAL_RETURN_WITHDRAWAL] is None:
        row.pop(_TOTAL_RETURN_WITHDRAWAL)
    if row.get("missing_withholding_at") is None:
        row.pop("missing_withholding_at", None)
    row.update(baseline=_price(item.baseline), current=_price(item.current))
    if item.window is not None:
        row["window"].update(index_ticks=str(item.window.index_ticks), percent_ticks=str(item.window.percent_ticks))
    return row


def _sector_return_listing_payload(listing: GrossHeatmapListing) -> dict:
    return {
        "weight": listing.weight,
        "classification_effective_at": listing.classification_effective_at,
        "classification_observed_at": listing.classification_observed_at,
        "contribution": None if listing.contribution is None else str(listing.contribution),
        "ranking": _total_return_rank_payload(listing.ranking),
    }


def _sector_totals(snapshot) -> dict:
    return {
        "breadth": asdict(snapshot.breadth),
        "known_weight": snapshot.known_weight,
        "covered_weight": snapshot.covered_weight,
        "contribution": None if snapshot.contribution is None else str(snapshot.contribution),
    }


def _sector_page(report, offset: int, limit: int, encode) -> dict:
    total = 0
    groups = []
    for group in report.groups:
        start = max(0, offset - total)
        end = offset + limit - total
        total += len(group.listings)
        if end <= 0 or start >= len(group.listings):
            continue
        groups.append({
            "sector": group.sector,
            **_sector_totals(group),
            "weighted_return": None if group.weighted_return is None else str(group.weighted_return),
            "listings": [encode(row) for row in group.listings[start:end]],
        })
    return {
        "universe": report.universe, "total_listings": total, "total_groups": len(report.groups),
        "offset": offset, "next_offset": offset + limit if offset + limit < total else None,
        **_sector_totals(report), "groups": groups,
    }


def _sector_return_page(report, times: dict, offset: int, limit: int) -> dict:
    return {
        **{key: times[key] for key in (*_SECTOR_TIMES, "currency")},
        **_sector_page(report, offset, limit, _sector_return_listing_payload),
    }


def _price(price: ScreenPrice | None) -> dict | None:
    return None if price is None else {"ticks": str(price.ticks), "observed_at": price.observed_at}


def _fixed_fields(record, *amounts) -> dict | None:
    if record is None:
        return None
    payload = asdict(record)
    for field in amounts:
        value = payload[field]
        payload[field] = None if value is None else str(value)
    return payload


def _total_return_payload(row: SessionTotalReturnPoint) -> dict:
    payload = _fixed_fields(row, *_TOTAL_RETURN_EXACT)
    payload["trading_date"] = row.trading_date.isoformat()
    for name, close in (("prior", row.prior), ("current", row.current)):
        payload[name] = None if close is None else {"observed_at": close.at, "ticks": str(close.ticks)}
    return payload


def _markout_quote_payload(quote: RecordedMarkoutQuote | None) -> dict | None:
    if quote is None:
        return None
    evidence = _fixed_fields(quote, "sequence", "expected_sequence", "failed_sequence")
    evidence["bid"] = _fixed_fields(quote.bid, "sequence", "price_ticks")
    evidence["ask"] = _fixed_fields(quote.ask, "sequence", "price_ticks")
    return evidence


def _valuation_rank_payload(row) -> dict:
    result = _fixed_fields(row, "multiple_ticks", "denominator_ticks")
    result["market_cap"] = _fixed_fields(row.market_cap, "ticks")
    result["filings"] = [_fixed_fields(filing, *_FILING_FIELDS) for filing in row.filings]
    return result


def _financial_multiples(value: FinancialMultiples) -> dict:
    return {
        "price_earnings": _fixed_fields(value.price_earnings, "units"),
        "price_sales": _fixed_fields(value.price_sales, "units"),
        "price_book": _fixed_fields(value.price_book, "units"),
    }


def _financial_content(report: FinancialSnapshot, valuation_at: str, known_at: str) -> dict:
    return {
        "issuer": report.issuer,
        "valuation_at": valuation_at,
        "known_at": known_at,
        "filing": _fixed_fields(report.filing, *_FILING_FIELDS),
        "market_cap": _fixed_fields(report.market_cap, "ticks"),
        "annual_valuation": _financial_multiples(report.annual_valuation),
        "quarters": [_fixed_fields(quarter, *_FILING_FIELDS) for quarter in report.quarters],
        "trailing": _fixed_fields(report.trailing, *_FLOW_FIELDS),
        "quarterly_valuation": _financial_multiples(report.quarterly_valuation),
    }


def _invalid_number(value: str):
    raise ValueError(f"Invalid JSON number {value}.")


def _integer(arguments: dict, field: str, default: int, minimum: int, maximum: int) -> int:
    value = arguments.get(field, default)
    if type(value) is not int or not minimum <= value <= maximum:
        raise RequestError(-32602, f"Supply {field} as an integer in the supported range.")
    return value


def _functions(definitions) -> tuple[FormulaFunction, ...]:
    if not isinstance(definitions, list) or len(definitions) > 16:
        raise RequestError(-32602, "Supply an array of up to 16 function definitions.")
    functions = []
    for definition in definitions:
        if not isinstance(definition, dict) or set(definition) != {"name", "parameters", "body"}:
            raise RequestError(-32602, "Each function needs a name, parameters and a body.")
        name, parameters, body = (definition[field] for field in ("name", "parameters", "body"))
        if (not isinstance(name, str) or not isinstance(body, str) or not body or
                not isinstance(parameters, list) or not all(isinstance(value, str) for value in parameters)):
            raise RequestError(-32602, "Invalid formula function definition.")
        functions.append(FormulaFunction(name, tuple(parameters), body))
    return tuple(functions)


class ResearchServer:
    def __init__(self, engine: ResearchEngine):
        self._engine = engine
        self._state = "new"

    def handle(self, message) -> dict | None:
        if not isinstance(message, dict) or message.get("jsonrpc") != "2.0" or not isinstance(message.get("method"), str):
            return _error(None, -32600, "Invalid JSON-RPC request.")
        method = message["method"]
        if "id" not in message:
            if method == "notifications/initialized" and self._state == "initializing":
                self._state = "ready"
            return None
        request_id = message["id"]
        if type(request_id) not in (int, str):
            return _error(None, -32600, "Use a string or integer request ID.")
        try:
            params = message.get("params", {})
            if not isinstance(params, dict):
                raise RequestError(-32602, "Supply a JSON object for params.")
            result = self._request(method, params)
        except RequestError as error:
            return _error(request_id, error.code, str(error))
        return {"jsonrpc": "2.0", "id": request_id, "result": result}

    def _request(self, method: str, params: dict) -> dict:
        if method == "ping":
            return {}
        if method == "initialize":
            if self._state != "new":
                raise RequestError(-32600, "This research session has already initialized.")
            if not isinstance(params.get("protocolVersion"), str):
                raise RequestError(-32602, "Supply the requested MCP protocol version.")
            self._state = "initializing"
            return {
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {"listChanged": False}},
                "serverInfo": {"name": "marketweft-research", "version": SERVER_VERSION},
            }
        if self._state != "ready":
            raise RequestError(-32002, "Initialize the research session before calling tools.")
        if method == "tools/list":
            if params.get("cursor") is not None:
                raise RequestError(-32602, "The tool list fits on a single page.")
            return {"tools": [TOOL, SCREEN_TOOL, UNIVERSE_TOTAL_RETURN_TOOL, UNIVERSE_NET_TOTAL_RETURN_TOOL,
                              GROSS_SECTOR_HEATMAP_TOOL, NET_SECTOR_HEATMAP_TOOL, GROSS_SECTOR_COMPARISON_TOOL, NET_SECTOR_COMPARISON_TOOL,
                              RANK_COMPARISON_TOOL, LINKED_RANK_COMPARISON_TOOL, NET_LINKED_RANK_COMPARISON_TOOL,
                              FINANCIAL_TOOL, UNIVERSE_VALUATION_TOOL, SECTOR_VALUATION_TOOL, OPTION_SNAPSHOT_TOOL,
                              AMERICAN_OPTION_TOOL, MONTHLY_RETURNS_TOOL, MACRO_CALENDAR_TOOL, PORTFOLIO_SCENARIOS_TOOL,
                              PORTFOLIO_FX_TOOL, EQUITY_CONCENTRATION_TOOL, EQUITY_TARGET_TOOL, PORTFOLIO_ALLOCATION_TOOL,
                              NOTIONAL_BARS_TOOL, LISTING_DOWNSIDE_RISK_TOOL, RECORDED_TRADE_PRINTS_TOOL,
                              DIVIDEND_LEDGER_TOOL, SESSION_RELATIVE_VOLUME_TOOL, RECORDED_TRADE_MARKOUTS_TOOL,
                              SESSION_WEEKDAY_RETURNS_TOOL, SESSION_TOTAL_RETURN_TOOL, SESSION_NET_TOTAL_RETURN_TOOL,
                              TOTAL_RETURN_COMPARISON_TOOL, NET_TOTAL_RETURN_COMPARISON_TOOL,
                              OBSERVED_TOTAL_RETURN_TOOL, OBSERVED_NET_TOTAL_RETURN_TOOL,
                              BREADTH_SERIES_TOOL, RECORDED_PRICE_PROFILE_TOOL, RETURN_DISTRIBUTION_TOOL,
                              CANDLE_PATTERN_TOOL, SECTOR_HEATMAP_TOOL]}
        if method == "tools/call":
            name = params.get("name")
            arguments = params.get("arguments")
            if name == TOOL_NAME:
                return self._evaluate(arguments)
            if name == SCREEN_TOOL_NAME:
                return self._screen(arguments)
            if name in (UNIVERSE_TOTAL_RETURN_TOOL_NAME, UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME):
                return self._universe_total_return(arguments, reported_net=name == UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME)
            if name in (GROSS_SECTOR_HEATMAP_TOOL_NAME, NET_SECTOR_HEATMAP_TOOL_NAME):
                return self._sector_return_heatmap(arguments, reported_net=name == NET_SECTOR_HEATMAP_TOOL_NAME)
            if name in (GROSS_SECTOR_COMPARISON_TOOL_NAME, NET_SECTOR_COMPARISON_TOOL_NAME):
                return self._sector_comparison(arguments, reported_net=name == NET_SECTOR_COMPARISON_TOOL_NAME)
            if name == SECTOR_HEATMAP_TOOL_NAME:
                return self._sector_heatmap(arguments)
            if name == BREADTH_SERIES_TOOL_NAME:
                return self._breadth_series(arguments)
            if name in (LINKED_RANK_COMPARISON_TOOL_NAME, NET_LINKED_RANK_COMPARISON_TOOL_NAME):
                return self._linked_rank_comparison(arguments, net=name == NET_LINKED_RANK_COMPARISON_TOOL_NAME)
            if name == RANK_COMPARISON_TOOL_NAME:
                return self._rank_comparison(arguments)
            if name in (UNIVERSE_VALUATION_TOOL_NAME, SECTOR_VALUATION_TOOL_NAME):
                return self._universe_valuation(arguments, grouped=name == SECTOR_VALUATION_TOOL_NAME)
            if name == FINANCIAL_TOOL_NAME:
                return self._financial(arguments)
            if name == OPTION_SNAPSHOT_TOOL_NAME:
                return self._option_snapshot(arguments)
            if name == AMERICAN_OPTION_TOOL_NAME:
                return self._american_option(arguments)
            if name == CANDLE_PATTERN_TOOL_NAME:
                return self._candle_patterns(arguments)
            if name == RETURN_DISTRIBUTION_TOOL_NAME:
                return self._return_distribution(arguments)
            if name == MONTHLY_RETURNS_TOOL_NAME:
                return self._monthly_returns(arguments)
            if name == MACRO_CALENDAR_TOOL_NAME:
                return self._macro_calendar(arguments)
            if name == PORTFOLIO_ALLOCATION_TOOL_NAME:
                return self._portfolio_allocation(arguments)
            if name == NOTIONAL_BARS_TOOL_NAME:
                return self._notional_bars(arguments)
            if name == LISTING_DOWNSIDE_RISK_TOOL_NAME:
                return self._listing_downside_risk(arguments)
            if name == RECORDED_TRADE_PRINTS_TOOL_NAME:
                return self._recorded_trade_prints(arguments)
            if name == DIVIDEND_LEDGER_TOOL_NAME:
                return self._dividend_ledger(arguments)
            if name == SESSION_RELATIVE_VOLUME_TOOL_NAME:
                return self._session_relative_volume(arguments)
            if name in (SESSION_TOTAL_RETURN_TOOL_NAME, SESSION_NET_TOTAL_RETURN_TOOL_NAME):
                return self._session_total_returns(arguments, reported_net=name == SESSION_NET_TOTAL_RETURN_TOOL_NAME)
            if name in (TOTAL_RETURN_COMPARISON_TOOL_NAME, NET_TOTAL_RETURN_COMPARISON_TOOL_NAME):
                return self._compare_session_total_returns(
                    arguments, reported_net=name == NET_TOTAL_RETURN_COMPARISON_TOOL_NAME,
                )
            if name in (OBSERVED_TOTAL_RETURN_TOOL_NAME, OBSERVED_NET_TOTAL_RETURN_TOOL_NAME):
                return self._observed_session_total_returns(arguments, reported_net=name == OBSERVED_NET_TOTAL_RETURN_TOOL_NAME)
            if name == SESSION_WEEKDAY_RETURNS_TOOL_NAME:
                return self._session_weekday_returns(arguments)
            if name == RECORDED_PRICE_PROFILE_TOOL_NAME:
                return self._recorded_price_profile(arguments)
            if name == RECORDED_TRADE_MARKOUTS_TOOL_NAME:
                return self._recorded_trade_markouts(arguments)
            if name == PORTFOLIO_SCENARIOS_TOOL_NAME:
                return self._portfolio_scenarios(arguments)
            if name == PORTFOLIO_FX_TOOL_NAME:
                return self._portfolio_fx(arguments)
            if name == EQUITY_CONCENTRATION_TOOL_NAME:
                return self._equity_concentration(arguments)
            if name == EQUITY_TARGET_TOOL_NAME:
                return self._equity_target(arguments)
            raise RequestError(-32602, "Unknown research tool.")
        raise RequestError(-32601, "Method not found.")

    def _evaluate(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - INPUT_SCHEMA["properties"].keys():
            raise RequestError(-32602, "Supply only the documented formula arguments.")
        formula, history = arguments.get("formula"), arguments.get("history_csv")
        if not isinstance(formula, str) or not formula or not isinstance(history, str) or not history:
            raise RequestError(-32602, "Supply a formula and historical OHLCV CSV.")
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        cutoff = (_integer(arguments, "observed_through", 0, MIN_I64, MAX_I64)
                  if "observed_through" in arguments else None)
        functions = _functions(arguments.get("functions", []))
        try:
            values = self._engine.evaluate_formula(formula, history, observed_through=cutoff, functions=functions)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = values.rows[offset:offset + limit]
        end = offset + len(page)
        data = {
            "language_version": values.version,
            "total_rows": len(values.rows),
            "offset": offset,
            "next_offset": end if end < len(values.rows) else None,
            "rows": [
                {"observed_at": row.observed_at, "value_ticks": None if row.value is None else str(row.value)}
                for row in page
            ],
        }
        return _structured(data)

    def _monthly_returns(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - _MONTHLY_INPUT.keys():
            raise RequestError(-32602, "Supply only the documented monthly return arguments.")
        history, observed = arguments.get("history_csv"), arguments.get("observed_through")
        if not isinstance(history, str) or not history or not isinstance(observed, str) or not observed:
            raise RequestError(-32602, "Supply historical OHLCV CSV and an observation cutoff.")
        first = _integer(arguments, "first_year", 0, 1, 9999)
        last = _integer(arguments, "last_year", 0, 1, 9999)
        offset = _integer(arguments, "offset", 0, 0, _MAX_MONTHS)
        limit = _integer(arguments, "limit", 60, 1, _MAX_MONTHLY_PAGE)
        try:
            rows = self._engine.monthly_returns(history, first_year=first, last_year=last, observed_through=observed)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "first_year": first, "last_year": last, "observed_through": observed,
            "total_rows": len(rows), "offset": offset, "next_offset": end if end < len(rows) else None,
            "rows": [{
                "year": month.year, "month": month.month, "window": month.window,
                "prior": _fixed_fields(month.prior, "ticks"), "current": _fixed_fields(month.current, "ticks"),
                "percent_micros": None if month.percent_micros is None else str(month.percent_micros),
            } for month in page],
        })

    def _macro_calendar(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - _MACRO_INPUT.keys():
            raise RequestError(-32602, "Supply only the documented economic calendar arguments.")
        required = MACRO_CALENDAR_TOOL["inputSchema"]["required"]
        if not all(isinstance(arguments.get(field), str) and arguments[field] for field in required):
            raise RequestError(-32602, "Supply an economic calendar CSV, a publication cutoff and a knowledge cutoff.")
        offset = _integer(arguments, "offset", 0, 0, _MAX_MACRO_REPORTS)
        limit = _integer(arguments, "limit", 100, 1, _MAX_MACRO_PAGE)
        try:
            releases = self._engine.macro_as_of(**{field: arguments[field] for field in required})
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        evidence = []
        for release in releases:
            if release.schedule:
                evidence.append((release, "schedule", release.schedule))
            if release.forecast:
                evidence.append((release, "forecast", release.forecast))
            evidence.extend((release, "revision" if record.supersedes else "actual", record)
                            for record in release.actual_history)
        page = evidence[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "published_through": arguments["published_through"], "known_at": arguments["known_at"],
            "total_releases": len(releases), "total_rows": len(evidence), "offset": offset,
            "next_offset": end if end < len(evidence) else None,
            "rows": [{
                "release_id": release.release_id, "series_id": release.series_id, "reference_date": release.reference_date,
                "unit": release.unit, "kind": kind, "record_id": record.record_id, "published_at": record.published_at,
                "observed_at": record.observed_at, "scheduled_at": record.scheduled_at,
                "value_ticks": None if record.value is None else str(record.value), "supersedes": record.supersedes,
            } for release, kind, record in page],
        })

    def _notional_bars(self, arguments) -> dict:
        if (not isinstance(arguments, dict)
                or set(arguments) - NOTIONAL_BARS_INPUT["properties"].keys()
                or set(NOTIONAL_BARS_INPUT["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented recorded notional bar arguments.")
        instrument, trades = arguments["instrument"], arguments["trades_csv"]
        known = arguments.get("known_at")
        if (not isinstance(instrument, str) or not instrument or not isinstance(trades, str) or not trades
                or "known_at" in arguments and not isinstance(known, str)):
            raise RequestError(-32602, "Supply an instrument, trade CSV contents and an optional UTC cutoff as text.")
        target = _integer(arguments, "target_notional_ticks", 0, 1, _MAX_PRICE_TICKS)
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.recorded_notional_bars(instrument, trades, target, known_at=known)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.bars[offset:offset + limit]
        end = offset + len(page)
        bars = []
        for bar in page:
            evidence = asdict(bar)
            for key in ("first_sequence", "last_sequence", "gross_notional_trillionths"):
                evidence[key] = str(evidence[key])
            bars.append(evidence)
        return _structured({
            "instrument": report.instrument, "target_notional_ticks": report.target_notional_ticks, "known_at": known,
            "total_bars": len(report.bars), "offset": offset, "next_offset": end if end < len(report.bars) else None,
            "bars": bars,
        })

    def _recorded_trade_prints(self, arguments) -> dict:
        if (not isinstance(arguments, dict)
                or set(arguments) - RECORDED_TRADE_PRINTS_INPUT["properties"].keys()
                or set(RECORDED_TRADE_PRINTS_INPUT["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented recorded trade print arguments.")
        instrument, trades = arguments["instrument"], arguments["trades_csv"]
        known = arguments.get("known_at")
        if (not isinstance(instrument, str) or not instrument or not isinstance(trades, str) or not trades
                or "known_at" in arguments and not isinstance(known, str)):
            raise RequestError(-32602, "Supply an instrument, trade CSV contents and an optional UTC cutoff as text.")
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.recorded_trade_prints(instrument, trades, known_at=known)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.prints[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "instrument": report.instrument, "known_at": known, "total_prints": len(report.prints),
            "offset": offset, "next_offset": end if end < len(report.prints) else None,
            "prints": [_fixed_fields(row, "sequence", "price_ticks", "size_ticks") for row in page],
        })

    def _candle_patterns(self, arguments) -> dict:
        schema = CANDLE_PATTERN_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented candle pattern arguments.")
        fields = {name: arguments[name] for name in ("calendar_csv", "history_csv", "known_at", "selection")}
        if not all(isinstance(value, str) and value for value in fields.values()):
            raise RequestError(-32602, "Supply the session calendar, history, UTC cutoff and pattern family as text.")
        interval = _integer(arguments, "interval_seconds", 0, 1, _U32_MAX)
        offset = _integer(arguments, "offset", 0, 0, _MAX_CANDLE_PATTERN_HITS)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.replay_candle_patterns(**fields, interval_seconds=interval)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.hits[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "selection": report.selection, "interval_seconds": report.interval_seconds,
            "known_at": fields["known_at"], "total_hits": len(report.hits),
            "offset": offset, "next_offset": end if end < len(report.hits) else None,
            "hits": [asdict(hit) for hit in page],
        })

    def _return_distribution(self, arguments) -> dict:
        schema = RETURN_DISTRIBUTION_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented return distribution arguments.")
        history, known = arguments["history_csv"], arguments["known_through"]
        if not isinstance(history, str) or not history or not isinstance(known, str):
            raise RequestError(-32602, "Supply the history CSV and UTC cutoff as text.")
        width = _integer(arguments, "width_basis_points", 0, 1, 10_000)
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.return_distribution(history, known_through=known, width_basis_points=width)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.bins[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "known_through": known, "width_basis_points": width, "pairs": report.pairs,
            "unavailable": report.unavailable, "unchanged": report.unchanged, "total_bins": len(report.bins),
            "offset": offset, "next_offset": end if end < len(report.bins) else None,
            "bins": [_fixed_fields(bin, "lower", "upper") for bin in page],
        })

    def _recorded_price_profile(self, arguments) -> dict:
        schema = RECORDED_PRICE_PROFILE_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented recorded price profile arguments.")
        fields = {name: arguments[name] for name in _PROFILE_INPUT_TEXT}
        if not all(isinstance(value, str) and value for value in fields.values()):
            raise RequestError(-32602, "Supply the instrument, trade CSV and UTC cutoffs as text.")
        settings = {name: _integer(arguments, name, 0, bounds["minimum"], bounds["maximum"])
                    for name, bounds in _PROFILE_SETTINGS.items()}
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        whole, fractional = divmod(settings["price_width_ticks"], 1_000_000)
        try:
            report = self._engine.recorded_price_profile(
                **fields, bracket_seconds=settings["bracket_seconds"], price_width=f"{whole}.{fractional:06d}",
                value_area_basis_points=settings["value_area_basis_points"],
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        levels = report.levels[offset:offset + limit]
        end = offset + len(levels)
        return _structured({
            "instrument": report.instrument, **{name: fields[name] for name in _TRADE_WINDOW}, **settings,
            "observed_brackets": report.observed_brackets, "total_levels": len(report.levels),
            "offset": offset, "next_offset": end if end < len(report.levels) else None,
            "volume": _fixed_fields(report.volume, *_PROFILE_AREA_FIELDS),
            "time_opportunities": _fixed_fields(report.time_opportunities, *_PROFILE_AREA_FIELDS),
            "levels": [_fixed_fields(level, *_PROFILE_PRICE_FIELDS, *_PROFILE_VOLUME_FIELDS) for level in levels],
        })

    def _recorded_trade_markouts(self, arguments) -> dict:
        schema = RECORDED_TRADE_MARKOUTS_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented recorded trade markout arguments.")
        fields = {name: arguments[name] for name in _MARKOUT_INPUT_TEXT}
        if not all(isinstance(value, str) and value for value in fields.values()):
            raise RequestError(-32602, "Supply the instrument, trade and depth CSVs and UTC cutoffs as text.")
        horizon = _integer(arguments, "horizon_seconds", 0, 1, 86_400)
        age = _integer(arguments, "max_quote_age_seconds", 0, 1, _U32_MAX)
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.recorded_trade_markouts(
                **fields, horizon_seconds=horizon, max_quote_age_seconds=age,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        rows = []
        for row in page:
            evidence = _fixed_fields(row, "sequence", "price_ticks", "size_ticks", "markout_half_ticks")
            evidence["classification_quote"] = _markout_quote_payload(row.classification_quote)
            evidence["horizon_quote"] = _markout_quote_payload(row.horizon_quote)
            rows.append(evidence)
        return _structured({
            "instrument": report.instrument, **{name: fields[name] for name in _TRADE_WINDOW},
            "horizon_seconds": horizon, "max_quote_age_seconds": age,
            "total_rows": len(report.rows), "offset": offset,
            "next_offset": end if end < len(report.rows) else None,
            "rows": rows,
        })

    def _dividend_ledger(self, arguments) -> dict:
        if (not isinstance(arguments, dict)
                or set(arguments) - DIVIDEND_LEDGER_INPUT["properties"].keys()
                or set(DIVIDEND_LEDGER_INPUT["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented dividend ledger arguments.")
        instrument, dividends = arguments["instrument"], arguments["dividends_csv"]
        positions, known = arguments.get("positions_csv"), arguments.get("known_at")
        if (not isinstance(instrument, str) or not instrument or not isinstance(dividends, str) or not dividends
                or "positions_csv" in arguments and (not isinstance(positions, str) or not positions)
                or "known_at" in arguments and not isinstance(known, str)
                or ("shares" in arguments) == ("positions_csv" in arguments)):
            raise RequestError(-32602, "Supply dividend CSV and exactly one of fixed shares or dated positions.")
        shares = _integer(arguments, "shares", 0, 0, 1_000_000) if "shares" in arguments else None
        offset = _integer(arguments, "offset", 0, 0, 50_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.dividend_ledger(
                instrument, dividends, shares=shares, positions_csv=positions, known_at=known,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        events = []
        for event in report.events[offset:offset + limit]:
            evidence = _fixed_fields(event, "amount_per_share", "withholding_per_share")
            evidence["movements"] = [
                _fixed_fields(row, "receivable_delta", "cash_delta", "receivable", "cash",
                              "withholding_delta", "withholding")
                for row in event.movements
            ]
            events.append(evidence)
        end = offset + len(events)
        return _structured({
            "instrument": report.instrument, "known_at": known, "fixed_shares": report.fixed_shares,
            "total_events": len(report.events), "offset": offset,
            "next_offset": end if end < len(report.events) else None, "events": events,
        })

    def _session_relative_volume(self, arguments) -> dict:
        schema = SESSION_RELATIVE_VOLUME_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented session relative volume arguments.")
        fields = {name: arguments[name] for name in _SESSION_CALENDAR_FIELDS}
        if not all(isinstance(value, str) and value for value in fields.values()):
            raise RequestError(-32602, "Supply calendar CSV, OHLCV CSV and a UTC cutoff as text.")
        interval = _integer(arguments, "interval_seconds", 0, 1, 86_400)
        lookback = _integer(arguments, "lookback_sessions", 0, 1, 10_000)
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.session_relative_volume(
                **fields, interval_seconds=interval, lookback_sessions=lookback,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "known_at": fields["known_at"], "interval_seconds": interval,
            "lookback_sessions": lookback, "total_rows": len(report.rows), "offset": offset,
            "next_offset": end if end < len(report.rows) else None,
            "rows": [_fixed_fields(row, "volume_ticks", "baseline_sum_ticks", "average_ticks", "relative_ticks")
                     for row in page],
        })

    def _session_total_returns(self, arguments, *, reported_net: bool) -> dict:
        schema = SESSION_TOTAL_RETURN_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented session total-return arguments.")
        fields = {name: arguments[name] for name in (*_TOTAL_RETURN_TEXT, *_TOTAL_RETURN_REPORTS) if name in arguments}
        if any(not isinstance(value, str) for value in fields.values()):
            raise RequestError(-32602, "Supply report CSVs, instrument, currency and UTC cutoff as text.")
        interval = _integer(arguments, "interval_seconds", 0, 1, 86_400)
        offset = _integer(arguments, "offset", 0, 0, 10_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        replay = self._engine.session_net_total_returns if reported_net else self._engine.session_total_returns
        try:
            report = replay(**fields, interval_seconds=interval)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        rows = [_total_return_payload(row) for row in report.sessions[offset:offset + limit]]
        end = offset + len(rows)
        return _structured({
            "instrument": report.instrument, "currency": report.currency, "known_at": fields["known_at"],
            "interval_seconds": interval, "total_rows": len(report.sessions), "offset": offset,
            "next_offset": end if end < len(report.sessions) else None, "rows": rows,
        })

    def _compare_session_total_returns(self, arguments, *, reported_net: bool) -> dict:
        schema = TOTAL_RETURN_COMPARISON_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented total-return comparison arguments.")
        fields = {name: arguments[name] for name in ("calendar_csv", "currency", "known_at")}
        if any(not isinstance(value, str) for value in fields.values()):
            raise RequestError(-32602, "Supply the calendar CSV, currency and UTC cutoff as text.")
        legs = []
        for name in ("series", "benchmark"):
            leg = arguments[name]
            if (not isinstance(leg, dict) or set(leg) - _TOTAL_RETURN_LEG_INPUT["properties"].keys()
                    or set(_TOTAL_RETURN_LEG_INPUT["required"]) - leg.keys()
                    or any(not isinstance(value, str) for value in leg.values())):
                raise RequestError(-32602, "Supply both instrument IDs and each authorized CSV as text.")
            legs.append(SessionTotalReturnLeg(**leg))
        interval = _integer(arguments, "interval_seconds", 0, 1, 86_400)
        offset = _integer(arguments, "offset", 0, 0, 10_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        compare = (self._engine.compare_session_net_total_returns if reported_net
                   else self._engine.compare_session_total_returns)
        try:
            report = compare(
                **fields, series=legs[0], benchmark=legs[1], interval_seconds=interval,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        rows = [{
            "series": _total_return_payload(row.series),
            "benchmark": _total_return_payload(row.benchmark),
            "active_percent": None if row.active_percent is None else str(row.active_percent),
        } for row in report.sessions[offset:offset + limit]]
        end = offset + len(rows)
        return _structured({
            "instrument": report.instrument, "benchmark": report.benchmark, "currency": report.currency,
            "known_at": fields["known_at"], "interval_seconds": interval, "total_rows": len(report.sessions),
            "offset": offset, "next_offset": end if end < len(report.sessions) else None, "rows": rows,
        })

    def _observed_session_total_returns(self, arguments, *, reported_net: bool) -> dict:
        schema = OBSERVED_TOTAL_RETURN_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented observed total-return arguments.")
        fields = {name: arguments[name] for name in ("calendar_csv", "currency", "known_at")}
        if any(not isinstance(value, str) for value in fields.values()):
            raise RequestError(-32602, "Supply the calendar CSV, currency and UTC cutoff as text.")
        legs = {}
        for name in ("series", "benchmark"):
            if name not in arguments:
                continue
            leg = arguments[name]
            if (not isinstance(leg, dict) or set(leg) - _OBSERVED_TOTAL_RETURN_LEG["properties"].keys()
                    or set(_OBSERVED_TOTAL_RETURN_LEG["required"]) - leg.keys()
                    or any(not isinstance(value, str) for value in leg.values())
                    or leg["price_kind"] not in ("raw", "provider")):
                raise RequestError(-32602, "Supply canonical instruments and an authorized raw or provider price CSV for each leg.")
            legs[name] = ObservedSessionTotalReturnLeg(**leg)
        interval = _integer(arguments, "interval_seconds", 0, 1, 86_400)
        offset = _integer(arguments, "offset", 0, 0, 10_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        replay = (self._engine.observed_session_net_total_returns if reported_net
                  else self._engine.observed_session_total_returns)
        try:
            report = replay(**fields, **legs, interval_seconds=interval)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.sessions[offset:offset + limit]
        if isinstance(report, ObservedSessionTotalReturnSnapshot):
            benchmark = None
            rows = [{"series": _total_return_payload(row), "benchmark": None, "active_percent": None} for row in page]
        else:
            benchmark = report.benchmark
            rows = [{
                "series": _total_return_payload(row.series),
                "benchmark": _total_return_payload(row.benchmark),
                "active_percent": None if row.active_percent is None else str(row.active_percent),
            } for row in page]
        end = offset + len(rows)
        return _structured({
            "instrument": report.instrument, "benchmark": benchmark, "currency": report.currency,
            "known_at": fields["known_at"], "interval_seconds": interval, "total_rows": len(report.sessions),
            "offset": offset, "next_offset": end if end < len(report.sessions) else None, "rows": rows,
        })

    def _session_weekday_returns(self, arguments) -> dict:
        schema = SESSION_WEEKDAY_RETURNS_INPUT
        if (not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys()
                or set(schema["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented session weekday return arguments.")
        fields = {name: arguments[name] for name in _SESSION_CALENDAR_FIELDS}
        if not all(isinstance(value, str) and value for value in fields.values()):
            raise RequestError(-32602, "Supply calendar CSV, OHLCV CSV and a UTC cutoff as text.")
        interval = _integer(arguments, "interval_seconds", 0, 1, 86_400)
        offset = _integer(arguments, "offset", 0, 0, 10_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.session_weekday_returns(**fields, interval_seconds=interval)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        weekdays = [
            {**asdict(day), "distribution": _fixed_fields(day.distribution, *_WEEKDAY_DISTRIBUTION_FIELDS)}
            for day in report.weekdays
        ]
        rows = []
        for row in report.sessions[offset:offset + limit]:
            payload = _fixed_fields(row, "percent")
            payload["trading_date"] = row.trading_date.isoformat()
            for name, close in (("prior", row.prior), ("current", row.current)):
                payload[name] = None if close is None else {"observed_at": close.at, "ticks": str(close.ticks)}
            rows.append(payload)
        end = offset + len(rows)
        return _structured({
            "known_at": fields["known_at"], "interval_seconds": interval,
            "total_rows": len(report.sessions), "offset": offset,
            "next_offset": end if end < len(report.sessions) else None,
            "weekdays": weekdays, "rows": rows,
        })

    def _listing_downside_risk(self, arguments) -> dict:
        if (not isinstance(arguments, dict)
                or set(arguments) - LISTING_DOWNSIDE_RISK_INPUT["properties"].keys()
                or set(LISTING_DOWNSIDE_RISK_INPUT["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented listing downside risk arguments.")
        fields = {name: arguments[name] for name in _RISK_QUERY_TEXT}
        if not all(isinstance(value, str) and value for value in fields.values()):
            raise RequestError(-32602, "Supply membership and prices CSV, two listing IDs and three UTC cutoffs as text.")
        interval = _integer(arguments, "interval_seconds", 0, 1, _U32_MAX)
        window = _integer(arguments, "window_periods", 0, 2, 100_000)
        scale = _integer(arguments, "volatility_periods", 1, 1, _U32_MAX)
        offset = _integer(arguments, "offset", 0, 0, 100_000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.listing_downside_risk_as_of(
                **fields, interval_seconds=interval, window_periods=window, volatility_periods=scale,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{name: fields[name] for name in _PORTFOLIO_TIMES},
            "left_listing_id": report.left_listing_id, "right_listing_id": report.right_listing_id,
            "interval_seconds": interval, "window_periods": window, "volatility_periods": scale,
            "total_windows": len(report.rows), "offset": offset,
            "next_offset": end if end < len(report.rows) else None,
            "rows": [asdict(row) for row in page],
        })

    def _portfolio_allocation(self, arguments) -> dict:
        if (not isinstance(arguments, dict)
                or set(arguments) - PORTFOLIO_ALLOCATION_INPUT["properties"].keys()
                or set(PORTFOLIO_ALLOCATION_INPUT["required"]) - arguments.keys()):
            raise RequestError(-32602, "Supply the documented portfolio allocation arguments.")
        fields = {name: arguments[name] for name in _ALLOCATION_QUERY_TEXT}
        listings = arguments["listing_ids"]
        if not all(isinstance(value, str) and value for value in fields.values()) or not isinstance(listings, list):
            raise RequestError(-32602, "Supply membership and prices CSV, three UTC cutoffs and a listing array.")
        interval = _integer(arguments, "interval_seconds", 0, 1, _U32_MAX)
        maximum = _integer(arguments, _ALLOCATION_MAXIMUM, 0, 1, 10_000) if _ALLOCATION_MAXIMUM in arguments else None
        try:
            report = self._engine.portfolio_allocation_as_of(
                **fields, listing_ids=listings, interval_seconds=interval, maximum_weight_basis_points=maximum,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        result = asdict(report)
        if maximum is None:
            result.pop(_ALLOCATION_MAXIMUM)
        result["listings"] = list(result["listings"])
        result.update({name: fields[name] for name in _PORTFOLIO_TIMES})
        return _structured(result)

    def _portfolio_scenarios(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - PORTFOLIO_SCENARIOS_INPUT["properties"].keys():
            raise RequestError(-32602, "Supply only the documented portfolio scenario arguments.")
        if set(PORTFOLIO_SCENARIOS_INPUT["required"]) - arguments.keys():
            raise RequestError(-32602, "Supply both CSVs, UTC cutoffs, scenario settings and allocations.")
        text = {field: arguments[field] for field in _PORTFOLIO_TEXT}
        if not all(isinstance(value, str) and value for value in text.values()):
            raise RequestError(-32602, "Supply CSV contents, UTC cutoffs, starting value and seed as text.")
        seed = text["seed"]
        if not re.fullmatch(_PORTFOLIO_SEED, seed) or int(seed) >= 1 << 64:
            raise RequestError(-32602, "Supply an unsigned 64-bit seed as decimal text.")
        allocations = arguments["allocations"]
        if not isinstance(allocations, list) or not 2 <= len(allocations) <= 16 or any(
                not isinstance(item, dict) or item.keys() != _PORTFOLIO_ALLOCATION.keys() for item in allocations):
            raise RequestError(-32602, "Supply 2 to 16 allocations with listing IDs and weights in basis points.")
        settings = {field: _integer(arguments, field, low, low, high)
                    for field, (low, high) in _PORTFOLIO_INTEGERS.items()}
        size = _integer(arguments, "block_size", 1, 1, settings["horizon"])
        offset = _integer(arguments, "offset", 0, 0, _PORTFOLIO_MAX_PATHS)
        limit = _integer(arguments, "limit", 100, 1, _PORTFOLIO_MAX_PAGE)
        try:
            result = self._engine.portfolio_scenarios(
                **{**text, "seed": int(seed)}, **settings,
                allocations=tuple(ScenarioAllocation(**item) for item in allocations), block_size=size,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        page = result.paths[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{field: text[field] for field in _PORTFOLIO_TIMES},
            "seed": seed, "horizon": settings["horizon"], "block_size": result.block_size,
            "expected_vectors": result.expected_vectors, "eligible_vectors": result.eligible_vectors,
            "eligible_blocks": result.eligible_blocks, "loss_paths": result.loss_paths,
            "total_paths": len(result.paths), "offset": offset, "next_offset": end if end < len(result.paths) else None,
            "coverage": [asdict(row) for row in result.coverage],
            "percentiles": {field: list(map(str, getattr(result, field))) for field in _PORTFOLIO_VALUE_FIELDS},
            "paths": [
                {"path_number": number, **_fixed_fields(path, *_PORTFOLIO_VALUE_FIELDS)}
                for number, path in enumerate(page, offset + 1)
            ],
        })

    def _portfolio_fx(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - PORTFOLIO_FX_INPUT["properties"].keys():
            raise RequestError(-32602, "Supply only the documented portfolio FX arguments.")
        text = {field: arguments.get(field) for field in (*_FX_TEXT, "rates_csv")}
        if not all(isinstance(value, str) and value for value in text.values()):
            raise RequestError(-32602, "Supply the reporting currency, both UTC cutoffs and FX CSV contents.")
        amounts = arguments.get("amounts")
        if not isinstance(amounts, list) or len(amounts) > _MAX_FX_CURRENCIES or any(
                not isinstance(item, dict) or item.keys() != _FX_AMOUNT.keys()
                or not isinstance(item["currency"], str) or not isinstance(item["subtotal_ticks"], str)
                or not _WIDE.fullmatch(item["subtotal_ticks"]) for item in amounts):
            raise RequestError(-32602, "Supply source currencies with exact integer subtotal ticks as decimal text.")
        offset = _integer(arguments, "offset", 0, 0, _MAX_FX_CURRENCIES)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            result = self._engine.portfolio_fx_as_of(
                **text, amounts=tuple(FxAmount(item["currency"], int(item["subtotal_ticks"])) for item in amounts),
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        page = result.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{field: text[field] for field in _FX_TEXT},
            "known_subtotal_ticks": None if result.known_subtotal is None else str(result.known_subtotal),
            "total_rows": len(result.rows), "offset": offset, "next_offset": end if end < len(result.rows) else None,
            "rows": [{
                "currency": row.currency, "subtotal_ticks": str(row.subtotal),
                "converted_ticks": None if row.converted is None else str(row.converted),
                "rate": _fixed_fields(row.rate, "rate_ticks"),
            } for row in page],
        })

    def _equity_concentration(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - EQUITY_CONCENTRATION_INPUT["properties"].keys():
            raise RequestError(-32602, "Supply only the documented equity concentration arguments.")
        text = {field: arguments.get(field) for field in _CONCENTRATION_TEXT}
        if not all(isinstance(value, str) and value for value in text.values()):
            raise RequestError(-32602, "Supply all three CSV contents and both UTC cutoffs.")
        offset = _integer(arguments, "offset", 0, 0, _MAX_CONCENTRATION_POSITIONS)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.equity_concentration_as_of(**text)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        rows = [(group, row) for group in report.groups for row in group.positions]
        page = rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{field: text[field] for field in _FX_TIMES},
            "total_rows": len(rows), "offset": offset, "next_offset": end if end < len(rows) else None,
            "rows": [{
                "currency": group.currency,
                "gross_mark_ticks": None if group.gross_mark is None else str(group.gross_mark),
                "listing_id": row.listing_id, "rank": row.rank,
                "mark_ticks": None if row.mark is None else str(row.mark),
                "weight_micros": None if row.weight_micros is None else str(row.weight_micros),
            } for group, row in page],
        })

    def _equity_target(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - EQUITY_TARGET_INPUT["properties"].keys():
            raise RequestError(-32602, "Supply only the documented equity target arguments.")
        text = {field: arguments.get(field) for field in _TARGET_REQUIRED}
        terms = arguments.get("terms_csv", "")
        if not all(isinstance(value, str) and value for value in text.values()) or not isinstance(terms, str):
            raise RequestError(-32602, "Supply the required CSV contents and both UTC cutoffs.")
        offset = _integer(arguments, "offset", 0, 0, _MAX_EQUITY_TARGET_ROWS)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.equity_target_drift_as_of(**text, terms_csv=terms)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{field: text[field] for field in _FX_TIMES},
            "total_rows": len(report.rows), "offset": offset, "next_offset": end if end < len(report.rows) else None,
            "rows": [{
                "currency": row.currency, "listing_id": row.listing_id, "in_equity": row.in_equity,
                "actual_weight_micros": None if row.actual_weight_micros is None else str(row.actual_weight_micros),
                "target": _fixed_fields(row.target, "weight_micros"),
                "drift_micros": None if row.drift_micros is None else str(row.drift_micros),
            } for row in page],
        })

    def _screen(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - SCREEN_INPUT_SCHEMA["properties"].keys():
            raise RequestError(-32602, "Supply only the documented universe screen arguments.")
        required = SCREEN_INPUT_SCHEMA["required"]
        if not all(isinstance(arguments.get(field), str) and arguments[field] for field in required):
            raise RequestError(-32602, "Supply both CSVs and the baseline, effective and known times.")
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        include_breadth = arguments.get("include_breadth", False)
        if not isinstance(include_breadth, bool):
            raise RequestError(-32602, "Use a boolean for include_breadth.")
        screen = self._engine.screen_universe_report if include_breadth else self._engine.screen_universe
        try:
            report = screen(**{field: arguments[field] for field in required})
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **({"breadth": asdict(report.breadth)} if include_breadth else {}),
            "universe": report.universe,
            "total_rows": len(report.rows),
            "offset": offset,
            "next_offset": end if end < len(report.rows) else None,
            "rows": [
                {
                    "listing_id": row.listing_id,
                    "instrument": row.instrument,
                    "membership_change_id": row.membership_change_id,
                    "membership_effective_at": row.membership_effective_at,
                    "membership_observed_at": row.membership_observed_at,
                    "rank": row.rank,
                    "return_units": None if row.return_units is None else str(row.return_units),
                    "baseline": _price(row.baseline),
                    "current": _price(row.current),
                    **{field: value for field in _SCREEN_WITHDRAWAL_PROPERTIES
                       if (value := getattr(row, field)) is not None},
                }
                for row in page
            ],
        })

    def _universe_total_return(self, arguments, *, reported_net: bool) -> dict:
        inputs = _universe_return_inputs(arguments, _UNIVERSE_TOTAL_RETURN_INPUT_PROPERTIES, _UNIVERSE_TOTAL_RETURN_REQUIRED)
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        screen = self._engine.screen_universe_net_total_return if reported_net else self._engine.screen_universe_total_return
        try:
            result = screen(**inputs)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = result.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{key: inputs[key] for key in ("baseline_at", "effective_at", "known_at", "currency")},
            "universe": result.universe,
            "total_rows": len(result.rows),
            "offset": offset,
            "next_offset": end if end < len(result.rows) else None,
            "rows": [_total_return_rank_payload(item) for item in page],
        })

    def _sector_return_heatmap(self, arguments, *, reported_net: bool) -> dict:
        inputs = _universe_return_inputs(arguments, _SECTOR_RETURN_PROPERTIES, _SECTOR_RETURN_REQUIRED)
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        heatmap = self._engine.sector_net_total_return_heatmap if reported_net else self._engine.sector_total_return_heatmap
        try:
            report = heatmap(**inputs)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        return _structured(_sector_return_page(report, inputs, offset, limit))

    def _sector_comparison(self, arguments, *, reported_net: bool) -> dict:
        inputs = _universe_return_inputs(arguments, _SECTOR_COMPARISON_PROPERTIES, _SECTOR_COMPARISON_REQUIRED)
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        compare = (self._engine.compare_sector_net_total_return_heatmaps if reported_net
                   else self._engine.compare_sector_total_return_heatmaps)
        try:
            report = compare(**inputs)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        def page(side, snapshot):
            cutoffs = {key: inputs[f"{side}_{key}"] for key in ("effective_at", "known_at")}
            settings = {**cutoffs, "baseline_at": inputs["baseline_at"], "currency": inputs["currency"]}
            return _sector_return_page(snapshot, settings, offset, limit)

        before, after = page("before", report.before), page("after", report.after)
        return _structured({
            "offset": offset, "next_offset": before["next_offset"] or after["next_offset"],
            "before": before, "after": after,
        })

    def _sector_heatmap(self, arguments) -> dict:
        schema = _SECTOR_HEATMAP_INPUT
        if not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys():
            raise RequestError(-32602, "Supply only the documented sector heatmap arguments.")
        text = {key: arguments.get(key) for key in schema["required"]}
        if not all(isinstance(value, str) and value for value in text.values()):
            raise RequestError(-32602, "Supply the membership, price and sector CSVs and the three UTC times.")
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.sector_heatmap(**text)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        return _structured({
            **{key: text[key] for key in _SECTOR_TIMES},
            **_sector_page(report, offset, limit, lambda row: _fixed_fields(row, "return_units", "contribution")),
        })

    def _breadth_series(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - _BREADTH_SERIES_INPUT["properties"].keys():
            raise RequestError(-32602, "Supply only the documented market breadth series arguments.")
        text = {key: arguments.get(key) for key in _BREADTH_SERIES_REQUIRED_TEXT}
        if not all(isinstance(value, str) and value for value in text.values()):
            raise RequestError(-32602, "Supply both CSVs and the start, end and known UTC times.")
        interval = _integer(arguments, "interval_seconds", 0, 1, 0xffffffff)
        offset = _integer(arguments, "offset", 0, 0, MAX_ROWS)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.market_breadth_series(**text, interval_seconds=interval)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        page = report.points[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "universe": report.universe, "total_points": len(report.points), "offset": offset,
            "next_offset": end if end < len(report.points) else None,
            "points": [asdict(point) for point in page],
        })

    def _linked_rank_comparison(self, arguments, *, net: bool) -> dict:
        inputs = _universe_return_inputs(arguments, _LINKED_RANK_COMPARISON_PROPERTIES,
                                         _LINKED_RANK_COMPARISON_REQUIRED)
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.compare_universe_total_return_ranks(**inputs, net=net)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        def leg(item):
            membership = ({"state": item.state, "change_id": item.change_id, "effective_at": item.effective_at,
                           "observed_at": item.observed_at} if item.state is not None else None)
            return {"membership": membership, "ranking": (
                _total_return_rank_payload(item.ranking) if item.ranking is not None else None
            )}

        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{key: inputs[key] for key in (*_RANK_TIMES, "currency")},
            "universe": report.universe, "total_rows": len(report.rows),
            "offset": offset, "next_offset": end if end < len(report.rows) else None,
            "rows": [{
                "listing_id": row.listing_id, "instrument": row.instrument,
                "before": leg(row.before), "after": leg(row.after), "rank_move": row.rank_move,
                "return_change_ticks": None if row.return_change_ticks is None else str(row.return_change_ticks),
            } for row in page],
        })

    def _rank_comparison(self, arguments) -> dict:
        if not isinstance(arguments, dict) or set(arguments) - RANK_COMPARISON_INPUT_SCHEMA["properties"].keys():
            raise RequestError(-32602, "Supply only the documented rank comparison arguments.")
        required = RANK_COMPARISON_INPUT_SCHEMA["required"]
        if not all(isinstance(arguments.get(key), str) and arguments[key] for key in required):
            raise RequestError(-32602, "Supply both CSVs and the baseline and before and after cutoffs.")
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            report = self._engine.compare_universe_ranks(**{key: arguments[key] for key in required})
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}

        def leg(value: ScreenComparisonLeg) -> dict:
            return {
                "status": value.status, "change_id": value.change_id,
                "effective_at": value.effective_at, "observed_at": value.observed_at,
                "rank": value.rank, "return_units": None if value.return_units is None else str(value.return_units),
                "baseline": _price(value.baseline), "current": _price(value.current),
                **{field: time for field in _SCREEN_WITHDRAWAL_PROPERTIES
                   if (time := getattr(value, field)) is not None},
            }

        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "universe": report.universe,
            **{key: arguments[key] for key in _RANK_TIMES},
            "total_rows": len(report.rows), "offset": offset,
            "next_offset": end if end < len(report.rows) else None,
            "rows": [
                {"listing_id": row.listing_id, "instrument": row.instrument, "before": leg(row.before),
                 "after": leg(row.after), "rank_move": row.rank_move}
                for row in page
            ],
        })

    def _universe_valuation(self, arguments, *, grouped: bool) -> dict:
        schema = _SECTOR_VALUATION_INPUT if grouped else _VALUATION_INPUT
        if not isinstance(arguments, dict) or set(arguments) - schema["properties"].keys():
            raise RequestError(-32602, "Supply only the documented valuation arguments.")
        inputs = {key: arguments.get(key) for key in schema["required"]}
        if not all(isinstance(value, str) and value for value in inputs.values()):
            raise RequestError(-32602, "Supply the CSV sources, UTC cutoffs, metric and basis.")
        offset = _integer(arguments, "offset", 0, 0, 5000)
        limit = _integer(arguments, "limit", 200, 1, MAX_ROWS)
        try:
            if grouped:
                report = self._engine.screen_sector_valuation(**inputs)
                groups = []
                position = 0
                for group in report.groups:
                    after = position + group.member_count
                    listings = group.listings[max(offset - position, 0):max(offset + limit - position, 0)]
                    if listings:
                        groups.append({
                            "sector": group.sector, "member_count": group.member_count, "covered_count": group.covered_count,
                            "median_ticks": None if group.median_ticks is None else str(group.median_ticks),
                            "listings": [{
                                "ranking": _valuation_rank_payload(item.ranking),
                                "sector_rank": item.sector_rank,
                                "classification_effective_at": item.classification_effective_at,
                                "classification_observed_at": item.classification_observed_at,
                            } for item in listings],
                        })
                    position = after
                end = offset + limit
                return _structured({
                    **{key: inputs[key] for key in ("effective_at", "known_at", "metric", "basis")},
                    "universe": report.universe, "total_rows": report.member_count, "covered_count": report.covered_count,
                    "offset": offset, "next_offset": end if end < report.member_count else None, "groups": groups,
                })
            report = self._engine.screen_universe_valuation(**inputs)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.rows[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            **{key: inputs[key] for key in ("effective_at", "known_at", "metric", "basis")},
            "universe": report.universe, "total_rows": len(report.rows),
            "offset": offset, "next_offset": end if end < len(report.rows) else None,
            "rows": [_valuation_rank_payload(row) for row in page],
        })

    def _financial(self, arguments) -> dict:
        properties = FINANCIAL_INPUT_SCHEMA["properties"]
        if not isinstance(arguments, dict) or set(arguments) - properties.keys():
            raise RequestError(-32602, "Supply only the documented financial snapshot arguments.")
        required = FINANCIAL_INPUT_SCHEMA["required"]
        fields = required + (["capitalization_csv"] if "capitalization_csv" in arguments else [])
        if not all(isinstance(arguments.get(field), str) and arguments[field] for field in fields):
            raise RequestError(-32602, "Supply filing CSV contents, an issuer and both UTC times.")
        try:
            report = self._engine.financial_snapshot(**arguments)
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        return _structured(_financial_content(report, arguments["valuation_at"], arguments["known_at"]))

    def _option_snapshot(self, arguments) -> dict:
        properties = OPTION_SNAPSHOT_INPUT["properties"]
        if not isinstance(arguments, dict) or set(arguments) - properties.keys():
            raise RequestError(-32602, "Supply only the documented option snapshot arguments.")
        if not all(isinstance(arguments.get(field), str) and arguments[field] for field in _OPTION_QUERY_FIELDS):
            raise RequestError(-32602, "Supply underlying and option CSV contents and both UTC times.")
        max_age = _integer(arguments, "max_age", _MAX_OPTION_AGE, 0, _U32_MAX)
        offset = _integer(arguments, "offset", 0, 0, _MAX_OPTION_ROWS)
        limit = _integer(arguments, "limit", _DEFAULT_OPTION_PAGE, 1, MAX_ROWS)
        try:
            report = self._engine.option_snapshot(
                **{field: arguments[field] for field in _OPTION_QUERY_FIELDS}, max_age=max_age,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        page = report.options[offset:offset + limit]
        end = offset + len(page)
        return _structured({
            "instrument": report.instrument,
            "currency": report.currency,
            "effective_at": arguments["effective_at"],
            "known_at": arguments["known_at"],
            "underlying": _fixed_fields(report.underlying, "spot_ticks", "rate_units", "dividend_yield_units"),
            "total_rows": len(report.options),
            "offset": offset,
            "next_offset": end if end < len(report.options) else None,
            "rows": [_fixed_fields(row, "strike_ticks", "bid_ticks", "ask_ticks") for row in page],
        })

    def _american_option(self, arguments) -> dict:
        properties = AMERICAN_OPTION_INPUT["properties"]
        if not isinstance(arguments, dict) or set(arguments) - properties.keys():
            raise RequestError(-32602, "Supply only the documented American option valuation arguments.")
        if not all(isinstance(arguments.get(field), str) and arguments[field] for field in _AMERICAN_OPTION_FIELDS):
            raise RequestError(-32602, "Supply both CSVs, a contract ID and both UTC times.")
        max_age = _integer(arguments, "max_age", _MAX_OPTION_AGE, 0, _U32_MAX)
        steps = _integer(arguments, "steps", 128, 1, 256)
        volatility = arguments.get("volatility")
        if "volatility" in arguments and (type(volatility) not in (float, int) or not 0 <= volatility <= 10):
            raise RequestError(-32602, "Supply annual volatility as a number from 0 to 10.")
        cash = arguments.get("cash_dividends_csv")
        if "cash_dividends_csv" in arguments and (not isinstance(cash, str) or not cash):
            raise RequestError(-32602, "Supply cash dividends as CSV contents.")
        try:
            report = self._engine.american_option_valuation(
                **{field: arguments[field] for field in _AMERICAN_OPTION_FIELDS},
                max_age=max_age, steps=steps, volatility=volatility, cash_dividends_csv=cash,
            )
        except (ResearchError, ValueError) as error:
            return {"content": _text(str(error)), "isError": True}
        return _structured({
            "contract_id": report.contract_id,
            "currency": report.currency,
            "effective_at": arguments["effective_at"],
            "known_at": arguments["known_at"],
            "status": report.status,
            "price": report.price,
            "volatility": report.volatility,
            "dividends": [_fixed_fields(row, "amount_per_share_ticks") for row in report.dividends],
        })


def run(server: ResearchServer, read: BinaryIO, write: BinaryIO) -> None:
    while frame := read.readline(MAX_FRAME_BYTES + 1):
        too_long = len(frame) > MAX_FRAME_BYTES
        if too_long:
            reply = _error(None, -32600, "The request exceeds the transport byte limit.")
        else:
            try:
                message = json.loads(frame.decode("utf-8"), parse_constant=_invalid_number)
            except (ValueError, RecursionError):
                reply = _error(None, -32700, "Invalid JSON.")
            else:
                reply = server.handle(message)
        if reply is not None:
            write.write(json.dumps(reply, separators=(",", ":")).encode("ascii") + b"\n")
            write.flush()
        if too_long:
            break


def main() -> None:
    parser = argparse.ArgumentParser(description="Serve local MarketWeft research over MCP standard input and output.")
    parser.add_argument("--engine", required=True, type=Path, help="Path to the MarketWeft native research executable")
    parser.add_argument("--timeout", type=float, default=15.0, help="Timeout in seconds for each native query")
    arguments = parser.parse_args()
    try:
        engine = ResearchEngine(arguments.engine, timeout=arguments.timeout)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    try:
        run(ResearchServer(engine), sys.stdin.buffer, sys.stdout.buffer)
    except BrokenPipeError:
        return


if __name__ == "__main__":
    main()
