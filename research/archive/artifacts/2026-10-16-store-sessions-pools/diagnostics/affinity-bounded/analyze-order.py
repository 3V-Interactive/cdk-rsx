from pathlib import Path
import collections
import csv
import json

HERE = Path(__file__).resolve().parent


def page(event, size):
    prefix = "region_4k" if size == 4096 else "region_64k"
    assert event[prefix + "_first"] == event[prefix + "_last"]
    return event["storage"], int(event[prefix + "_first"])


def ordered_metrics(events, size):
    pages = [page(e, size) for e in events]
    counts = collections.Counter(pages)
    consecutive = sum(left == right for left, right in zip(pages, pages[1:]))
    return {
        "read_requests": len(pages),
        "distinct_regions": len(counts),
        "requests_after_first_access_to_region": len(pages) - len(counts),
        "regions_read_more_than_once": sum(n > 1 for n in counts.values()),
        "consecutive_same_region_pairs": consecutive,
        "region_transitions": max(0, len(pages) - 1) - consecutive,
        "region_read_frequency": [
            {"storage": storage, "region": region, "reads": count}
            for (storage, region), count in sorted(counts.items())
        ],
    }


out = []
for codec in ["fixed_object7", "fixed_object8", "fixed_object15"]:
    for storage in ["retained", "stable"]:
        for variant in ["production", "bounded"]:
            path = HERE / f"{variant}-{codec}-{storage}-indexed32.csv"
            with path.open() as source:
                events = [e for e in csv.DictReader(source) if e["phase"] == "2"]
            by_step = {step: [e for e in events if int(e["step"]) == step]
                       for step in range(1, 33)}
            radix = []
            for step in range(2, 32):
                query = by_step[step]
                assert len(query) == 5 and query[0]["bytes"] == "64"
                pointers = query[1:-1]
                assert len(pointers) == 3 and all(e["bytes"] == "8" for e in pointers)
                radix.extend(pointers)
            assert len(radix) == 90
            result = dict(variant=variant, codec=codec, storage=storage)
            for size in [4096, 65536]:
                result[f"all_reads_{size}"] = ordered_metrics(events, size)
                result[f"radix_only_{size}"] = ordered_metrics(radix, size)
                result[f"interior_leaf_and_payload_same_region_{size}"] = sum(
                    page(query[-2], size) == page(query[-1], size)
                    for step, query in by_step.items() if 2 <= step <= 31
                )
                result[f"interior_adjacent_index_pairs_same_region_{size}"] = sum(
                    page(left, size) == page(right, size)
                    for step, query in by_step.items() if 2 <= step <= 31
                    for left, right in zip(query[1:3], query[2:4])
                )
            result["first_five_query_page_patterns_4096"] = [
                {"step": step, "index": int(by_step[step][0]["index"]),
                 "ordered_pages": [list(page(e, 4096)) for e in by_step[step]]}
                for step in range(1, 6)
            ]
            out.append(result)
            print(codec, storage, variant,
                  {name: {key: value for key, value in result[name].items()
                          if key != "region_read_frequency"}
                   for name in ["all_reads_4096", "radix_only_4096", "radix_only_65536"]},
                  "leaf_payload_same_4k", result["interior_leaf_and_payload_same_region_4096"],
                  "adjacent_index_pairs_same_4k", result["interior_adjacent_index_pairs_same_region_4096"])
(HERE / "ordered-summary.json").write_text(json.dumps(out, indent=2) + "\n")
