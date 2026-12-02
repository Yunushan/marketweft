import json
import subprocess
import sys
import unittest
from unittest.mock import patch

from marketweft_research import NetSectorHeatmap, NetSectorHeatmapComparison, ResearchEngine, ResearchError
from marketweft_research import mcp
from test_universe_total_return import ENGINE, INPUTS, fixture, mcp_request, seconds, utc

SECTOR_INPUTS = {**INPUTS, "sectors_csv": fixture("universe-sectors")}


def native_output() -> bytes:
    parts = [SECTOR_INPUTS[key + "_csv"].encode()
             for key in ("sectors", "membership", "prices", "calendar", "splits", "dividends")]
    header = "\t".join(("marketweft-sector-total-return", "1", *(str(len(part)) for part in parts),
                        INPUTS["baseline_at"], INPUTS["effective_at"], INPUTS["known_at"], "USD"))
    return subprocess.run([str(ENGINE), "sector-total-return"], input=header.encode() + b"\n" + b"".join(parts),
                          capture_output=True, check=True, timeout=15).stdout


class SectorTotalReturnHeatmapTest(unittest.TestCase):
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

    def test_net_attribution_reconciles_returns_and_rejects_invalid_gap_evidence(self):
        inputs = {**SECTOR_INPUTS, "dividends_csv": fixture("universe-net-total-return-dividends")}

        def snapshot(known="14:12:00", effective="14:10:00"):
            return self.engine.sector_net_total_return_heatmap(
                **{**inputs, "known_at": utc(known), "effective_at": utc(effective)})

        original = snapshot()
        self.assertIsInstance(original, NetSectorHeatmap)
        self.assertEqual((original.known_weight, original.covered_weight, original.contribution),
                         (1_000_000, 600_000, 1_200_000))
        beta = original.groups[1].listings[0]
        self.assertEqual((beta.ranking.status, beta.ranking.missing_withholding_at, beta.contribution),
                         ("missing-withholding", seconds("14:10:00"), None))
        self.assertIsNone(beta.ranking.missing_close_at)
        self.assertEqual(beta.ranking.current.ticks, 28_000_000)
        self.assertEqual(snapshot("14:11:59").groups[1].listings[0].ranking.status, "missing-target")
        self.assertEqual(snapshot("14:13:00").contribution, 6_240_000)
        self.assertEqual(snapshot("14:16:00").groups[0].weighted_return, 2_000_000)
        revised, = snapshot("14:18:00").groups
        self.assertEqual((revised.sector, revised.weighted_return), ("Technology", 1_840_000))
        self.assertEqual((revised.listings[1].ranking.rank, revised.listings[1].contribution), (2, 640_000))
        self.assertEqual(snapshot("14:21:00").covered_weight, 600_000)
        self.assertEqual(snapshot("14:25:00", "14:20:00").known_weight, 400_000)
        self.assertEqual(snapshot("14:35:00", "14:30:00").groups, ())
        self.assertEqual(snapshot(), original)

        with patch.object(self.engine, "_invoke", wraps=self.engine._invoke) as invoke:
            snapshot()
        request, command = invoke.call_args.args
        self.assertEqual(command, "sector-net-total-return")
        wire = self.engine._invoke(request, command)
        self.assertTrue(wire.startswith(b"marketweft-sector-net-total-return\t1\tDEMO-BASKET\n"))
        for changed in (
            wire.replace(b"\t1200000\t", b"\t1200001\t", 1),
            wire.replace(b"missing-withholding", b"currency-mismatch"),
            wire.replace(f"\t{seconds('14:10:00')}\n".encode(), f"\t{seconds('14:00:00')}\n".encode()),
            wire.replace(b"marketweft-sector-net-total-return", b"marketweft-sector-total-return"),
        ):
            self.assertNotEqual(changed, wire)
            with patch.object(self.engine, "_invoke", return_value=changed):
                with self.assertRaises(ResearchError):
                    snapshot()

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

    def test_read_only_mcp_comparison_keeps_asymmetric_pages_and_both_cutoffs(self):
        source = {key: value for key, value in SECTOR_INPUTS.items() if key not in ("effective_at", "known_at")}

        def request(number, method, params):
            return {"jsonrpc": "2.0", "method": method, "id": number, "params": params}

        def compare(number, before=("14:10:00", "14:12:00"), after=("14:10:00", "14:18:00"), **overrides):
            args = {
                **source, "limit": 1,
                "before_effective_at": utc(before[0]), "before_known_at": utc(before[1]),
                "after_effective_at": utc(after[0]), "after_known_at": utc(after[1]),
                **overrides,
            }
            return request(number, "tools/call", {"name": mcp.GROSS_SECTOR_COMPARISON_TOOL_NAME, "arguments": args})

        requests = [
            request(1, "initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                                       "clientInfo": {"name": "gross-sector-comparison-fixture", "version": "1"}}),
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            request(2, "tools/list", {}),
            compare(3), compare(4, offset=1), compare(5, after=("14:30:00", "14:35:00")),
            compare(6, after=("14:30:00", "14:35:00"), offset=1),
            compare(7, before=("14:30:00", "14:35:00")), compare(8, offset=5000),
            compare(9, before=("14:10:00", "14:18:00"), after=("14:10:00", "14:12:00")),
            compare(10), compare(11, offset=5001), compare(12, limit=0),
            compare(13, sectors_path="unused.csv"), compare(14, dividends_csv=None),
            compare(15, after_known_at="not a cutoff"), compare(16, after=("14:10:01", "14:18:00")),
        ]
        runner = subprocess.run([sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(ENGINE)],
                                input=b"".join(json.dumps(body).encode() + b"\n" for body in requests),
                                capture_output=True, check=True, timeout=15)
        self.assertEqual(runner.stderr, b"")
        replies = {row["id"]: row for row in map(json.loads, runner.stdout.splitlines())}
        tool = next(tool for tool in replies[2]["result"]["tools"] if tool["name"] == mcp.GROSS_SECTOR_COMPARISON_TOOL_NAME)
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        self.assertFalse(tool["annotations"]["openWorldHint"])
        self.assertFalse(tool["inputSchema"]["additionalProperties"])
        self.assertEqual(set(tool["outputSchema"]["required"]), {"offset", "next_offset", "before", "after"})

        def result(number):
            reply = replies[number]["result"]
            self.assertNotIn("isError", reply)
            self.assertEqual(json.loads(reply["content"][0]["text"]), reply["structuredContent"])
            return reply["structuredContent"]

        first, tail = result(3), result(4)
        self.assertEqual((first["next_offset"], tail["next_offset"]), (1, None))
        self.assertEqual((first["before"]["known_at"], first["after"]["known_at"]), (utc("14:12:00"), utc("14:18:00")))
        self.assertEqual((first["before"]["contribution"], first["after"]["contribution"]), ("6400000", "2800000"))
        self.assertEqual(first["after"]["groups"][0]["weighted_return"], "2800000")
        self.assertEqual(tail["after"]["groups"][0]["weighted_return"], "2800000")
        before = tail["before"]["groups"][0]["listings"][0]
        after = first["after"]["groups"][0]["listings"][0]
        self.assertEqual((before["ranking"]["listing_id"], after["ranking"]["listing_id"]), ("BETA-001", "BETA-001"))
        self.assertEqual((before["ranking"]["window"]["index_ticks"], after["ranking"]["window"]["index_ticks"]),
                         ("113000000000000", "104000000000000"))
        for number in (5, 6):
            page = result(number)
            self.assertEqual(page["after"]["groups"], [])
            self.assertIsNone(page["after"]["next_offset"])
            self.assertEqual(page["next_offset"], page["before"]["next_offset"])
        self.assertEqual(result(7)["next_offset"], 1)
        for side in ("before", "after"):
            self.assertEqual(result(8)[side]["groups"], [])
            self.assertEqual(result(8)[side]["breadth"], first[side]["breadth"])
        self.assertEqual((result(9)["before"], result(9)["after"]), (first["after"], first["before"]))
        self.assertEqual(result(10), first)
        for number in range(11, 15):
            self.assertEqual(replies[number]["error"]["code"], -32602)
        for number in (15, 16):
            self.assertTrue(replies[number]["result"]["isError"])

    def test_read_only_net_sector_tool_repeats_totals_and_uses_separate_gap_fields(self):
        inputs = {**SECTOR_INPUTS, "dividends_csv": fixture("universe-net-total-return-dividends"), "limit": 1}
        name = mcp.NET_SECTOR_HEATMAP_TOOL_NAME

        def query(number, tool=name, **fields):
            return mcp_request("tools/call", number, {"name": tool, "arguments": {**inputs, **fields}})

        requests = [
            mcp_request("initialize", 1, {"protocolVersion": "2025-11-25", "capabilities": {},
                                          "clientInfo": {"name": "net-sector-replay", "version": "1"}}),
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            mcp_request("tools/list", 2, {}),
            query(3), query(4, offset=1), query(5, offset=1, known_at=utc("14:11:59")),
            query(6, offset=1, known_at=utc("14:13:00")),
            query(7, known_at=utc("14:18:00")), query(8, offset=1, known_at=utc("14:18:00")),
            query(9, effective_at=utc("14:20:00"), known_at=utc("14:25:00")),
            query(10, effective_at=utc("14:30:00"), known_at=utc("14:34:59")),
            query(11, effective_at=utc("14:30:00"), known_at=utc("14:35:00")),
            query(12, offset=1), query(13, tool=mcp.GROSS_SECTOR_HEATMAP_TOOL_NAME, offset=1),
            query(14, limit=0), query(15, sectors_path="sectors.csv"), query(16, dividends_csv=None),
        ]
        process = subprocess.run([sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(ENGINE)],
                                 input=b"".join(json.dumps(item).encode() + b"\n" for item in requests),
                                 capture_output=True, check=True, timeout=15)
        self.assertEqual(process.stderr, b"")
        replies = {row["id"]: row for row in map(json.loads, process.stdout.splitlines())}
        tool = next(item for item in replies[2]["result"]["tools"] if item["name"] == name)
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        self.assertFalse(tool["annotations"]["openWorldHint"])
        group = tool["outputSchema"]["properties"]["groups"]["items"]["properties"]
        schema = group["listings"]["items"]["properties"]["ranking"]
        self.assertEqual(schema["properties"]["missing_withholding_at"], {"type": "integer"})
        self.assertNotIn("missing_withholding_at", schema["required"])

        def result(number):
            message = replies[number]["result"]
            self.assertEqual(json.loads(message["content"][0]["text"]), message["structuredContent"])
            return message["structuredContent"]

        def tile(number):
            return result(number)["groups"][0]["listings"][0]

        first, tail = result(3), result(4)
        self.assertEqual((first["next_offset"], tail["next_offset"]), (1, None))
        self.assertEqual((tail["total_groups"], tail["total_listings"], tail["covered_weight"]), (2, 2, 600_000))
        self.assertEqual(tail["contribution"], "1200000")
        missing = tile(4)["ranking"]
        self.assertEqual((missing["status"], missing["missing_withholding_at"]), ("missing-withholding", seconds("14:10:00")))
        self.assertIsNone(missing["missing_close_at"])
        self.assertEqual(missing["current"]["ticks"], "28000000")
        self.assertNotIn("missing_withholding_at", tile(5)["ranking"])
        self.assertEqual(tile(5)["ranking"]["missing_close_at"], seconds("14:10:00"))
        self.assertEqual((result(6)["contribution"], tile(6)["contribution"]), ("6240000", "5040000"))
        for number in (7, 8):
            group = result(number)["groups"][0]
            self.assertEqual((group["sector"], group["weighted_return"], group["breadth"]["advancing"]),
                             ("Technology", "1840000", 2))
        self.assertEqual((tile(8)["ranking"]["rank"], tile(8)["contribution"]), (2, "640000"))
        self.assertEqual(result(9)["total_listings"], 1)
        self.assertEqual(tile(10)["ranking"]["missing_close_at"], seconds("14:25:00"))
        self.assertEqual(result(11)["groups"], [])
        self.assertEqual(result(12), tail)
        self.assertEqual(tile(13)["ranking"]["window"]["percent_ticks"], "13000000")
        self.assertNotIn("missing_withholding_at", tile(13)["ranking"])
        for number in (14, 15, 16):
            self.assertEqual(replies[number]["error"]["code"], -32602)

    def test_net_comparison_keeps_independent_snapshots_and_resumes_both_mcp_sides(self):
        source = {key: value for key, value in SECTOR_INPUTS.items() if key not in ("effective_at", "known_at")}
        source["dividends_csv"] = fixture("universe-net-total-return-dividends")
        original = ("14:10:00", "14:12:00")
        revised = ("14:10:00", "14:18:00")
        empty = ("14:30:00", "14:35:00")

        def inputs(left, right):
            return {**source, "before_effective_at": utc(left[0]), "before_known_at": utc(left[1]),
                    "after_effective_at": utc(right[0]), "after_known_at": utc(right[1])}

        compare = self.engine.compare_sector_net_total_return_heatmaps
        snapshot = self.engine.sector_net_total_return_heatmap
        arguments = inputs(original, revised)
        report = compare(**arguments)
        self.assertIsInstance(report, NetSectorHeatmapComparison)
        self.assertEqual(report.before, snapshot(**source, effective_at=utc(original[0]), known_at=utc(original[1])))
        self.assertEqual(report.after, snapshot(**source, effective_at=utc(revised[0]), known_at=utc(revised[1])))
        self.assertEqual(compare(**inputs(revised, original)).after, report.before)
        self.assertEqual(compare(**inputs(revised, empty)).after.groups, ())
        with patch.object(self.engine, "_invoke", wraps=self.engine._invoke) as invoke:
            compare(**arguments)
        raw = self.engine._invoke(*invoke.call_args.args)
        for damaged in (raw.replace(b"\n\n", b"\n", 1),
                        raw.replace(b"\t1840000\t", b"\t1840001\t", 1),
                        raw.replace(b"missing-withholding", b"currency-mismatch")):
            self.assertNotEqual(raw, damaged)
            with patch.object(self.engine, "_invoke", return_value=damaged):
                with self.assertRaises(ResearchError):
                    compare(**arguments)

        name = mcp.NET_SECTOR_COMPARISON_TOOL_NAME

        def query(number, left=original, right=revised, **fields):
            args = {**inputs(left, right), "limit": 1, **fields}
            return mcp_request("tools/call", number, {"name": name, "arguments": args})

        requests = [
            mcp_request("initialize", 1, {"protocolVersion": "2025-11-25", "capabilities": {},
                                          "clientInfo": {"name": "net-sector-comparison", "version": "1"}}),
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            mcp_request("tools/list", 2, {}),
            query(3), query(4, offset=1), query(5, revised, empty, offset=1),
            query(6, revised, original), query(7), query(8, limit=0),
        ]
        run = subprocess.run([sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(ENGINE)],
                             input=b"".join(json.dumps(request).encode() + b"\n" for request in requests),
                             capture_output=True, check=True, timeout=15)
        self.assertEqual(run.stderr, b"")
        replies = {row["id"]: row for row in map(json.loads, run.stdout.splitlines())}
        tool = next(tool for tool in replies[2]["result"]["tools"] if tool["name"] == name)
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        self.assertFalse(tool["annotations"]["openWorldHint"])
        self.assertEqual(set(tool["outputSchema"]["required"]), {"offset", "next_offset", "before", "after"})

        def page(number):
            response = replies[number]["result"]
            self.assertEqual(json.loads(response["content"][0]["text"]), response["structuredContent"])
            return response["structuredContent"]

        first, tail = page(3), page(4)
        self.assertEqual((first["next_offset"], tail["next_offset"]), (1, None))
        self.assertEqual((first["before"]["contribution"], first["after"]["contribution"]), ("1200000", "1840000"))
        self.assertEqual(tail["after"]["groups"][0]["weighted_return"], "1840000")
        rank = tail["before"]["groups"][0]["listings"][0]["ranking"]
        self.assertEqual((rank["status"], rank["missing_withholding_at"]), ("missing-withholding", seconds("14:10:00")))
        self.assertEqual(page(5)["after"]["groups"], [])
        self.assertEqual((page(6)["before"], page(6)["after"]), (first["after"], first["before"]))
        self.assertEqual(page(7), first)
        self.assertEqual(replies[8]["error"]["code"], -32602)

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
