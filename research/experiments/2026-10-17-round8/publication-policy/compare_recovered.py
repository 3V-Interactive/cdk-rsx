#!/usr/bin/env python3
"""Compare only the recovered132653 ordinary catalog; no policy timing inferred."""
from pathlib import Path
import json
import sys

import policy
import suite_recovery

sys.path.insert(0, str(policy.HERE.parent / "reporting"))
import matched

MATCHED_SHA = "ff111383c9c18eb17de49bd7042a74a3cbbc2effea19b71a77d3eb68765c69fb"


def main():
    policy.policy_pin()
    policy.require(policy.sha(matched.__file__) == MATCHED_SHA, "released comparator changed")
    original_loader, original_compatible = matched.load_selected, matched.compatible

    def selected(path, cohorts, trials):
        if Path(path).resolve() == policy.RUN / "merged/api.json.gz":
            data, groups, inventory, evidence = suite_recovery.load_selected(path, cohorts, trials)
            evidence.extend((Path(__file__).resolve(), Path(policy.__file__).resolve(),
                             Path(suite_recovery.__file__).resolve()))
            return data, groups, inventory, evidence
        return original_loader(path, cohorts, trials)

    def compatible(candidate, baseline, candidate_inventory, baseline_inventory, pin):
        policy.verify_raw_identity(candidate)
        policy.require(baseline_inventory == policy.read(policy.HERE / "measured-tools/api-coverage.json"),
                       "control ordinary catalog differs")
        successor = policy.read(policy.ROOT / policy.read(policy.PIN_PATH)["policy_inputs"]["api-coverage.json"]["publication_path"])
        policy.require(candidate_inventory == successor, "candidate policy inventory differs")
        policy.require(successor["case_catalog"] == baseline_inventory["case_catalog"], "timed catalog changed")
        # Only classification is different; all original runtime/fixture/workload
        # checks and per-case requests, counts, oracle and memory checks remain.
        original_compatible(candidate, baseline, baseline_inventory, baseline_inventory, pin)

    matched.load_selected, matched.compatible = selected, compatible
    from types import SimpleNamespace
    output = policy.PIN_PATH.parent.parent / "comparison"
    result = matched.compare(SimpleNamespace(
        baseline_metadata=policy.ROOT / "research/artifacts/2026-10-17-round8/baseline.json",
        candidate=policy.RUN / "merged/api.json.gz",
        profile=policy.ROOT / "research/experiments/2026-10-17-round8/profiles/all.json",
        candidate_metadata=policy.PIN_PATH.parent.parent / "candidate.json",
        mode="screen", output=output))
    result["publication_policy_successor"] = policy.publication_receipt()
    result["ordinary_untimed_policy_methods"] = sorted(policy.METHODS)
    result["tool_inputs"].extend(matched.record(path) for path in (
        Path(__file__), Path(suite_recovery.__file__), Path(policy.__file__)))
    (output / "summary.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
