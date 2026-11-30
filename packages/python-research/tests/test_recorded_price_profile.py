import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import RecordedProfileArea, RecordedProfileLevel, ResearchEngine, ResearchError


ROOT = Path(__file__).resolve().parents[3]
SOURCE = (ROOT / "crates/core/tests/fixtures/synthetic-footprint.csv").read_text(encoding="utf-8")
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))


class RecordedPriceProfileTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def at(self, known="1970-01-01T00:01:00Z", source=SOURCE, **overrides):
        query = dict(from_at="1969-12-31T23:59:59Z", through_at="1970-01-01T00:01:00Z",
                     known_at=known, bracket_seconds=60, price_width="0.5")
        return self.engine.recorded_price_profile("NASDAQ:NVDA", source, **(query | overrides))

    def test_profiles_reconcile_the_exact_price_bins_and_rewind(self):
        empty = self.at("1969-12-31T23:59:59Z")
        self.assertEqual((empty.observed_brackets, empty.levels, empty.volume, empty.time_opportunities),
                         (0, (), None, None))
        early = self.at()
        self.assertEqual((early.instrument, early.from_at, early.through_at, early.known_at,
                          early.bracket_seconds, early.price_width_ticks, early.value_area_basis_points),
                         ("NASDAQ:NVDA", -1, 60, 60, 60, 500_000, 7_000))
        self.assertEqual(early.observed_brackets, 3)
        self.assertEqual(early.levels[0], RecordedProfileLevel(-500_000, 0, 1_250_000, 250_000, 0, 2, 2))
        self.assertEqual(early.levels[1].unknown, 3_000_000)
        self.assertEqual(early.volume, RecordedProfileArea(100_500_000, 101_000_000, 100_500_000, 101_500_000,
                                                          5_000_000, 6_500_000))
        self.assertEqual(early.time_opportunities, RecordedProfileArea(-500_000, 0, -500_000, 101_000_000, 3, 4))
        late = self.at("1970-01-01T00:01:01Z")
        self.assertEqual((late.volume.covered, late.volume.total, late.levels[0].trades),
                         (13_000_001, 16_600_001, 3))
        self.assertEqual(late.time_opportunities, early.time_opportunities)
        self.assertEqual(self.at("1970-01-01T00:01:05Z").levels, late.levels)
        self.assertEqual(self.at(), early)

    def test_accepts_exact_volume_above_unsigned_64_bit(self):
        header = "instrument,executed_at,observed_at,sequence,price,size,aggressor"
        rows = (f"NASDAQ:NVDA,0,0,{index},-0.5,2000000000,buy" for index in range(1, 10_001))
        result = self.at(source="\n".join((header, *rows)))
        self.assertGreater(result.volume.total, 2 ** 64)
        self.assertEqual(result.volume.total, 20_000_000_000_000_000_000)
        self.assertEqual((result.observed_brackets, result.time_opportunities.total), (1, 1))

    def test_rejects_invalid_inputs_and_inconsistent_native_evidence(self):
        for options, error in [
            ({"bracket_seconds": True}, "bracket"),
            ({"price_width": "0.0000001"}, "decimal"),
            ({"price_width": "0"}, "supported range"),
            ({"value_area_basis_points": 10_001}, "basis points"),
            ({"from_at": "1970-02-29T00:00:00Z"}, "valid UTC"),
            ({"from_at": "1970-01-01T00:01:02Z"}, "ordered"),
        ]:
            with self.assertRaisesRegex(ValueError, error):
                self.at(**options)
        valid = (
            b"marketweft-recorded-price-profile\t1\t1\nQ\tNASDAQ:NVDA\t-1\t60\t60\t60\t500000\nH\t2\t7000\n"
            b"V\t-500000\t0\t-500000\t0\t1500000\t1500000\nT\t-500000\t0\t-500000\t0\t2\t2\n"
            b"L\t-500000\t0\t1250000\t250000\t0\t2\t2\n"
        )
        with patch.object(self.engine, "_invoke", return_value=valid):
            self.assertEqual(self.at().volume.total, 1_500_000)
        for corrupted, error in [
            (valid.replace(b"NASDAQ:NVDA", b"NASDAQ:MSFT"), "settings differ"),
            (valid.replace(b"\t1500000\t1500000\n", b"\t1\t1\n"), "area does not reconcile"),
            (valid.replace(b"\t250000\t0\t2\t2", b"\t250000\t0\t2\t3"), "bin evidence"),
            (valid[:valid.index(b"T\t-")], "bin count"),
        ]:
            with patch.object(self.engine, "_invoke", return_value=corrupted):
                with self.assertRaisesRegex(ResearchError, error):
                    self.at()
