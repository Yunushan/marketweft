from datetime import date
import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import ResearchEngine, ResearchError, SessionWeekdayDistribution


ROOT = Path(__file__).resolve().parents[3]
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
FIXTURES = ROOT / "crates/core/tests/fixtures"
CALENDAR = (FIXTURES / "synthetic-weekday-sessions.csv").read_text(encoding="utf-8")
BARS = (FIXTURES / "synthetic-weekday-bars.csv").read_text(encoding="utf-8")


class SessionWeekdayReturnsTests(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def report(self, cutoff, *, bars=BARS, interval=60):
        return self.engine.session_weekday_returns(CALENDAR, bars, interval_seconds=interval, known_at=cutoff)

    def test_cuts_off_and_rewinds_to_exact_shortened_close(self):
        cutoff = "2025-03-10T13:31:29Z"
        initial = self.report(cutoff)
        self.assertEqual(len(initial.sessions), 1)
        self.assertEqual((initial.weekdays[0].observed, initial.weekdays[0].pending), (0, 3))
        self.assertIsNone(initial.sessions[0].prior)
        self.assertEqual(initial.sessions[0].current.ticks, 100_000_000)
        closed = self.report("2025-03-10T13:31:30Z")
        monday = closed.sessions[-1]
        self.assertEqual((monday.trading_date, monday.weekday, monday.early_close), (date(2025, 3, 10), 1, True))
        self.assertEqual(monday.prior, initial.sessions[0].current)
        self.assertEqual((monday.current.at, monday.current.ticks), (closed.known_at, 130_000_000))
        self.assertEqual(monday.percent, 30_000_000)
        self.assertEqual(self.report(cutoff), initial)

    def test_missing_closes_and_local_weekday_distribution(self):
        report = self.report("2025-03-23T23:56:30Z")
        self.assertEqual([point.percent for point in report.sessions], [
            None, 30_000_000, None, None, -10_000_000, 0, 25_000_000,
        ])
        self.assertIsNone(report.sessions[2].current)
        self.assertIsNone(report.sessions[3].prior)
        self.assertEqual(report.sessions[3].current.ticks, 120_000_000)
        sunday_utc = report.sessions[-1]
        self.assertEqual((sunday_utc.trading_date, sunday_utc.weekday), (date(2025, 3, 24), 1))
        monday = report.weekdays[0]
        self.assertEqual((monday.observed, monday.positive, monday.negative, monday.unchanged), (3, 2, 0, 1))
        self.assertEqual(monday.distribution, SessionWeekdayDistribution(0, 12_500_000, 25_000_000, 27_500_000, 30_000_000))
        self.assertEqual(tuple(day.weekday for day in report.weekdays), tuple(range(1, 8)))
        self.assertIsNone(report.weekdays[6].distribution)

    def test_input_and_native_evidence_validation(self):
        cutoff = "2025-03-10T13:31:30Z"
        with self.assertRaises(ValueError):
            self.report("2025-02-29T00:00:00Z")
        with self.assertRaises(ValueError):
            self.report(cutoff, interval=False)
        request = self.engine._invoke
        with patch.object(self.engine, "_invoke", side_effect=lambda *args: request(*args).replace(
            b"\t130000000\t30000000\n", b"\t130000000\t30000001\n",
        )):
            with self.assertRaisesRegex(ResearchError, "does not reconcile with its closes"):
                self.report(cutoff)
        for old, new, explanation in (
            (b"\nW\t1\t1\t0\t2\t1", b"\nW\t1\t1\t0\t2\t0", "counts do not reconcile"),
            (b"\t130000000\t30000000\n", b"\t\t30000000\n", "Invalid integer"),
            (b"\t1\t2\n", b"\t2\t2\n", "Invalid research response"),
        ):
            with self.subTest(explanation=explanation):
                with patch.object(self.engine, "_invoke", side_effect=lambda *args: (
                    request(*args).replace(old, new, 1)
                )):
                    with self.assertRaisesRegex(ResearchError, explanation):
                        self.report(cutoff)
