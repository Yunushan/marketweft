import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import RecordedTradeMarkoutsSnapshot, ResearchEngine, ResearchError


ROOT = Path(__file__).resolve().parents[3]
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
FIXTURES = ROOT / "crates/core/tests/fixtures"
TRADES = (FIXTURES / "synthetic-trade-markouts.csv").read_text(encoding="utf-8")
DEPTH = (FIXTURES / "synthetic-trade-markout-depth.csv").read_text(encoding="utf-8")


class RecordedTradeMarkoutsTests(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def report(self, known, **settings):
        query = dict(from_at="2025-06-02T13:59:57Z", through_at="2025-06-02T14:00:15Z",
                     known_at=known, horizon_seconds=2, max_quote_age_seconds=4)
        query.update(settings)
        return self.engine.recorded_trade_markouts("NASDAQ:NVDA", TRADES, DEPTH, **query)

    def test_reconciles_exact_states_half_ticks_and_cutoffs(self):
        early = self.report("2025-06-02T14:00:02Z")
        self.assertEqual(early.rows[1].status, "pending")
        self.assertIsNone(early.rows[1].horizon_quote)
        before = self.report("2025-06-02T14:00:04Z")
        self.assertIsInstance(before, RecordedTradeMarkoutsSnapshot)
        self.assertEqual([row.markout_half_ticks for row in before.rows], [None, 2_000_001, 1, None])
        late = self.report("2025-06-02T14:00:06Z")
        self.assertEqual(late.rows[2], before.rows[2])
        self.assertEqual(late.rows[3].markout_half_ticks, 0)
        self.assertEqual(late.rows[3].horizon_quote.sequence, 102)
        self.assertEqual(late.rows[3].horizon_quote.event_at, 1748872804)
        self.assertEqual(late.rows[3].horizon_quote.observed_at, 1748872806)
        self.assertEqual(late.rows[5].sequence, 9_007_199_254_740_998)
        self.assertEqual(late.rows[5].markout_half_ticks, -3_000_001)
        self.assertEqual(late.rows[5].classification_quote.sequence, 100)
        self.assertEqual(late.rows[5].horizon_quote.ask.price_ticks, 102_000_001)
        self.assertEqual(self.report("2025-06-02T14:00:04Z"), before)
        self.assertEqual(self.report("2025-06-02T13:59:56Z").rows, ())
        full = self.report("2025-06-02T14:00:17Z")
        self.assertEqual([row.status for row in full.rows], [
            "no-depth", "available", "available", "available", "unsynchronized-depth", "available",
            "locked-quote", "unknown-side", "available", "available", "stale-quote", "incomplete-quote",
        ])
        self.assertEqual((full.rows[4].horizon_quote.expected_sequence, full.rows[4].horizon_quote.failed_sequence),
                         (103, 104))

    def test_rejects_bad_requests_and_contradictory_native_evidence(self):
        cutoff = "2025-06-02T14:00:06Z"
        with self.assertRaises(ValueError):
            self.report(cutoff, horizon_seconds=True)
        with self.assertRaises(ValueError):
            self.report("2025-02-29T14:00:06Z")
        with self.assertRaises(ValueError):
            self.report(cutoff, from_at="2025-06-03T00:00:00Z")
        invoke = self.engine._invoke

        def corrupt(request, *arguments):
            output = invoke(request, *arguments)
            return output.replace(b"\tavailable\t-3000001\n", b"\tavailable\t-3000000\n")

        with patch.object(self.engine, "_invoke", side_effect=corrupt):
            with self.assertRaisesRegex(ResearchError, "does not reconcile with its horizon quote"):
                self.report(cutoff)

        def future_quote(request, *arguments):
            output = invoke(request, *arguments)
            return output.replace(b"H\t101\t1748872803\t1748872803\t", b"H\t101\t1748872803\t1748872805\t", 1)

        with patch.object(self.engine, "_invoke", side_effect=future_quote):
            with self.assertRaisesRegex(ResearchError, "outside its observation cutoff"):
                self.report(cutoff)
