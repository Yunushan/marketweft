import json
import unittest

from marketweft_research import mcp
import test_universe_total_return as support
from test_universe_total_return import fixture, mcp_request, seconds, utc


SETTINGS = {
    "membership_csv": fixture("universe"),
    "issuer_links_csv": fixture("universe-valuation-links"),
    "filings_csv": fixture("universe-valuation-filings"),
    "capitalization_csv": fixture("universe-valuation-market-caps"),
    "effective_at": utc("14:20:00"), "known_at": utc("14:23:00"),
    "metric": "price-earnings", "basis": "annual",
}


class UniverseValuationTest(unittest.TestCase):
    def setUp(self):
        support.UniverseTotalReturnTest.setUp(self)

    mcp_replies = support.UniverseTotalReturnTest.mcp_replies

    def test_native_evidence_and_resumed_mcp_ranks(self):
        def screen(**settings):
            return self.engine.screen_universe_valuation(**{**SETTINGS, **settings})

        tied = screen()
        self.assertEqual([(r.listing_id, r.rank, r.multiple_ticks) for r in tied.rows],
                         [("ALFA-001", 1, 15_000_000), ("BETA-001", 1, 15_000_000)])
        self.assertEqual(tied.rows[1].market_cap.source_id, "BETA-CAP-20-R1")
        self.assertEqual(tied.rows[0].filings[0].observed_at, seconds("14:18:00"))
        self.assertEqual(screen(known_at=utc("14:20:00")).rows[1].status, "missing-cap")
        withdrawn = screen(effective_at=utc("14:25:00"), known_at=utc("14:25:00")).rows[0]
        self.assertIsNone(withdrawn.issuer_link.issuer_id)
        self.assertEqual(withdrawn.issuer_link.observed_at, seconds("14:24:00"))
        trailing = screen(effective_at=utc("14:10:00"), known_at=utc("14:15:00"),
                          metric="price-sales", basis="trailing").rows[0]
        self.assertEqual((trailing.multiple_ticks, trailing.denominator_ticks, len(trailing.filings)),
                         (2_000_000, 6_000_000_000_000_000, 4))
        self.assertEqual(screen(), tied)

        tool = mcp.UNIVERSE_VALUATION_TOOL_NAME
        replies = self.mcp_replies([
            mcp_request("tools/call", n + 3, {"name": tool, "arguments": {**SETTINGS, "limit": 1, "offset": n}})
            for n in range(2)
        ])
        descriptions = replies[2]["result"]["tools"]
        self.assertTrue(next(item for item in descriptions if item["name"] == tool)["annotations"]["readOnlyHint"])
        for n in range(2):
            result = replies[n + 3]["result"]
            page = result["structuredContent"]
            self.assertEqual(json.loads(result["content"][0]["text"]), page)
            self.assertEqual((page["total_rows"], page["offset"], page["next_offset"]),
                             (2, n, 1 if n == 0 else None))
            self.assertEqual(page["rows"][0]["listing_id"], tied.rows[n].listing_id)
            self.assertEqual(page["rows"][0]["multiple_ticks"], "15000000")

    def test_sector_valuation_replays_classification_and_retains_full_median_on_resumed_mcp_page(self):
        arguments = {**SETTINGS, "sectors_csv": fixture("universe-sectors"),
                     "effective_at": utc("14:10:00"), "known_at": utc("14:16:00")}
        report = self.engine.screen_sector_valuation(**arguments)
        technology, = report.groups
        self.assertEqual((technology.sector, technology.member_count, technology.covered_count, technology.median_ticks),
                         ("Technology", 2, 2, 9_500_000))
        self.assertEqual([(row.ranking.listing_id, row.sector_rank) for row in technology.listings],
                         [("BETA-001", 1), ("ALFA-001", 2)])
        self.assertEqual(technology.listings[0].classification_observed_at, seconds("14:16:00"))
        early = self.engine.screen_sector_valuation(**{**arguments, "known_at": utc("14:11:59")})
        self.assertEqual((early.groups[0].sector, early.groups[0].covered_count, early.groups[0].median_ticks),
                         ("Financials", 0, None))
        self.assertEqual(self.engine.screen_sector_valuation(**arguments), report)

        replies = self.mcp_replies([
            mcp_request("tools/call", 3 + offset, {"name": mcp.SECTOR_VALUATION_TOOL_NAME,
                        "arguments": {**arguments, "limit": 1, "offset": offset}})
            for offset in range(2)
        ])
        for offset in range(2):
            payload = replies[3 + offset]["result"]
            result = payload["structuredContent"]
            self.assertEqual(json.loads(payload["content"][0]["text"]), result)
            self.assertEqual((result["total_rows"], result["covered_count"], result["next_offset"]),
                             (2, 2, 1 if offset == 0 else None))
            group, = result["groups"]
            self.assertEqual((group["member_count"], group["covered_count"], group["median_ticks"]),
                             (2, 2, "9500000"))
            self.assertEqual(group["listings"][0]["sector_rank"], offset + 1)
