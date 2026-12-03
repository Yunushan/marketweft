import json
import os
from datetime import datetime
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

from marketweft_research import ResearchEngine, ResearchError, UniverseTotalReturnWindow
from marketweft_research import mcp


ROOT = Path(__file__).resolve().parents[3]
FIXTURES = ROOT / "crates/core/tests/fixtures"
BINARY = "marketweft-research.exe" if os.name == "nt" else "marketweft-research"
ENGINE = Path(os.environ.get("MARKETWEFT_RESEARCH_BIN", ROOT / "target/release" / BINARY))


def fixture(name: str) -> str:
    return (FIXTURES / f"synthetic-{name}.csv").read_text(encoding="utf-8")


def utc(time: str) -> str:
    return f"2025-06-02T{time}Z"


def seconds(time: str) -> int:
    return int(datetime.fromisoformat(utc(time)[:-1] + "+00:00").timestamp())


INPUTS = {
    "membership_csv": fixture("universe"),
    **{kind + "_csv": fixture("universe-total-return-" + kind)
       for kind in ("prices", "calendar", "splits", "dividends")},
    "currency": "USD",
    "baseline_at": utc("14:00:00"),
    "effective_at": utc("14:10:00"),
    "known_at": utc("14:12:00"),
}


def native_output() -> bytes:
    parts = [INPUTS[key + "_csv"].encode() for key in ("membership", "prices", "calendar", "splits", "dividends")]
    header = "\t".join(("marketweft-universe-total-return", "1", *(str(len(part)) for part in parts),
                        INPUTS["baseline_at"], INPUTS["effective_at"], INPUTS["known_at"], "USD"))
    return subprocess.run([str(ENGINE), "universe-total-return"], input=header.encode() + b"\n" + b"".join(parts),
                          capture_output=True, check=True, timeout=15).stdout


def mcp_request(method, request_id, params):
    return {"jsonrpc": "2.0", "method": method, "id": request_id, "params": params}


