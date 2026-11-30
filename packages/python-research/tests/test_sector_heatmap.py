import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import MarketBreadth, ResearchEngine, ResearchError


ROOT = Path(__file__).resolve().parents[3]
FIXTURES = ROOT / "crates/core/tests/fixtures"
MEMBERSHIP, PRICES, SECTORS = ((FIXTURES / filename).read_text(encoding="utf-8") for filename in (
    "synthetic-universe.csv", "synthetic-universe-prices.csv", "synthetic-universe-sectors.csv",
))
DEFAULT_BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / DEFAULT_BINARY))


def utc(time: str) -> str:
    return f"2025-06-02T{time}Z"


class SectorHeatmapTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def query(self, effective, known, prices=PRICES, sectors=SECTORS):
        return self.engine.sector_heatmap(MEMBERSHIP, prices, sectors, baseline_at=utc("14:00:00"),
                                          effective_at=utc(effective), known_at=utc(known))

    def compare(self, before, after):
        return self.engine.compare_sector_heatmaps(
            MEMBERSHIP, PRICES, SECTORS, baseline_at=utc("14:00:00"),
            before_effective_at=utc(before[0]), before_known_at=utc(before[1]),
            after_effective_at=utc(after[0]), after_known_at=utc(after[1]),
        )

    def test_sector_heatmap_and_comparison_reconcile_late_closes_and_classification(self):
        before_times = ("14:10:00", "14:10:00")
        after_times = ("14:10:00", "14:16:00")
        first = self.query(*before_times)
        self.assertEqual((first.universe, first.covered_weight, first.known_weight, first.contribution),
                         ("DEMO-BASKET", 600_000, 1_000_000, 12_000))
        self.assertEqual(first.breadth, MarketBreadth(1, 0, 0, 1, 1))
        financials = next(group for group in first.groups if group.sector == "Financials")
        self.assertEqual(financials.breadth, MarketBreadth(0, 0, 0, 1, None))
        self.assertIsNone(financials.listings[0].rank)
        late = self.query("14:10:00", "14:12:00")
        self.assertEqual(late.groups[1].breadth, MarketBreadth(1, 0, 0, 0, 1))
        revised = self.query(*after_times)
        self.assertEqual(revised.breadth, MarketBreadth(2, 0, 0, 0, 2))
        self.assertEqual([group.sector for group in revised.groups], ["Technology"])
        self.assertEqual(revised.groups[0].weighted_return, 16_000)
        self.assertEqual(revised.groups[0].listings[1].return_units, 10_000)
        comparison = self.compare(before_times, after_times)
        self.assertEqual((comparison.before, comparison.after), (first, revised))
        self.assertEqual(self.query(*before_times), first)
        removed = self.compare(("14:20:00", "14:25:00"), ("14:35:00", "14:35:00"))
        self.assertEqual(removed.before.breadth, MarketBreadth(1, 0, 0, 0, 1))
        self.assertEqual(removed.after.breadth, MarketBreadth(0, 0, 0, 0, None))
        self.assertEqual(removed.after.groups, ())

    def test_one_tick_declines_count_with_zero_reported_weight(self):
        price = "DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:13:00Z,49.999999"
        revised = PRICES.rstrip() + "\n" + price + "\n"
        sectors = SECTORS.replace("Financials,0.4", "Financials,0")
        report = self.query("14:10:00", "14:13:00", revised, sectors)
        self.assertEqual(report.breadth, MarketBreadth(1, 1, 0, 0, 0))
        group = next(group for group in report.groups if group.sector == "Financials")
        self.assertEqual(group.breadth, MarketBreadth(0, 1, 0, 0, -1))
        self.assertEqual((group.known_weight, group.covered_weight, group.listings[0].return_units), (0, 0, 0))

    def test_rejects_response_with_inconsistent_coverage_or_missing_separator(self):
        contradictory = b"marketweft-sector-heatmap\t1\tDEMO-BASKET\nH\t0\t0\t\t1\t0\t0\t0\t1\n"
        with patch.object(self.engine, "_invoke", return_value=contradictory):
            with self.assertRaisesRegex(ResearchError, "do not reconcile"):
                self.query("14:10:00", "14:10:00")
        no_separator = b"marketweft-sector-comparison\t1\tDEMO-BASKET\nH\t0\t0\t\t0\t0\t0\t0\t\n"
        with patch.object(self.engine, "_invoke", return_value=no_separator):
            with self.assertRaisesRegex(ResearchError, "snapshot boundary"):
                self.compare(("14:10:00", "14:10:00"), ("14:10:00", "14:16:00"))
