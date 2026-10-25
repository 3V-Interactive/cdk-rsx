import unittest
from analyze_trace import summarize


def entry(sequence, api="update", outcome="reply", accessed=((31, 34), (16416, 16418)), dirty=((32, 34),)):
    charge = 80000 * sum(hi-lo for ranges in (accessed, dirty) for lo, hi in ranges)
    return dict(sequence_number=sequence, api_type=api, function="canister_update example",
                instructions=charge+500, page_access_instructions=charge, outcome=outcome,
                accessed_pages=accessed, dirty_pages=dirty)


class TraceTests(unittest.TestCase):
    def test_each_execution_pays_again_and_regions_partition_charges(self):
        regions = [("static", 0, 32), ("runtime", 32, 16416), ("retained", 16416, 98304)]
        result = summarize([("a", dict(wasm_page_size=65536, executions=[entry(0), entry(1)]))], regions)
        total = result["successful_replicated"]
        self.assertEqual(total["accessed_page_events"], 10)
        self.assertEqual(total["dirty_page_events"], 4)
        self.assertEqual(total["regions"]["runtime"]["heap_page_instructions"], 640000)
        self.assertEqual(sum(x["heap_page_instructions"] for x in total["regions"].values()), 1120000)
        self.assertEqual(result["hot_absolute_pages_across_canisters"][0]["accessed_executions"], 2)

    def test_queries_and_failed_execution_costs_remain_separate(self):
        rows = [entry(0), entry(1, api="non replicated query", dirty=()),
                entry(2, api="stateful query"), entry(3, outcome="error")]
        result = summarize([("a", dict(wasm_page_size=65536, executions=rows))])
        self.assertEqual(result["successful_replicated"]["executions"], 1)
        self.assertEqual(result["query_or_inspect"]["executions"], 2)
        self.assertEqual(result["failed_replicated"]["executions"], 1)

    def test_composite_callbacks_are_query_context_even_when_they_dirty_pages(self):
        names = ["composite reply callback", "composite reject callback", "composite cleanup"]
        rows = [entry(i, api=api) for i, api in enumerate(names)]
        result = summarize([("a", dict(wasm_page_size=65536, executions=rows))])
        self.assertEqual(result["successful_replicated"]["executions"], 0)
        self.assertEqual(result["query_or_inspect"]["executions"], 3)

    def test_duplicate_export_and_invalid_dirty_set_are_rejected(self):
        for rows in [[entry(0), entry(0)], [entry(0, dirty=((100, 101),))]]:
            with self.assertRaises(ValueError):
                summarize([("a", dict(wasm_page_size=65536, executions=rows))])


if __name__ == "__main__":
    unittest.main()