class UniverseTotalReturnTest(unittest.TestCase):
    def setUp(self):
        self.engine = ResearchEngine(ENGINE)

    def screen(self, effective="14:10:00", known="14:12:00", **sources):
        return self.engine.screen_universe_total_return(
            **{**INPUTS, "effective_at": utc(effective), "known_at": utc(known), **sources})

    def test_net_rank_keeps_unknown_withholding_distinct_from_missing_closes(self):
        reports = fixture("universe-net-total-return-dividends")

        def net(known, effective="14:10:00", **source):
            return self.engine.screen_universe_net_total_return(
                **{**INPUTS, "dividends_csv": reports, "known_at": utc(known),
                   "effective_at": utc(effective), **source},
            )

        before = net("14:12:00")
        self.assertEqual([row.listing_id for row in before.rows], ["ALFA-001", "BETA-001"])
        beta = before.rows[1]
        self.assertEqual((beta.status, beta.missing_close_at, beta.missing_withholding_at),
                         ("missing-withholding", None, seconds("14:10:00")))
        self.assertIsNone(beta.rank)
        self.assertIsNone(beta.window)
        self.assertEqual(beta.current.ticks, 28_000_000)
        self.assertEqual(net("14:11:59").rows[1].status, "missing-target")
        linked = net("14:13:00").rows[0].window
        self.assertEqual((linked.index_ticks, linked.percent_ticks, linked.dividend_report_at),
                         (112_600_000_000_000, 12_600_000, seconds("14:13:00")))
        self.assertEqual([row.rank for row in net("14:16:00").rows], [1, 1])
        self.assertEqual(net("14:18:00").rows[1].window.percent_ticks, 1_600_000)
        self.assertEqual(net("14:19:00").rows[1].window.percent_ticks, 1_000_000)
        self.assertEqual(net("14:21:00").rows[1].status, "missing-withholding")
        self.assertEqual(net("14:23:00").rows[0].window.percent_ticks, 3_400_000)
        self.assertEqual(net("14:25:00", "14:20:00").rows[0].listing_id, "BETA-001")
        self.assertEqual(net("14:34:59", "14:30:00").rows[0].status, "missing-interior")
        self.assertFalse(net("14:35:00", "14:30:00").rows)
        self.assertEqual(net("14:45:00", "14:45:00").rows[0].listing_id, "BETA-002")
        self.assertEqual(net("14:12:00"), before)

        with patch.object(self.engine, "_invoke", wraps=self.engine._invoke) as invoked:
            net("14:12:00")
            output = self.engine._invoke(*invoked.call_args.args)
        for altered in (
            output.replace(b"missing-withholding", b"currency-mismatch", 1),
            output.replace(f"\t{seconds('14:10:00')}\n".encode(), f"\t{seconds('14:00:00')}\n".encode(), 1),
            output.replace(b"\tDEMO-BASKET\n", b"\tBAD SPACE\n", 1),
        ):
            with patch.object(self.engine, "_invoke", return_value=altered):
                with self.assertRaises(ResearchError):
                    net("14:12:00")

    def test_revision_tie_late_close_and_exact_native_evidence(self):
        self.assertEqual([row.listing_id for row in self.screen("14:05:00", "14:05:00").rows], ["ALFA-001"])
        pending = self.screen(known="14:11:59").rows[1]
        self.assertEqual((pending.listing_id, pending.rank, pending.status, pending.missing_close_at),
                         ("BETA-001", None, "missing-target", seconds("14:10:00")))
        original = self.screen()
        self.assertEqual((original.universe, original.currency, original.known_at),
                         ("DEMO-BASKET", "USD", seconds("14:12:00")))
        beta, alfa = original.rows
        self.assertEqual((beta.listing_id, beta.rank, beta.membership_change_id), ("BETA-001", 1, "BETA-JOIN"))
        self.assertEqual((beta.baseline.ticks, beta.current.ticks, beta.current.observed_at),
                         (50_000_000, 28_000_000, seconds("14:12:00")))
        self.assertEqual(beta.window, UniverseTotalReturnWindow(113_000_000_000_000, 13_000_000, 1, 1,
                                                                seconds("14:01:00"), seconds("14:02:00")))
        self.assertEqual((alfa.rank, alfa.window.percent_ticks), (2, 2_000_000))
        tie = self.screen(known="14:16:00").rows
        self.assertEqual([(row.listing_id, row.rank, row.window.percent_ticks) for row in tie],
                         [("ALFA-001", 1, 2_000_000), ("BETA-001", 1, 2_000_000)])
        revised = self.screen(known="14:18:00").rows[0]
        self.assertEqual((revised.window.percent_ticks, revised.window.dividend_report_at),
                         (4_000_000, seconds("14:18:00")))
        self.assertEqual(self.screen(), original)
        self.assertIn(b"\t113000000000000\t13000000\t1\t1\t", native_output())

    def test_membership_removal_delisting_gaps_and_optional_actions(self):
        early = self.screen("14:20:00", "14:24:59").rows
        self.assertEqual([(row.listing_id, row.window.percent_ticks) for row in early],
                         [("BETA-001", 11_207_921), ("ALFA-001", 4_000_000)])
        self.assertEqual([row.listing_id for row in self.screen("14:20:00", "14:25:00").rows], ["BETA-001"])
        gap, = self.screen("14:30:00", "14:34:59").rows
        self.assertEqual((gap.status, gap.missing_close_at, gap.baseline.ticks, gap.current.ticks),
                         ("missing-interior", seconds("14:25:00"), 50_000_000, 29_000_000))
        self.assertIsNone(gap.window)
        self.assertEqual(self.screen("14:30:00", "14:35:00").rows, ())
        reused, = self.screen("14:45:00", "14:45:00").rows
        self.assertEqual((reused.listing_id, reused.status, reused.baseline), ("BETA-002", "missing-baseline", None))
        foreign = self.screen(dividends_csv=INPUTS["dividends_csv"].replace("USD", "EUR")).rows[-1]
        self.assertEqual((foreign.listing_id, foreign.status, foreign.missing_close_at),
                         ("BETA-001", "currency-mismatch", None))
        raw = self.screen(splits_csv=None, dividends_csv=None).rows[-1]
        self.assertEqual((raw.listing_id, raw.window.percent_ticks, raw.window.dividend_report_at),
                         ("BETA-001", -44_000_000, None))
        with self.assertRaisesRegex(ResearchError, "exact session close"):
            self.screen("14:10:01")
        with self.assertRaisesRegex(ValueError, "input limits"):
            self.screen(splits_csv="é" * (1024 * 1024))

    def test_python_rejects_native_cutoff_or_evidence_tampering(self):
        raw = native_output()
        for changed in (
            raw.replace(str(seconds("14:12:00")).encode(), str(seconds("14:12:01")).encode(), 1),
            raw.replace(b"\t1\tcomplete\t", b"\t2\tcomplete\t", 1),
            raw.replace(b"\t13000000\t1\t1\t", b"\t13000000\t0\t1\t", 1),
            raw.replace(b"28000000,", b"0,", 1),
            raw.replace(b"\t13000000\t", b"\t13000001\t", 1),
            raw[:-1] + b"\n" + raw.splitlines()[2] + b"\n",
        ):
            with self.subTest(changed=changed[:100]):
                with patch.object(self.engine, "_invoke", return_value=changed):
                    with self.assertRaises(ResearchError):
                        self.screen()

    def test_linked_rank_comparison_preserves_cutoffs_withdrawals_and_mcp_resumption(self):
        fields = {key: value for key, value in INPUTS.items()
                  if key not in ("effective_at", "known_at", "splits_csv", "dividends_csv")}
        fields.update(prices_csv=fixture("universe-close-withdrawals"),
                      before_effective_at=utc("14:20:00"), before_known_at=utc("14:22:59"),
                      after_effective_at=utc("14:20:00"), after_known_at=utc("14:23:00"))
        compare = self.engine.compare_universe_total_return_ranks
        first = compare(**fields)
        beta = first.rows[1]
        self.assertEqual((beta.before.ranking.rank, beta.after.ranking.rank), (1, None))
        self.assertEqual(beta.after.ranking.missing_close_withdrawn_at, seconds("14:23:00"))
        self.assertIsNone(beta.return_change_ticks)
        self.assertEqual(compare(**fields), first)

        net = {**fields, "prices_csv": INPUTS["prices_csv"], "splits_csv": INPUTS["splits_csv"],
               "dividends_csv": fixture("universe-net-total-return-dividends"),
               "before_effective_at": utc("14:10:00"), "after_effective_at": utc("14:10:00"),
               "before_known_at": utc("14:13:00"), "after_known_at": utc("14:18:00")}
        self.assertEqual(compare(**net, net=True).rows[1].return_change_ticks, -11_000_000)
        requested = (
            (mcp.LINKED_RANK_COMPARISON_TOOL_NAME, fields, 0), (mcp.LINKED_RANK_COMPARISON_TOOL_NAME, fields, 1),
            (mcp.NET_LINKED_RANK_COMPARISON_TOOL_NAME, net, 1),
        )
        replies = self.mcp_replies([
            mcp_request("tools/call", number, {"name": tool, "arguments": {**arguments, "limit": 1, "offset": offset}})
            for number, (tool, arguments, offset) in enumerate(requested, 3)
        ])
        for number in (3, 4, 5):
            reply = replies[number]["result"]
            self.assertEqual(json.loads(reply["content"][0]["text"]), reply["structuredContent"])
        first_page = replies[3]["result"]["structuredContent"]
        self.assertEqual((first_page["total_rows"], first_page["next_offset"]), (2, 1))
        resumed = replies[4]["result"]["structuredContent"]
        self.assertIsNone(resumed["next_offset"])
        self.assertEqual(resumed["rows"][0]["after"]["ranking"]["missing_close_withdrawn_at"], seconds("14:23:00"))
        net_row = replies[5]["result"]["structuredContent"]["rows"][0]
        self.assertEqual((net_row["rank_move"], net_row["return_change_ticks"]), (-1, "-11000000"))

    def test_linked_close_withdrawal_matches_native_and_resumed_mcp_rows(self):
        fields = {key: value for key, value in INPUTS.items() if key not in ("splits_csv", "dividends_csv")}
        fields.update(prices_csv=fixture("universe-close-withdrawals"), effective_at=utc("14:20:00"))
        requests = []
        for engine, tool in (
            (self.engine.screen_universe_total_return, mcp.UNIVERSE_TOTAL_RETURN_TOOL_NAME),
            (self.engine.screen_universe_net_total_return, mcp.UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME),
        ):
            original = engine(**{**fields, "known_at": utc("14:22:59")})
            beta = engine(**{**fields, "known_at": utc("14:23:00")}).rows[1]
            self.assertEqual((beta.listing_id, beta.status, beta.rank), ("BETA-001", "missing-interior", None))
            self.assertEqual((beta.missing_close_at, beta.missing_close_withdrawn_at),
                             (seconds("14:10:00"), seconds("14:23:00")))
            restored = engine(**{**fields, "known_at": utc("14:24:00")}).rows[0]
            self.assertEqual(restored.window.percent_ticks, original.rows[0].window.percent_ticks)
            self.assertIsNone(restored.missing_close_withdrawn_at)
            self.assertEqual(engine(**{**fields, "known_at": utc("14:22:59")}), original)
            requests.extend([
                mcp_request("tools/call", len(requests) + 3, {"name": tool, "arguments": {
                    **fields, "known_at": utc("14:23:00"), "limit": 1, "offset": 1}}),
                mcp_request("tools/call", len(requests) + 4, {"name": tool, "arguments": {
                    **fields, "known_at": utc("14:24:00"), "limit": 1}}),
            ])
        replies = self.mcp_replies(requests)
        for tool in replies[2]["result"]["tools"]:
            if tool["name"] in (mcp.UNIVERSE_TOTAL_RETURN_TOOL_NAME, mcp.UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME):
                schema = tool["outputSchema"]["properties"]["rows"]["items"]
                self.assertEqual(schema["properties"]["missing_close_withdrawn_at"], {"type": "integer"})
                self.assertNotIn("missing_close_withdrawn_at", schema["required"])
        for withdrawn_id, restored_id in ((3, 4), (5, 6)):
            reply = replies[withdrawn_id]["result"]["structuredContent"]
            self.assertIsNone(reply["next_offset"])
            self.assertEqual(reply["rows"][0]["missing_close_withdrawn_at"], seconds("14:23:00"))
            restored = replies[restored_id]["result"]["structuredContent"]["rows"][0]
            self.assertNotIn("missing_close_withdrawn_at", restored)

    def test_stdio_mcp_pages_match_exact_ranks_and_rewind(self):
        def query(number, **fields):
            return mcp_request("tools/call", number, {"name": mcp.UNIVERSE_TOTAL_RETURN_TOOL_NAME,
                                                     "arguments": {**INPUTS, "limit": 1, **fields}})

        requests = [
            query(3), query(4, offset=1), query(5, known_at=utc("14:16:00")),
            query(6, known_at=utc("14:18:00")), query(7, effective_at=utc("14:30:00"), known_at=utc("14:34:59")),
            query(8), query(9, offset=True), query(10, splits_csv=None), query(11, input_path="ranks.csv"),
        ]
        replies = self.mcp_replies(requests)
        tools = replies[2]["result"]["tools"]
        tool = next(item for item in tools if item["name"] == mcp.UNIVERSE_TOTAL_RETURN_TOOL_NAME)
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        self.assertFalse(tool["annotations"]["openWorldHint"])

        def result(number):
            message = replies[number]["result"]
            self.assertEqual(json.loads(message["content"][0]["text"]), message["structuredContent"])
            return message["structuredContent"]

        first = result(3)
        self.assertEqual((first["total_rows"], first["next_offset"], first["known_at"]), (2, 1, utc("14:12:00")))
        self.assertEqual(first["rows"][0]["window"]["index_ticks"], "113000000000000")
        self.assertEqual(first["rows"][0]["current"]["ticks"], "28000000")
        self.assertIsNone(result(4)["next_offset"])
        self.assertEqual(result(4)["rows"][0]["listing_id"], "ALFA-001")
        self.assertEqual(result(5)["rows"][0]["window"]["percent_ticks"], "2000000")
        self.assertEqual(result(6)["rows"][0]["window"]["percent_ticks"], "4000000")
        self.assertEqual(result(7)["rows"][0]["missing_close_at"], seconds("14:25:00"))
        self.assertIsNone(result(7)["rows"][0]["window"])
        self.assertEqual(first, result(8))
        for number in (9, 10, 11):
            self.assertEqual(replies[number]["error"]["code"], -32602)

    def test_stdio_mcp_net_ranks_preserve_reported_withholding_and_resume(self):
        fields = {**INPUTS, "dividends_csv": fixture("universe-net-total-return-dividends")}
        tool_name = mcp.UNIVERSE_NET_TOTAL_RETURN_TOOL_NAME

        def query(number, tool=tool_name, **overrides):
            return mcp_request("tools/call", number, {"name": tool, "arguments": {**fields, **overrides}})

        requests = [
            query(3, limit=1), query(4, limit=1, offset=1), query(5, known_at=utc("14:11:59")),
            query(6, known_at=utc("14:13:00")), query(7, known_at=utc("14:16:00")),
            query(8, known_at=utc("14:18:00")), query(9, known_at=utc("14:19:00")),
            query(10, known_at=utc("14:21:00")), query(11, known_at=utc("14:23:00")),
            query(12, effective_at=utc("14:20:00"), known_at=utc("14:25:00")),
            query(13, effective_at=utc("14:30:00"), known_at=utc("14:34:59")),
            query(14, effective_at=utc("14:30:00"), known_at=utc("14:35:00")),
            query(15, limit=1, offset=1), query(16, tool=mcp.UNIVERSE_TOTAL_RETURN_TOOL_NAME),
            query(17, limit=0), query(18, dividends_csv=None), query(19, input_path="dividends.csv"),
        ]
        replies = self.mcp_replies(requests)
        tool = next(item for item in replies[2]["result"]["tools"] if item["name"] == tool_name)
        self.assertTrue(tool["annotations"]["readOnlyHint"])
        self.assertFalse(tool["annotations"]["openWorldHint"])
        row_schema = tool["outputSchema"]["properties"]["rows"]["items"]["properties"]
        self.assertIn("missing-withholding", row_schema["status"]["enum"])
        self.assertEqual(row_schema["missing_withholding_at"], {"type": "integer"})

        def result(number):
            message = replies[number]["result"]
            self.assertEqual(json.loads(message["content"][0]["text"]), message["structuredContent"])
            return message["structuredContent"]

        first, resumed = result(3), result(4)
        self.assertEqual((first["total_rows"], first["next_offset"], first["rows"][0]["listing_id"]),
                         (2, 1, "ALFA-001"))
        self.assertEqual((resumed["offset"], resumed["next_offset"]), (1, None))
        beta = resumed["rows"][0]
        self.assertEqual((beta["listing_id"], beta["status"], beta["current"]["ticks"]),
                         ("BETA-001", "missing-withholding", "28000000"))
        self.assertEqual(beta["missing_withholding_at"], seconds("14:10:00"))
        self.assertTrue(all(beta[key] is None for key in ("rank", "window", "missing_close_at")))
        self.assertNotIn("missing_withholding_at", result(5)["rows"][1])
        self.assertEqual(result(5)["rows"][1]["missing_close_at"], seconds("14:10:00"))
        for request, rank, percent in ((6, 1, "12600000"), (7, 1, "2000000"),
                                       (8, 2, "1600000"), (9, 2, "1000000"), (11, 1, "3400000")):
            row = next(row for row in result(request)["rows"] if row["listing_id"] == "BETA-001")
            self.assertEqual((row["rank"], row["window"]["percent_ticks"]), (rank, percent))
            self.assertNotIn("missing_withholding_at", row)
        self.assertEqual(result(10)["rows"][1]["missing_withholding_at"], seconds("14:10:00"))
        self.assertEqual([row["listing_id"] for row in result(12)["rows"]], ["BETA-001"])
        self.assertEqual(result(13)["rows"][0]["missing_close_at"], seconds("14:25:00"))
        self.assertEqual(result(14)["rows"], [])
        self.assertEqual(result(15), resumed)
        self.assertEqual(result(16)["rows"][0]["window"]["percent_ticks"], "13000000")
        self.assertNotIn("missing_withholding_at", result(16)["rows"][0])
        for number in (17, 18, 19):
            self.assertEqual(replies[number]["error"]["code"], -32602)

    def mcp_replies(self, requests):
        handshake = [
            mcp_request("initialize", 1, {"protocolVersion": "2025-11-25", "capabilities": {},
                                          "clientInfo": {"name": "marketweft-rank-test", "version": "1"}}),
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            mcp_request("tools/list", 2, {}),
        ]
        process = subprocess.run([sys.executable, "-B", "-m", "marketweft_research.mcp", "--engine", str(ENGINE)],
                                 input=b"".join(json.dumps(req).encode() + b"\n" for req in handshake + requests),
                                 capture_output=True, check=True, timeout=15)
        self.assertEqual(process.stderr, b"")
        return {entry["id"]: entry for entry in map(json.loads, process.stdout.splitlines())}
