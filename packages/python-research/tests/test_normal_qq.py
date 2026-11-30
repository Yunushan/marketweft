import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import NormalQqPoint, ResearchEngine, ResearchError

ROOT = Path(__file__).resolve().parents[3]
SOURCE = (ROOT / "crates/core/tests/fixtures/synthetic-return-distribution.csv").read_text(encoding="utf-8")
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
EARLY = "2025-06-05T14:04:00Z"
LATE = "2025-06-05T14:12:00Z"


class NormalQqTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def test_replays_early_late_empty_and_rewound_evidence(self):
        early = self.engine.normal_qq(SOURCE, known_through=EARLY)
        self.assertEqual((early.known_through, len(early.points), early.unavailable, early.unchanged),
                         (1749132240, 4, 0, 1))
        self.assertEqual([row.quantile for row in early.points], [-998149, -291191, 291191, 998149])
        late = self.engine.normal_qq(SOURCE, known_through=LATE)
        self.assertEqual((len(late.points), late.unavailable, late.unchanged), (8, 2, 1))
        self.assertEqual(late.points[0], NormalQqPoint(-1385198, -3921569, 1749132360, 102000000,
                                                       1749132540, 98000000))
        self.assertEqual(self.engine.normal_qq(SOURCE, known_through=EARLY), early)
        empty = self.engine.normal_qq(SOURCE, known_through="1970-01-01T00:00:00Z")
        self.assertEqual((empty.points, empty.unavailable, empty.unchanged), ((), 0, 0))

    def test_preserves_wide_evidence_and_order_before_rounding(self):
        history = (
            "time,open,high,low,close,volume\n"
            "1970-01-01T00:00:01Z,0.000001,0.000001,0.000001,0.000001,1\n"
            "1970-01-01T00:00:02Z,2000000000,2000000000,2000000000,2000000000,1\n"
            "1970-01-01T00:00:03Z,1999999999.999999,1999999999.999999,1999999999.999999,1999999999.999999,1\n"
        )
        report = self.engine.normal_qq(history, known_through=EARLY)
        self.assertEqual([(point.quantile, point.at) for point in report.points], [(-544952, 3), (544952, 2)])
        self.assertEqual([point.percent for point in report.points], [0, 199_999_999_999_999_900_000_000])
        self.assertEqual(report.unchanged, 0)

    def test_rejects_invalid_cutoffs_and_inconsistent_native_evidence(self):
        for cutoff in ["2025-02-29T14:05:00Z", "2025-06-05", "2025-06-05T14:05:00+00:00"]:
            with self.assertRaises(ValueError):
                self.engine.normal_qq(SOURCE, known_through=cutoff)
        header = b"marketweft-normal-qq\t1\t2\nQ\t1749132240\nH\t0\t1\n"
        first = b"P\t-544952\t-1000000\t1749132000\t100000000\t1749132060\t99000000\n"
        last = b"P\t544952\t0\t1749132060\t99000000\t1749132120\t99000000\n"
        valid = header + first + last
        with patch.object(self.engine, "_invoke", return_value=valid):
            self.assertEqual(self.engine.normal_qq(SOURCE, known_through=EARLY).unchanged, 1)
        for bad, error in [
            (valid.replace(b"1749132240", b"1749132241"), "cutoff differs"),
            (valid.replace(b"H\t0\t1", b"H\t100000\t1"), "coverage"),
            (valid.replace(b"H\t0\t1", b"H\t0\t0"), "do not reconcile"),
            (header + last + first, "rank order"),
            (header + first + last.replace(b"544952", b"544951"), "do not reconcile"),
            (header + first + last.replace(b"1749132120", b"1749132241"), "UTC evidence"),
        ]:
            with patch.object(self.engine, "_invoke", return_value=bad):
                with self.assertRaisesRegex(ResearchError, error):
                    self.engine.normal_qq(SOURCE, known_through=EARLY)
