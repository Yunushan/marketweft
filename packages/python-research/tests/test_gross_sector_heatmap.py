import json
import subprocess
import sys
import unittest
from unittest.mock import patch

from marketweft_research import ResearchEngine, ResearchError
from marketweft_research import mcp
from test_universe_total_return import ENGINE, INPUTS, fixture, seconds, utc

SECTOR_INPUTS = {**INPUTS, "sectors_csv": fixture("universe-sectors")}


def native_output() -> bytes:
    parts = [SECTOR_INPUTS[key + "_csv"].encode()
             for key in ("sectors", "membership", "prices", "calendar", "splits", "dividends")]
    header = "\t".join(("marketweft-sector-total-return", "1", *(str(len(part)) for part in parts),
                        INPUTS["baseline_at"], INPUTS["effective_at"], INPUTS["known_at"], "USD"))
    return subprocess.run([str(ENGINE), "sector-total-return"], input=header.encode() + b"\n" + b"".join(parts),
                          capture_output=True, check=True, timeout=15).stdout


class GrossSectorHeatmapTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(ENGINE)

    def screen(self, effective="14:10:00", known="14:12:00", **extra):
        return self.engine.sector_total_return_heatmap(
            **{**SECTOR_INPUTS, "effective_at": utc(effective), "known_at": utc(known), **extra})

    def test_native_and_python_replay_coverage_and_sectors_with_full_ranks(self):
        before = self.screen("14:05:00", "14:05:00")
        self.assertEqual((before.known_weight, before.covered_weight, before.contribution), (600000, 600000, 1000000))
        pending = self.screen(known="14:11:59")
        self.assertEqual((pending.covered_weight, pending.contribution), (600000, 1200000))
        self.assertEqual(pending.groups[1].listings[0].ranking.status, "missing-target")
        original = self.screen()
        self.assertEqual((original.universe, original.currency, original.known_at), ("DEMO-BASKET", "USD", seconds("14:12:00")))
        self.assertEqual(original.contribution, 6400000)
        self.assertEqual([(group.sector, group.weighted_return, group.contribution) for group in original.groups],
                         [("Technology", 2000000, 1200000), ("Financials", 13000000, 5200000)])
        beta, = original.groups[1].listings
        self.assertEqual((beta.weight, beta.classification_observed_at), (400000, seconds("14:09:00")))
        ungrouped = self.engine.screen_universe_total_return(**INPUTS)
        self.assertEqual(beta.ranking, ungrouped.rows[0])
        tie, = self.screen(known="14:16:00").groups
        self.assertEqual((tie.sector, tie.weighted_return), ("Technology", 2000000))
        self.assertEqual([row.ranking.rank for row in tie.listings], [1, 1])
        dividend, = self.screen(known="14:18:00").groups
        self.assertEqual(dividend.weighted_return, 2800000)
        self.assertEqual(dividend.listings[0].ranking.window.dividend_report_at, seconds("14:18:00"))
        self.assertEqual(self.screen("14:20:00", "14:24:59").contribution, 6883168)
        removed = self.screen("14:20:00", "14:25:00")
        self.assertEqual((removed.known_weight, removed.covered_weight, removed.contribution), (400000, 400000, 11207921))
        gap = self.screen("14:30:00", "14:34:59")
        self.assertEqual((gap.covered_weight, gap.contribution, gap.breadth.missing), (0, None, 1))
        self.assertEqual(gap.groups[0].listings[0].ranking.missing_close_at, seconds("14:25:00"))
        self.assertEqual(self.screen("14:30:00", "14:35:00").groups, ())
        reused, = self.screen("14:45:00", "14:45:00").groups
        self.assertIsNone(reused.sector)
        self.assertEqual(reused.listings[0].ranking.listing_id, "BETA-002")
        self.assertEqual(self.screen(), original)
        self.assertIn(b"H\t1000000\t1000000\t6400000\t2\t0\t0\t0\t2\n", native_output())

    def test_comparison_reverses_full_ranked_snapshots_and_rejects_a_corrupt_leg(self):
        inputs = {key: value for key, value in SECTOR_INPUTS.items() if key not in ("effective_at", "known_at")}

        def compare(effective, known, later, observed):
            return self.engine.compare_sector_total_return_heatmaps(
                **inputs, before_effective_at=utc(effective), before_known_at=utc(known),
                after_effective_at=utc(later), after_known_at=utc(observed),
            )

        original = ("14:10:00", "14:12:00")
        revised = ("14:10:00", "14:18:00")
        report = compare(*original, *revised)
        self.assertEqual((report.before, report.after), (self.screen(*original), self.screen(*revised)))
        self.assertEqual(compare(*revised, *original).after, report.before)
        missing = compare("14:30:00", "14:34:59", "14:30:00", "14:35:00")
        self.assertEqual(missing.before.groups[0].listings[0].ranking.status, "missing-interior")
        self.assertEqual(missing.after.groups, ())

        with patch.object(self.engine, "_invoke", wraps=self.engine._invoke) as invoke:
            compare(*original, *revised)
            arguments = invoke.call_args.args
        output = self.engine._invoke(*arguments)
        for broken in (
            output.replace(b"\n\n", b"\n", 1),
            output.replace(b"\t2800000\t", b"\t2800001\t", 1),
            output.replace(str(seconds("14:12:00")).encode(), str(seconds("14:12:01")).encode(), 1),
        ):
            with patch.object(self.engine, "_invoke", return_value=broken):
                with self.assertRaises(ResearchError):
                    compare(*original, *revised)

    def test_rejects_inconsistent_breadth_weights_ranking_and_cutoff_evidence(self):
        raw = native_output()
        for changed in (
            raw.replace(b"\t6400000\t", b"\t6400001\t", 1),
            raw.replace(b"\t13000000\t5200000\t", b"\t13000000\t5200001\t", 1),
            raw.replace(b"\t2\t0\t0\t0\t2\n", b"\t1\t0\t0\t1\t1\n", 1),
            raw.replace(str(seconds("14:09:00")).encode(), str(seconds("14:12:01")).encode(), 1),
            raw + raw.splitlines(keepends=True)[-1],
        ):
            with self.subTest(changed=changed[:66]), patch.object(self.engine, "_invoke", return_value=changed):
                with self.assertRaises(ResearchError):
                    self.screen()
        with self.assertRaisesRegex(ValueError, "input limits"):
            self.screen(sectors_csv="é" * (1024 * 1024))

    def test_read_only_stdio_pages_retain_full_totals_even_within_one_sector(self):
        def request(method, number, params):
            return {"jsonrpc": "2.0", "method": method, "id": number, "params": params}

        def query(number, **fields):
            return request("tools/call", number, {"name": mcp.GROSS_SECTOR_HEATMAP_TOOL_NAME,
                                                 "arguments": {**SECTOR_INPUTS, "limit": 1, **fields}})

        requests = [
            request("initialize", 1, {"protocolVersion": "2025-11-25", "capabilities": {},
                                      "clientInfo": {"name": "marketweft-gross-sector-test", "version": "1"}}),
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            request("tools/list", 2, {}), query(3), query(4, offset=1),
            query(5, known_at=utc("14:18:00")), query(6, known_at=utc("14:18:00"), offset=1),
            query(7, effective_at=utc("14:30:00"), known_at=utc("14:34:59")),
            query(8, effective_at=utc("14:30:00"), known_at=utc("14:35:00")), query(9),
            query(10, limit=0), query(11, sectors_path="sectors.csv"), query(12, splits_csv=None),
        ]
        process = subprocess.run([sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(ENGINE)],
                                 input=b"".join(json.dumps(item).encode() + b"\n" for item in requests),
                                 capture_output=True, check=True, timeout=15)
        self.assertEqual(process.stderr, b"")
        replies = {row["id"]: row for row in map(json.loads, process.stdout.splitlines())}
        tools = replies[2]["result"]["tools"]
        tool = next(item for item in tools if item["name"] == mcp.GROSS_SECTOR_HEATMAP_TOOL_NAME)
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        self.assertFalse(tool["annotations"]["openWorldHint"])

        def result(number):
            message = replies[number]["result"]
            self.assertEqual(json.loads(message["content"][0]["text"]), message["structuredContent"])
            return message["structuredContent"]

        first, tail = result(3), result(4)
        self.assertEqual((first["next_offset"], tail["next_offset"], first["total_listings"]), (1, None, 2))
        self.assertEqual((first["contribution"], tail["contribution"]), ("6400000", "6400000"))
        self.assertEqual(tail["groups"][0]["listings"][0]["ranking"]["window"]["index_ticks"], "113000000000000")
        past, page_tail = result(5), result(6)
        for body in (past, page_tail):
            self.assertEqual(body["groups"][0]["weighted_return"], "2800000")
            self.assertEqual(body["groups"][0]["known_weight"], 1000000)
            self.assertEqual(body["groups"][0]["breadth"]["advancing"], 2)
        self.assertEqual(past["groups"][0]["listings"][0]["ranking"]["listing_id"], "BETA-001")
        self.assertEqual(page_tail["groups"][0]["listings"][0]["ranking"]["listing_id"], "ALFA-001")
        self.assertIsNone(result(7)["groups"][0]["listings"][0]["ranking"]["window"])
        self.assertEqual(result(8)["groups"], [])
        self.assertEqual(result(9), first)
        for number in (10, 11, 12):
            self.assertEqual(replies[number]["error"]["code"], -32602)
