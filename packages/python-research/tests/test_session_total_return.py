from datetime import date
import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import ResearchEngine, ResearchError


ROOT = Path(__file__).resolve().parents[3]
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
FIXTURES = ROOT / "crates/core/tests/fixtures"
CALENDAR, BARS, SPLITS, DIVIDENDS = (
    (FIXTURES / f"synthetic-total-return-{kind}.csv").read_text(encoding="utf-8")
    for kind in ("sessions", "bars", "splits", "dividends")
)


class SessionTotalReturnTests(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def report(self, cutoff, **changes):
        options = dict(instrument="DEMO:TOTAL", currency="USD", interval_seconds=60,
                       splits_csv=SPLITS, dividends_csv=DIVIDENDS)
        return self.engine.session_total_returns(CALENDAR, BARS, known_at=cutoff, **(options | changes))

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
