from pathlib import Path
import csv
import json

HERE = Path(__file__).resolve().parent
UNIVERSAL = HERE.parent / "affinity-footprint"
METRICS = [
    "allocated_bytes", "allocated_blocks", "private_slots", "private_slot_bytes",
    "pool_reserved_bytes", "group_reserved_bytes", "logical_bytes", "physical_bytes",
]
CODECS = ["fixed_object7", "fixed_object8", "fixed_object15", "fixed_object16", "fixed_object64", "variable_inline64"]


def rows(path):
    with path.open() as source:
        return list(csv.DictReader(source))


def key(row):
    return row["codec"], row["storage"], row["phase"]


stats = {variant: {key(r): r for r in rows(HERE / f"{variant}.csv")}
         for variant in ["production", "bounded"]}
assert all(len(items) == 36 for items in stats.values())
comparison = []
for k, before in stats["production"].items():
    after = stats["bounded"][k]
    result = dict(codec=k[0], storage=k[1], phase=k[2],
                  production={m: int(before[m]) for m in METRICS},
                  bounded={m: int(after[m]) for m in METRICS},
                  delta={m: int(after[m]) - int(before[m]) for m in METRICS})
    comparison.append(result)
    if k[0] not in ["fixed_object8", "fixed_object15"]:
        assert all(value == 0 for value in result["delta"].values()), result
    if k[1] == "retained" and k[2] == "full":
        print("FOOTPRINT", result, flush=True)

original = {key(r): r for r in rows(UNIVERSAL / "production.csv")}
for codec in ["fixed_object64", "variable_inline64"]:
    for storage in ["retained", "stable"]:
        for phase in ["empty", "full", "drained"]:
            for variant in ["production", "bounded"]:
                observed = stats[variant][codec, storage, phase]
                expected = original[codec, storage, phase]
                assert all(observed[field] == expected[field] for field in expected
                           if field != "variant")

trace_summary = []
for codec in CODECS:
    for storage in ["retained", "stable"]:
        for variant in ["production", "bounded"]:
            name = f"{variant}-{codec}-{storage}-indexed32.csv"
            events = rows(HERE / name)
            assert len(events) == 175
            assert all(e["kind"] == "r" for e in events)
            ops = [e for e in events if e["phase"] == "2"]
            assert {int(e["step"]) for e in ops} == set(range(1, 33))
            assert all(int(e["index"]) == (int(e["step"])-1)*31999//31 for e in ops)
            for phase, selected in [("reads_only", ops), ("open_and_reads", events)]:
                result = dict(variant=variant, codec=codec, storage=storage, phase=phase,
                              reads=len(selected), read_bytes=sum(int(e["bytes"]) for e in selected))
                for size, prefix in [(4096, "region_4k"), (65536, "region_64k")]:
                    regions = {(e["storage"], region) for e in selected
                               for region in range(int(e[prefix+"_first"]), int(e[prefix+"_last"])+1)}
                    result[f"regions_{size}"] = len(regions)
                    result[f"retained_regions_{size}"] = sum(r[0] == "r" for r in regions)
                    result[f"stable_regions_{size}"] = sum(r[0] == "s" for r in regions)
                trace_summary.append(result)
                if phase == "reads_only":
                    print("TRACE", result, flush=True)
        if codec not in ["fixed_object8", "fixed_object15"]:
            assert (HERE / f"production-{codec}-{storage}-indexed32.csv").read_bytes() == (
                HERE / f"bounded-{codec}-{storage}-indexed32.csv").read_bytes()
        if codec in ["fixed_object64", "variable_inline64"]:
            assert (HERE / f"bounded-{codec}-{storage}-indexed32.csv").read_bytes() == (
                UNIVERSAL / f"production-{codec}-{storage}-indexed32.csv").read_bytes()

(HERE / "comparison.json").write_text(json.dumps(comparison, indent=2) + "\n")
(HERE / "indexed-summary.json").write_text(json.dumps(trace_summary, indent=2) + "\n")
print("PASS: wide stats and exact ordered ranges return to original production; object16 also unchanged.", flush=True)
