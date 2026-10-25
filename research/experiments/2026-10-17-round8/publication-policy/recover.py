#!/usr/bin/env python3
"""Republish only completed132653; no build, canister call or measured-byte rewrite."""
from pathlib import Path
import argparse
import hashlib
import json
import sys

import policy

HERE, ROOT, RUN = policy.HERE, policy.ROOT, policy.RUN
TOOLS = HERE / "measured-tools"
sys.path.insert(0, str(TOOLS))
sys.path.insert(0, str(HERE.parent / "reporting"))
import suite_adapter

policy.require(policy.sha(HERE.parent / "reporting/suite_adapter.py") == "d8991dd51debf6b6603d53443a8ac95a34f923103dc2dc9a15693d623d176e55",
               "frozen reader changed")


def reporter():
    result = policy.module(TOOLS / "report-api.py")
    result.REPO = ROOT

    def coverage(data, raw_hash):
        pin = policy.policy_pin()
        policy.verify_raw_identity(data)
        manifest = data["provenance"]["source_manifest"]
        sources = suite_adapter.FROZEN.source_archive(RUN / "source-inputs.tar.gz", manifest)
        inventory_bytes = (ROOT / pin["policy_inputs"]["api-coverage.json"]["publication_path"]).read_bytes()
        checker_path = ROOT / pin["policy_inputs"]["tools/check-api-coverage.py"]["publication_path"]
        checker_bytes = checker_path.read_bytes()
        checker, inventory = policy.module(checker_path), json.loads(inventory_bytes)
        required, known, bindings = policy.inventory_classes(checker, inventory, sources)
        summary = checker.validate_results(data, required, known, inventory, allow_subset=True)
        json_bytes = (TOOLS / "json_io.py").read_bytes()
        checked = {name: manifest[name] for name in ("tools/check-api-coverage.py", "api-coverage.json", "tools/json_io.py", *bindings)}
        summary.update(input_sha256=raw_hash, inventory_sha256=hashlib.sha256(inventory_bytes).hexdigest(),
                       checker_sha256=hashlib.sha256(checker_bytes).hexdigest(),
                       json_io_sha256=hashlib.sha256(json_bytes).hexdigest(), checked_source_inputs=checked,
                       publication_policy_successor=policy.publication_receipt(),
                       ordinary_untimed_policy_methods=sorted(policy.METHODS))
        return dict(inventory=inventory, inventory_bytes=inventory_bytes, checker_bytes=checker_bytes,
                    json_io_bytes=json_bytes, summary=summary)

    result.check_coverage = coverage
    original_render = result.render

    def render(*args, **kwargs):
        text = original_render(*args, **kwargs)
        old = "These inputs are hash-bound to the raw run's source manifest."
        new = ("The measured source manifest and worker bytes remain unchanged. "
               "This run uses the separately pinned 132653 publication-policy successor: "
               "only the checker and inventory classify two new HashMap policy APIs outside ordinary timing; "
               "their dedicated timings are pending. The exact old/new hashes and failed publication "
               "are retained in the raw orchestration publication_policy_successor receipt.")
        policy.require(text.count(old) == 1, "frozen renderer lineage substitution is not unique")
        return text.replace(old, new, 1)

    result.render = render
    return result


def merger():
    source = (TOOLS / "merge-api-shards.py").read_text()
    before = '"mandatory_publication_gate": {"path": str(REPORTER.relative_to(REPO)), "sha256": sha_file(REPORTER), "mode": "--check-only"}'
    after = '"mandatory_publication_gate": policy.publication_gate(), "publication_policy_successor": policy.publication_receipt()'
    policy.require(source.count(before) == 1, "frozen merger substitution is not unique")
    result = policy.module(TOOLS / "merge-api-shards.py", source.replace(before, after),
                           logical_path=ROOT / "bench/tools/merge-api-shards.py", policy=policy)

    def gate(path):
        reporter().publish(path, check_only=True)
        return "132653 complete ordinary catalog and artifact hashes verified with exact separately classified policy APIs; no policy timing claimed."

    result.run_publication_gate = gate
    return result


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--check-only", type=Path, help="qualify an aggregate staged inside the pinned run")
    parsed = args.parse_args()
    pin = policy.policy_pin()
    if parsed.check_only:
        path = parsed.check_only.resolve()
        policy.require(path.is_relative_to(RUN) and path.name == "api.json.gz", "wrong recovery aggregate")
        reporter().publish(path, check_only=True)
        return
    # The old merger still checks its original canonical validation-tool bytes.
    # Nothing is edited: these must still match the immutable measured copies.
    for name in ("report-api.py", "merge-api-shards.py", "check-api-coverage.py", "json_io.py"):
        policy.require(policy.sha(ROOT / "bench/tools" / name) == policy.sha(TOOLS / name), "canonical measured tool changed")
    policy.require(policy.sha(ROOT / "bench/api-coverage.json") == policy.sha(TOOLS / "api-coverage.json"), "canonical measured inventory changed")
    execution = policy.read(RUN / "execution.json")
    policy.require(execution["status"] == "complete" and not execution["errors"], "incomplete runtime execution")
    shards = [RUN / worker["output"] for worker in execution["workers"]]
    for worker, path in zip(execution["workers"], shards):
        policy.require(policy.sha(path) == worker["sha256"], "original worker bytes changed")
    output = RUN / "merged"
    report = ROOT / "bench-2026-10-17-132653.md"
    policy.require(not output.exists() and not report.exists(), "refusing to overwrite publication")
    orchestration = [RUN / name for name in ("source-before-build.json", "source-inputs.tar.gz", "compiler-input-audit.json", "execution.json", "launcher.py")]
    orchestration += [policy.PIN_PATH, HERE / "policy.py", HERE / "recover.py"]
    result = merger().merge(None, None, shards, output, orchestration, None, RUN / "parallel-plan.json", True)
    reporter().publish(output / "api.json.gz", output, report)
    # Worker journals are intentionally left for canonical success-only cleanup
    # after the repaired publication is independently validated.
    policy.policy_pin()
    receipt = dict(status="published", scope=pin["scope"], policy=policy.publication_receipt(),
                   publication_gate=policy.publication_gate(), raw_sha256=policy.sha(output / "api.json.gz"),
                   ordinary_report_sha256=policy.sha(report), samples=result["samples"], cohorts=result["cohorts"],
                   discarded=result["discarded"], journals="preserved pending validated success-only cleanup")
    destination = policy.PIN_PATH.parent / "recovered.json"
    with destination.open("x") as stream:
        stream.write(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
