#!/usr/bin/env python3
"""Verify only this archived native evidence; no build, cache or IC access."""
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
ORIGINALS = ROOT / "originals"

def sha(data):
    return hashlib.sha256(data).hexdigest()

def load(path):
    return json.loads(path.read_text())

def counts(receipt):
    passed = failed = filtered = 0
    for line in receipt["test_result_lines"]:
        match = re.search(r"(\d+) passed; (\d+) failed;.*? (\d+) filtered out", line)
        assert match, line
        passed += int(match[1]); failed += int(match[2]); filtered += int(match[3])
    return passed, failed, filtered

def main():
    sums = {}
    for line in (ROOT / "SHA256SUMS").read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert sha((ROOT / name).read_bytes()) == digest, name
        sums[name] = digest
    files = {str(p.relative_to(ROOT)) for p in ROOT.rglob("*") if p.is_file() and p.name != "SHA256SUMS"}
    assert files == set(sums), "Every packet file must be covered"
    manifest = load(ROOT / "copy-manifest.json")
    for row in manifest["copied_files"]:
        data = (ROOT / row["path"]).read_bytes()
        assert len(data) == row["bytes"] and sha(data) == row["sha256"], row["path"]
    omitted = manifest["omitted_source_artifacts"]
    assert len(omitted) == 1 and omitted[0]["path"] == "incomplete-ui-attempt/.lock"
    assert omitted[0]["bytes"] == 0 and omitted[0]["sha256"] == sha(b"")
    pre_index = load(ORIGINALS / "before-fixture-correction-index.json")
    for name, row in pre_index["files"].items():
        if name == omitted[0]["path"]:
            assert row["bytes"] == 0 and row["sha256"] == sha(b"")
        else:
            data = (ORIGINALS / name).read_bytes()
            assert len(data) == row["bytes"] and sha(data) == row["sha256"], name
    before = load(ORIGINALS / "source-before.json")
    after = load(ORIGINALS / "source-after-fixture-correction.json")
    old, new = before["source_files_sha256"], after["source_files_sha256"]
    assert len(old) == len(new) == 599 and set(old) == set(new)
    changed = {name for name in old if old[name] != new[name]}
    assert len(changed) == 26
    rows = after["difference_from_pre_fix"]
    assert changed == {row["path"] for row in rows}
    for row in rows:
        assert row["only_signature_changed"]
        assert row["before_sha256"] == old[row["path"]]
        assert row["after_sha256"] == new[row["path"]]
    assert before["sdk_status"] == after["sdk_status"] == ""
    final_path = ORIGINALS / "integrated-native-qualification.json"
    assert sha(final_path.read_bytes()) == "29368a287473684a0c49a5815ac30d511b70da047f45d1063c6de58e0b249c9d"
    final = load(final_path)
    assert final["passed"] == 140 and final["failed"] == 0
    assert final["compiler_UI_harnesses_omitted"] == 2
    assert final["compiler_UI_fixture_cases_not_claimed"] == 10
    assert sha((ORIGINALS / final["source_snapshot"]).read_bytes()) == final["source_snapshot_sha256"]
    total = 0
    for row in final["effective_final_results"]:
        path = ORIGINALS / row["receipt"]
        assert sha(path.read_bytes()) == row["receipt_sha256"]
        receipt = load(path)
        assert receipt["exit_code"] == 0 and not receipt.get("resource_stop")
        passed, failed, filtered = counts(receipt)
        assert (passed, failed, filtered) == (row["passed"], row["failed"], row["filtered_harnesses"])
        assert sha((ORIGINALS / path.with_suffix(".log").name).read_bytes()) == receipt["log_sha256"]
        total += passed
    assert total == 140
    prior = load(ORIGINALS / "before-fixture-correction.json")
    assert (prior["passed"], prior["failed"]) == (108, 9)
    p = f = 0
    for row in prior["phase_results"]:
        path = ORIGINALS / row["receipt"]
        assert sha(path.read_bytes()) == row["receipt_sha256"]
        receipt = load(path)
        passed, failed, _ = counts(receipt)
        assert (passed, failed) == (row["passed"], row["failed"])
        assert sha((ORIGINALS / path.with_suffix(".log").name).read_bytes()) == receipt["log_sha256"]
        p += passed; f += failed
    assert (p, f) == (108, 9)
    failure_count = 0
    inventory = load(ORIGINALS / "rrt-fixture-failure-inventory.json")
    for phase in inventory:
        text = (ORIGINALS / (phase["phase"] + ".log")).read_text()
        failures = set(re.findall(r"^test (.+) \.\.\. FAILED$", text, re.MULTILINE))
        assert failures == {row["test"] for row in phase["failures"]}
        blocks = re.split(r"^---- (\S+) stdout ----\n", text, flags=re.MULTILINE)
        found = set()
        for i in range(1, len(blocks), 2):
            name, block = blocks[i], blocks[i + 1]
            pair = re.search(r'^  left: (".*")\n right: (".*")$', block, re.MULTILINE)
            if pair is None:
                continue
            left, right = map(json.loads, pair.groups())
            normalize = lambda value: re.sub(r"const SIGNATURE:Option<\[u8;32\]>=Some\(\[[^\]]*\]\);", "<SIGNATURE>", value)
            assert normalize(left) == normalize(right), name
            found.add(name)
        assert found == failures
        failure_count += len(found)
    assert failure_count == 9
    for family in ["rrt", "rrts", "hrrt"]:
        data = (ORIGINALS / (family + "-Cargo.lock")).read_bytes()
        assert sha(data) == old[family + "/Cargo.lock"] == new[family + "/Cargo.lock"]
    regenerated = load(ROOT / "fixture-regeneration/regenerated.json")
    checked = load(ROOT / "fixture-regeneration/checked.json")
    noble = load(ROOT / "fixture-regeneration/independent-noble.json")
    assert regenerated["mode"] == "regenerate" and checked["mode"] == "check"
    assert regenerated["signature_only_required"] and checked["signature_only_required"]
    assert len(regenerated["fixtures"]) == len(checked["fixtures"]) == noble["checked"] == 26
    check_rows = {row["output"]: row for row in checked["fixtures"]}
    noble_rows = {row["output"]: row for row in noble["rows"]}
    assert set(check_rows) == set(noble_rows) == changed
    assert {family: sum(row["family"] == family for row in regenerated["fixtures"]) for family in ["rrt", "rrts"]} == {"rrt": 13, "rrts": 13}
    for row in regenerated["fixtures"]:
        name = row["output"]
        check = check_rows[name]
        assert row["signature_only"] and check["signature_only"]
        assert row["before_sha256"] == old[name] and row["after_sha256"] == new[name]
        assert check["before_sha256"] == check["after_sha256"] == new[name]
        assert row["source_map_sha256"] == check["source_map_sha256"]
        assert row["inputs"] == check["inputs"]
        for source_name, item in zip([row["document"], row["bindings"]], row["inputs"]):
            assert item["sha256"] == old[source_name] == new[source_name]
        match = re.search(r"Some\(\[([0-9, ]+)\]\)", row["new_signature"])
        assert match
        signature = bytes(json.loads("[" + match[1] + "]"))
        assert signature.hex() == noble_rows[name]["signatureHex"]
    retirement = load(ORIGINALS / "cache-retirement-final.json")
    assert retirement["remaining_cache_exists"] is False and retirement["prior_proof_files_modified"] is False
    print(json.dumps({"packet_files_verified": len(sums), "exact_original_copies_verified": len(manifest["copied_files"]), "pre_fix_passed": 108, "pre_fix_signature_only_failures_verified": failure_count, "corrected_effective_passed": total, "corrected_failures": 0, "source_inventory_files": 599, "only_fixture_SIGNATURE_changes": len(changed), "owner_CLI_and_independent_Noble_outputs": 26, "compiler_UI_harnesses_not_claimed": 2, "builds_cache_reads_or_IC_calls": 0}, indent=2))

if __name__ == "__main__":
    main()
