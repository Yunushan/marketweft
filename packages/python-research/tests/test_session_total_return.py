from datetime import date, datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

from marketweft_research import ObservedSessionTotalReturnLeg, ResearchEngine, ResearchError, SessionTotalReturnLeg
from test_mcp import INITIALIZE, rpc, wire


ROOT = Path(__file__).resolve().parents[3]
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
FIXTURES = ROOT / "crates/core/tests/fixtures"
CALENDAR, BARS, SPLITS, DIVIDENDS = (
    (FIXTURES / f"synthetic-total-return-{kind}.csv").read_text(encoding="utf-8")
    for kind in ("sessions", "bars", "splits", "dividends")
)
BENCHMARK_BARS, BENCHMARK_DIVIDENDS = (
    (FIXTURES / f"synthetic-total-return-benchmark-{kind}.csv").read_text(encoding="utf-8")
    for kind in ("bars", "dividends")
)
NET_DIVIDENDS = (FIXTURES / "synthetic-session-net-total-return-dividends.csv").read_text(encoding="utf-8")
NET_BENCHMARK = (FIXTURES / "synthetic-session-net-total-return-benchmark-dividends.csv").read_text(encoding="utf-8")
PRICE_SERIES, PRICE_BENCHMARK = (
    (FIXTURES / f"synthetic-total-return-provider-{kind}.csv").read_text(encoding="utf-8")
    for kind in ("series", "benchmark")
)


