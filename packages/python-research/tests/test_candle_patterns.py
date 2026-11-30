from datetime import datetime
import os
from pathlib import Path
import unittest
from unittest.mock import patch

from marketweft_research import CandlePatternHit, ResearchEngine, ResearchError


ROOT = Path(__file__).resolve().parents[3]
FIXTURES = ROOT / "crates/core/tests/fixtures"
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
EXECUTABLE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))
EARLY = "2025-06-12T14:03:39Z"
LATE = "2025-06-12T14:03:40Z"


def fixture(name):
    return (FIXTURES / ("synthetic-" + name + ".csv")).read_text(encoding="utf-8")


def second(time):
    return int(datetime.fromisoformat(time.replace("Z", "+00:00")).timestamp())


class CandlePatternTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(EXECUTABLE)

    def long_shadows(self, known_at=LATE):
        return self.engine.replay_candle_patterns(
            fixture("long-shadow-sessions"), fixture("long-shadow-patterns"),
            interval_seconds=60, known_at=known_at, selection="long-shadow",
        )

    def test_replays_exact_shortened_close_context_and_rewind(self):
        early = self.long_shadows(EARLY)
        self.assertEqual([hit.kind for hit in early.hits], ["hammer", "hanging-man", "inverted-hammer"])
        late = self.long_shadows()
        self.assertEqual((late.selection, late.interval_seconds, late.known_at), ("long-shadow", 60, second(LATE)))
        self.assertEqual(late.hits[:3], early.hits)
        self.assertEqual(late.hits[-1], CandlePatternHit(
            "shooting-star", 15, 12, second("2025-06-12T14:03:00Z"), second("2025-06-12T14:00:00Z"), second(LATE),
        ))
        self.assertEqual(self.long_shadows(EARLY), early)
        self.assertEqual(self.long_shadows("1970-01-01T00:00:00Z").hits, ())

    def test_exposes_classic_and_range_families_independently(self):
        calendar = fixture("candle-pattern-sessions")
        classic = self.engine.replay_candle_patterns(
            calendar, fixture("candle-patterns"), interval_seconds=60, known_at="2026-01-12T14:06:00Z",
        )
        self.assertEqual(classic.selection, "classic")
        self.assertIn("doji", {hit.kind for hit in classic.hits})
        range_report = self.engine.replay_candle_patterns(
            calendar, fixture("inside-outside"), interval_seconds=60, known_at="2026-01-12T14:04:00Z", selection="range",
        )
        self.assertEqual([hit.kind for hit in range_report.hits], ["inside-bar", "outside-bar"])
        self.assertEqual([hit.bar_index - hit.context_start_index for hit in range_report.hits], [1, 1])

    def test_rejects_inconsistent_native_evidence_and_invalid_arguments(self):
        opened = second("2025-06-12T14:03:00Z")
        context = second("2025-06-12T14:00:00Z")
        known = second(LATE)
        payload = (
            f"marketweft-candle-patterns\t1\t1\nQ\tlong-shadow\t60\t{known}\n"
            f"C\tshooting-star\t15\t12\t{opened}\t{context}\t{known}\n"
        )
        with patch.object(self.engine, "_invoke", return_value=payload.encode("ascii")):
            self.assertEqual(len(self.long_shadows().hits), 1)
        for bad, expected in [
            (payload.replace("\t15\t12", "\t15\t13"), "evidence"),
            (payload.replace(f"\t{context}\t", f"\t{context + 1}\t"), "evidence"),
            (payload.replace("shooting-star", "doji"), "match"),
            (payload.replace("\t60\t", "\t61\t"), "settings"),
            (payload.replace(f"\t{known}\n", f"\t{known + 1}\n"), "settings"),
        ]:
            with patch.object(self.engine, "_invoke", return_value=bad.encode("ascii")):
                with self.assertRaisesRegex(ResearchError, expected):
                    self.long_shadows()
        with self.assertRaisesRegex(ValueError, "valid UTC"):
            self.long_shadows("2025-02-29T14:04:00Z")
