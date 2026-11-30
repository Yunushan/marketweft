import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import ResearchEngine, ResearchError, ReturnDistributionBin


ROOT = Path(__file__).resolve().parents[3]
SOURCE = (ROOT / "crates/core/tests/fixtures/synthetic-return-distribution.csv").read_text(encoding="utf-8")
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
EARLY = "2025-06-05T14:04:00Z"
LATE = "2025-06-05T14:12:00Z"


class ReturnDistributionTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def test_reproduces_early_late_empty_and_rewound_bins(self):
        early = self.engine.return_distribution(SOURCE, known_through=EARLY)
        self.assertEqual((early.known_through, early.width_basis_points, early.pairs, early.unavailable,
                          early.unchanged), (1749132240, 100, 4, 0, 1))
        self.assertEqual(early.bins[-1], ReturnDistributionBin(1_000_000, 2_000_000, 2, 1749132180, 1749132240))
        late = self.engine.return_distribution(SOURCE, known_through=LATE)
        self.assertEqual((late.pairs, late.unavailable, late.unchanged), (8, 2, 1))
        self.assertEqual([(row.lower, row.count) for row in late.bins],
                         [(-4_000_000, 1), (-1_000_000, 2), (0, 2), (1_000_000, 2), (2_000_000, 1)])
        finer = self.engine.return_distribution(SOURCE, known_through=LATE, width_basis_points=25)
        self.assertEqual(next(row.count for row in finer.bins if row.lower == -250_000), 1)
        self.assertEqual(self.engine.return_distribution(SOURCE, known_through=EARLY), early)
        empty = self.engine.return_distribution(SOURCE, known_through="1970-01-01T00:00:00Z")
        self.assertEqual((empty.pairs, empty.unavailable, empty.unchanged, empty.bins), (0, 0, 0, ()))

    def test_preserves_exact_bins_wider_than_signed_64_bit(self):
        history = (
            "time,open,high,low,close,volume\n"
            "1970-01-01T00:00:01Z,0.000001,0.000001,0.000001,0.000001,1\n"
            "1970-01-01T00:00:02Z,2000000000,2000000000,2000000000,2000000000,1\n"
            "1970-01-01T00:00:03Z,1999999999.999999,1999999999.999999,1999999999.999999,1999999999.999999,1\n"
        )
        report = self.engine.return_distribution(history, known_through=EARLY, width_basis_points=1)
        self.assertEqual(report.bins[0], ReturnDistributionBin(-10_000, 0, 1, 3, 3))
        self.assertEqual(report.bins[1].lower, 199_999_999_999_999_900_000_000)
        self.assertGreater(report.bins[1].upper, 2 ** 63)
        self.assertEqual(report.unchanged, 0)

    def test_rejects_invalid_arguments_and_inconsistent_native_evidence(self):
        for cutoff, width in [(EARLY, True), (EARLY, 10_001), ("2025-02-29T14:05:00Z", 100)]:
            with self.assertRaises(ValueError):
                self.engine.return_distribution(SOURCE, known_through=cutoff, width_basis_points=width)
        valid = (b"marketweft-return-distribution\t1\t1\nQ\t1749132240\t100\nH\t1\t0\t1\n"
                 b"B\t0\t1000000\t1\t1749132120\t1749132120\n")
        with patch.object(self.engine, "_invoke", return_value=valid):
            self.assertEqual(self.engine.return_distribution(SOURCE, known_through=EARLY).unchanged, 1)
        for bad, error in [
            (valid.replace(b"1749132240", b"1749132241"), "settings differ"),
            (valid.replace(b"H\t1\t0\t1", b"H\t2\t0\t1"), "do not reconcile"),
            (valid.replace(b"H\t1\t0\t1", b"H\t1\t100000\t1"), "coverage"),
            (valid.replace(b"1000000", b"1000001"), "bin evidence"),
            (valid.replace(b"1749132120", b"1749132241"), "bin evidence"),
            (valid.replace(b"B\t0\t1000000", b"B\t-1000000\t0"), "do not reconcile"),
        ]:
            with patch.object(self.engine, "_invoke", return_value=bad):
                with self.assertRaisesRegex(ResearchError, error):
                    self.engine.return_distribution(SOURCE, known_through=EARLY)