class SessionTotalReturnTests(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def report(self, cutoff, **changes):
        options = dict(instrument="DEMO:TOTAL", currency="USD", interval_seconds=60,
                       splits_csv=SPLITS, dividends_csv=DIVIDENDS)
        return self.engine.session_total_returns(CALENDAR, BARS, known_at=cutoff, **(options | changes))

    def comparison(self, cutoff, **changes):
        options = dict(
            series=SessionTotalReturnLeg("DEMO:TOTAL", BARS, SPLITS, DIVIDENDS),
            benchmark=SessionTotalReturnLeg("DEMO:BENCHMARK", BENCHMARK_BARS, dividends_csv=BENCHMARK_DIVIDENDS),
            currency="USD", interval_seconds=60,
        )
        return self.engine.compare_session_total_returns(CALENDAR, known_at=cutoff, **(options | changes))

    def observed(self, known, **changes):
        options = dict(
            series=ObservedSessionTotalReturnLeg("DEMO:TOTAL", "provider", PRICE_SERIES, SPLITS, DIVIDENDS),
            benchmark=ObservedSessionTotalReturnLeg("DEMO:BENCHMARK", "provider", PRICE_BENCHMARK,
                                                    dividends_csv=BENCHMARK_DIVIDENDS),
            currency="USD", interval_seconds=60,
        )
        return self.engine.observed_session_total_returns(
            CALENDAR, known_at="2025-06-03T" + known + "Z", **(options | changes),
        )

    def test_observed_provider_returns_reconcile_price_times_on_each_leg(self):
        self.assertEqual(len(self.observed("14:01:29").sessions), 1)
        late = self.observed("14:01:30").sessions[1]
        self.assertIsNone(late.series.current_price_observation)
        self.assertIsNone(late.active_percent)
        self.assertLess(late.benchmark.current_price_observation.observed_at, late.benchmark.closed_at)
        before = self.observed("14:01:40")
        report = before.sessions[1].series.current_price_observation
        self.assertEqual((before.sessions[1].active_percent, report.action, report.observed_at),
                         (250_000, "upsert", before.known_at))
        self.assertEqual(self.observed("14:01:50").sessions[1].active_percent, 1_250_000)
        absent = self.observed("14:02:00").sessions[1]
        self.assertEqual((absent.benchmark.current_price_observation.action, absent.benchmark.status, absent.active_percent),
                         ("withdraw", "missing-close", None))
        self.assertEqual(self.observed("14:02:10").sessions[1].active_percent, 750_000)
        self.assertEqual(self.observed("14:01:40"), before)
        single = self.observed("14:01:40", benchmark=None)
        self.assertEqual(single.sessions[1], before.sessions[1].series)
        mixed = self.observed("14:02:10", series=ObservedSessionTotalReturnLeg("DEMO:TOTAL", "raw", BARS, SPLITS, DIVIDENDS))
        self.assertIsNone(mixed.sessions[1].series.current_price_observation)
        self.assertEqual(mixed.sessions[1].active_percent, -250_000)

    def test_observed_sdk_rejects_tampered_price_observation_and_unknown_source_kind(self):
        with self.assertRaisesRegex(ValueError, "raw or provider"):
            self.observed("14:01:40", series=ObservedSessionTotalReturnLeg("DEMO:TOTAL", "invalid", PRICE_SERIES))
        invoke = self.engine._invoke
        now = int(datetime.fromisoformat("2025-06-03T14:01:40+00:00").timestamp())
        for before, after, message in (
            (b"\tupsert\n", b"\twithdraw\n", "does not match the final session bar"),
            (f"\t{now}\tupsert\n".encode(), f"\t{now + 1}\tupsert\n".encode(), "exceeds the cutoff"),
        ):
            with self.subTest(message=message):
                def corrupt(*arguments):
                    answer = invoke(*arguments)
                    self.assertIn(before, answer)
                    return answer.replace(before, after, 1)
                with patch.object(self.engine, "_invoke", side_effect=corrupt):
                    with self.assertRaisesRegex(ResearchError, message):
                        self.observed("14:01:40")

    def test_benchmark_sdk_returns_both_vintages_and_independent_session_gaps(self):
        cutoff = "2025-06-03T14:01:30Z"
        original = self.comparison(cutoff)
        row = original.sessions[1]
        self.assertEqual((row.series.percent, row.benchmark.percent, row.active_percent),
                         (1_000_000, 750_000, 250_000))
        self.assertEqual(self.comparison("2025-06-04T14:00:15Z").sessions[1].active_percent, 750_000)
        self.assertEqual(self.comparison("2025-06-04T14:01:00Z").sessions[1].active_percent, -250_000)
        rows = self.comparison("2025-06-09T14:02:00Z").sessions
        self.assertEqual((rows[-1].series.percent, rows[-1].benchmark.status, rows[-1].active_percent),
                         (5_000_000, "missing-prior", None))
        self.assertEqual(self.comparison(cutoff), original)

    def test_observed_net_sdk_and_mcp_replay_price_and_withholding_revisions(self):
        common = dict(calendar_csv=CALENDAR, currency="USD", interval_seconds=60)
        series = dict(instrument="DEMO:TOTAL", price_kind="provider", prices_csv=PRICE_SERIES,
                      splits_csv=SPLITS, dividends_csv=NET_DIVIDENDS)
        benchmark = dict(instrument="DEMO:BENCHMARK", price_kind="provider", prices_csv=PRICE_BENCHMARK,
                         dividends_csv=NET_BENCHMARK)
        arrival = "2025-06-03T14:01:40Z"
        withdrawal = "2025-06-03T14:02:00Z"
        gap = "2025-06-04T14:01:00Z"
        recovered = "2025-06-04T14:02:00Z"

        def replay(cutoff, paired=True):
            return self.engine.observed_session_net_total_returns(
                **common, known_at=cutoff, series=ObservedSessionTotalReturnLeg(**series),
                benchmark=ObservedSessionTotalReturnLeg(**benchmark) if paired else None,
            )

        earlier = replay(arrival)
        self.assertEqual((earlier.sessions[1].series.status, earlier.sessions[1].series.current.ticks),
                         ("missing-withholding", 49_000_000))
        self.assertEqual(replay(withdrawal).sessions[1].benchmark.current_price_observation.action, "withdraw")
        self.assertEqual(replay(gap).sessions[1].benchmark.status, "missing-withholding")
        final = replay(recovered)
        self.assertEqual(final.sessions[1].active_percent, 500_000)
        self.assertEqual(replay(recovered, paired=False).sessions[1], final.sessions[1].series)
        self.assertEqual(replay(arrival), earlier)

        def call(request_id, cutoff, offset=0):
            return rpc("tools/call", request_id, {"name": "observed_session_net_total_returns", "arguments":
                       dict(common, series=series, benchmark=benchmark, known_at=cutoff, offset=offset, limit=2)})

        process = subprocess.run(
            [sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(EXECUTABLE)],
            input=wire(rpc("initialize", 0, INITIALIZE), rpc("notifications/initialized"), rpc("tools/list", 1),
                       call(2, arrival), call(3, withdrawal), call(4, recovered), call(5, recovered, 2), call(6, arrival)),
            timeout=15, capture_output=True, check=True,
        )
        self.assertEqual(process.stderr, b"")
        replies = [json.loads(line)["result"] for line in process.stdout.splitlines()]
        tool = next(tool for tool in replies[1]["tools"] if tool["name"] == "observed_session_net_total_returns")
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        pages = [reply["structuredContent"] for reply in replies[2:]]
        for reply, page in zip(replies[2:], pages):
            self.assertEqual(json.loads(reply["content"][0]["text"]), page)
        self.assertEqual(pages[0]["rows"][1]["series"]["status"], "missing-withholding")
        self.assertEqual(pages[1]["rows"][1]["benchmark"]["current_price_observation"]["action"], "withdraw")
        self.assertEqual(pages[2]["rows"][1]["active_percent"], "500000")
        self.assertEqual(pages[2]["next_offset"], 2)
        self.assertEqual(pages[3]["rows"][0]["series"]["prior_price_observation"]["action"], "upsert")
        self.assertEqual(pages[4], pages[0])

    def test_net_benchmark_sdk_and_mcp_keep_two_independent_withholding_histories(self):
        inputs = dict(calendar_csv=CALENDAR, currency="USD", interval_seconds=60)
        series = dict(instrument="DEMO:TOTAL", bars_csv=BARS, splits_csv=SPLITS, dividends_csv=NET_DIVIDENDS)
        benchmark = dict(instrument="DEMO:BENCHMARK", bars_csv=BENCHMARK_BARS, dividends_csv=NET_BENCHMARK)
        first = "2025-06-03T14:01:30Z"
        gap = "2025-06-04T14:01:00Z"
        recovered = "2025-06-04T14:02:00Z"
        latest = "2025-06-09T14:02:00Z"

        def compare(cutoff):
            return self.engine.compare_session_net_total_returns(
                **inputs, known_at=cutoff, series=SessionTotalReturnLeg(**series),
                benchmark=SessionTotalReturnLeg(**benchmark),
            )

        original = compare(first)
        row = original.sessions[1]
        self.assertEqual((row.series.status, row.benchmark.percent, row.active_percent),
                         ("missing-withholding", 600_000, None))
        self.assertEqual(compare(gap).sessions[1].benchmark.status, "missing-withholding")
        self.assertEqual(compare(recovered).sessions[1].active_percent, 0)
        self.assertEqual(compare(latest).sessions[1].active_percent, -1_000_000)
        self.assertEqual(compare(first), original)

        def call(request_id, cutoff, offset=0):
            return rpc("tools/call", request_id, {"name": "compare_session_net_total_returns", "arguments":
                       dict(inputs, series=series, benchmark=benchmark, known_at=cutoff, offset=offset, limit=2)})

        process = subprocess.run(
            [sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(EXECUTABLE)],
            input=wire(rpc("initialize", 0, INITIALIZE), rpc("notifications/initialized"), rpc("tools/list", 1),
                       call(2, first), call(3, gap), call(4, recovered), call(5, latest), call(6, latest, 2), call(7, first)),
            timeout=15, capture_output=True, check=True,
        )
        self.assertEqual(process.stderr, b"")
        replies = [json.loads(line)["result"] for line in process.stdout.splitlines()]
        tool = next(tool for tool in replies[1]["tools"] if tool["name"] == "compare_session_net_total_returns")
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        pages = [reply["structuredContent"] for reply in replies[2:]]
        self.assertEqual(pages[0]["rows"][1]["series"]["status"], "missing-withholding")
        self.assertEqual(pages[1]["rows"][1]["benchmark"]["status"], "missing-withholding")
        self.assertEqual(pages[2]["rows"][1]["active_percent"], "0")
        self.assertEqual(pages[3]["next_offset"], 2)
        self.assertEqual(pages[4]["rows"][1]["series"]["status"], "missing-close")
        self.assertIsNone(pages[4]["rows"][1]["active_percent"])
        self.assertEqual(pages[5], pages[0])

    def test_benchmark_sdk_rejects_inconsistent_native_active_return_and_invalid_sources(self):
        cutoff = "2025-06-03T14:01:30Z"
        with self.assertRaises(ValueError):
            self.comparison(cutoff, benchmark=SessionTotalReturnLeg("DEMO:TOTAL", BARS))
        with self.assertRaises(TypeError):
            self.comparison(cutoff, benchmark={"instrument": "DEMO:BENCHMARK"})
        with self.assertRaisesRegex(ValueError, "8 MiB"):
            self.comparison(cutoff, benchmark=SessionTotalReturnLeg("DEMO:BENCHMARK", "x" * (8 * 1024 * 1024 + 1)))
        invoke = self.engine._invoke
        for old, new, reason in (
            (b"A\t250000\n", b"A\t250002\n", "differs from the leg evidence"),
            (b"A\t\n", b"A\t0\n", "requires both leg returns"),
        ):
            with self.subTest(reason=reason):
                def corrupt(*args):
                    output = invoke(*args)
                    self.assertIn(old, output)
                    return output.replace(old, new, 1)
                with patch.object(self.engine, "_invoke", side_effect=corrupt):
                    with self.assertRaisesRegex(ResearchError, reason):
                        self.comparison(cutoff)

    def test_exact_short_close_and_late_revision_rewind(self):
        initial = self.report("2025-06-03T14:01:29Z")
        self.assertEqual(len(initial.sessions), 1)
        self.assertEqual(initial.sessions[0].index_ticks, 100_000_000)
        cutoff = "2025-06-03T14:01:30Z"
        original = self.report(cutoff)
        row = original.sessions[1]
        self.assertEqual(row.trading_date, date(2025, 6, 3))
        self.assertEqual(row.prior.ticks, 100_000_000)
        self.assertEqual(row.current.ticks, 49_000_000)
        self.assertEqual((row.split_numerator, row.split_denominator), (2, 1))
        self.assertEqual((row.cash_ticks, row.percent, row.index_ticks), (3_000_000, 1_000_000, 101_000_000))
        self.assertEqual(self.report("2025-06-04T14:00:14Z").sessions, original.sessions)
        changed = self.report("2025-06-04T14:00:15Z")
        revised = changed.sessions[1]
        self.assertEqual(revised.dividend_report_at, changed.known_at)
        self.assertEqual((revised.cash_ticks, revised.percent, revised.index_ticks), (3_500_000, 1_500_000, 101_500_000))
        self.assertEqual(self.report(cutoff), original)

    def test_net_returns_match_native_evidence_and_read_only_mcp_pages(self):
        inputs = dict(calendar_csv=CALENDAR, bars_csv=BARS, instrument="DEMO:TOTAL", currency="USD",
                      interval_seconds=60, splits_csv=SPLITS, dividends_csv=NET_DIVIDENDS)
        first = "2025-06-03T14:01:30Z"
        latest = "2025-06-09T14:02:00Z"
        original = self.engine.session_net_total_returns(**inputs, known_at=first)
        final = self.engine.session_net_total_returns(**inputs, known_at=latest)
        row = original.sessions[1]
        self.assertEqual((row.status, row.current.ticks, row.cash_ticks, row.percent, row.index_ticks),
                         ("missing-withholding", 49_000_000, None, None, None))
        row = final.sessions[1]
        self.assertEqual((row.cash_ticks, row.percent, row.index_ticks), (2_500_000, 500_000, 100_500_000))
        self.assertEqual(final.sessions[2].index_ticks, 112_806_122)
        self.assertEqual(self.engine.session_net_total_returns(**inputs, known_at=first), original)

        def call(request_id, cutoff, offset):
            return rpc("tools/call", request_id, {
                "name": "session_net_total_returns",
                "arguments": dict(inputs, known_at=cutoff, offset=offset, limit=2),
            })

        process = subprocess.run(
            [sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(EXECUTABLE)],
            input=wire(rpc("initialize", 0, INITIALIZE), rpc("notifications/initialized"),
                       rpc("tools/list", 1), call(2, first, 0), call(3, latest, 0),
                       call(4, latest, 2), call(5, first, 0)),
            timeout=15, capture_output=True, check=True,
        )
        self.assertEqual(process.stderr, b"")
        replies = [json.loads(line)["result"] for line in process.stdout.splitlines()]
        tool = next(tool for tool in replies[1]["tools"] if tool["name"] == "session_net_total_returns")
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        pages = [reply["structuredContent"] for reply in replies[2:]]
        for reply, page in zip(replies[2:], pages):
            self.assertEqual(json.loads(reply["content"][0]["text"]), page)
        self.assertEqual(pages[0]["rows"][1]["status"], "missing-withholding")
        self.assertIsNone(pages[0]["rows"][1]["cash_ticks"])
        self.assertEqual(pages[1]["next_offset"], 2)
        self.assertEqual(pages[1]["rows"][1]["cash_ticks"], "2500000")
        self.assertEqual(pages[2]["rows"][0]["index_ticks"], "112806122")
        self.assertEqual(pages[2]["rows"][1]["status"], "missing-close")
        self.assertEqual(pages[3], pages[0])

    def test_gap_currency_and_price_only_mode(self):
        cutoff = "2025-06-09T14:02:00Z"
        rows = self.report(cutoff).sessions
        self.assertEqual(rows[2].index_ticks, 113_928_571)
        self.assertEqual([row.status for row in rows[3:]], ["missing-close", "missing-prior", "complete"])
        self.assertEqual((rows[-1].percent, rows[-1].index_ticks), (5_000_000, None))
        foreign = self.report(cutoff, currency="EUR").sessions
        self.assertEqual(foreign[1].status, "currency-mismatch")
        self.assertIsNone(foreign[1].cash_ticks)
        self.assertIsNone(foreign[2].index_ticks)
        price_only = self.report(cutoff, splits_csv=None, dividends_csv=None).sessions
        self.assertEqual((price_only[1].percent, price_only[1].index_ticks), (-51_000_000, 49_000_000))

    def test_sdk_validates_inputs_and_rejects_inconsistent_native_evidence(self):
        for change in ({"interval_seconds": False}, {"instrument": "demo:TOTAL"}, {"currency": "usd"}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.report("2025-06-03T14:01:30Z", **change)
        with self.assertRaises(TypeError):
            self.report("2025-06-03T14:01:30Z", splits_csv=123)
        with self.assertRaises(ValueError):
            self.report("2025-02-29T14:01:30Z")
        invoke = self.engine._invoke
        for old, new, reason in (
            (b"\t2\t1\t1\t1\t", b"\t2\t2\t1\t1\t", "Invalid split factor"),
            (b"\t5000000\t\tcomplete\n", b"\t5000000\t105000000\tcomplete\n", "Invalid linked total-return index"),
            (b"\t5000000\t\tcomplete\n", b"\t5000000\t\tmissing-prior\n", "status does not match"),
        ):
            with self.subTest(reason=reason):
                def corrupt(*args):
                    original = invoke(*args)
                    self.assertIn(old, original)
                    return original.replace(old, new, 1)

                with patch.object(self.engine, "_invoke", side_effect=corrupt):
                    with self.assertRaisesRegex(ResearchError, reason):
                        self.report("2025-06-09T14:02:00Z")
