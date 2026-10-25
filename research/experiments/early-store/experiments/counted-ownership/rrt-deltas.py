#!/usr/bin/env python3
"""Native RRT net-delta frequency diagnostic; instrumented time is not performance."""
import argparse, collections, gzip, hashlib, json, os, subprocess, time
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def snapshot(root):
    paths = set()
    for directory in ["ver1/crates", "rrt/crates", "rrt/research/experiments/owning-degree-probe"]:
        paths.update(p for p in (root / directory).rglob("*")
                     if p.is_file() and p.suffix in {".rs", ".toml", ".lock", ".json"})
    paths.update(root / p for p in ["ver1/rust-toolchain.toml", "ver1/.cargo/config.toml", "ver1/tools/env.sh"])
    return {str(p.relative_to(root)): p.read_text() for p in sorted(paths)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--target", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root, out = args.root.resolve(), args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    source = root / "ver1/crates/cdk-rsx-store/src/retained.rs"
    before = snapshot(root)
    original = source.read_text()
    needle = "        for &(id, delta) in &self.0[..distinct] {\n            for _ in 0..delta {"
    insertion = '''        #[cfg(ownership_delta_probe)]
        {
            // Net logical publications only; no extra Store reads/mutations.
            // Zero entries preserve visibility of cancellation, without a time claim.
            std::eprintln!("OWNERSHIP_BATCH\\t{}\\t{}", self.0.len(), distinct);
            for &(_, delta) in &self.0[..distinct] {
                std::eprintln!("OWNERSHIP_DELTA\\t{}", delta);
            }
        }
'''
    assert original.count(needle) == 1
    patched = original.replace(needle, insertion + needle)
    originals = {source: original}
    patches = {source: patched}
    # The old domain fixtures call their optional full-graph observer directly.
    # Keep all domain operations/assertions and existing stats reads; replace only
    # that diagnostic output with a local label/no-op observer.
    observer = '''
mod probe {
    pub fn begin(label: &str) { eprintln!("OWNERSHIP_CASE\\t{label}"); }
    pub fn checkpoint(_: &str, _: &cdk_rsx_store::storage::Stats) {}
}
'''
    for name in ["workflows", "parallel", "reactor"]:
        fixture = root / f"rrt/research/experiments/owning-degree-probe/src/bin/{name}.rs"
        text = fixture.read_text()
        assert "cdk_rsx_store::graph_degree_probe::" in text
        originals[fixture] = text
        patches[fixture] = text.replace("cdk_rsx_store::graph_degree_probe::", "probe::") + observer
    receipt = {"scope": __doc__, "baseline_revision": subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=root, text=True).strip(),
        "target": str(args.target.resolve()), "runs": [],
        "boundaries": ["Source-derived native RRT domain fixtures, not the Fourcans workload frequency.",
                       "ReferenceChanges native publication only; direct Store/Object edges are excluded.",
                       "Elapsed values printed by instrumented fixtures are not performance results.",
                       "No mutation, extra Store metadata reads, or production diagnostic API added."]}
    (out / "source-before.json.gz").write_bytes(gzip.compress(json.dumps(before, sort_keys=True).encode(), mtime=0))
    for path, text in patches.items():
        path.write_text(text)
    try:
        instrumented = snapshot(root)
        (out / "source-instrumented.json.gz").write_bytes(gzip.compress(json.dumps(instrumented, sort_keys=True).encode(), mtime=0))
        patch = subprocess.check_output(["git", "diff", "--", *[str(path.relative_to(root)) for path in patches]], cwd=root)
        (out / "instrumentation.patch").write_bytes(patch)
        env = dict(os.environ, CARGO_TARGET_DIR=str(args.target.resolve()), CARGO_BUILD_JOBS="16",
                   CARGO_INCREMENTAL="0", CARGO_UNSTABLE_CHECKSUM_FRESHNESS="true", CARGO_BUILD_FINGERPRINT="content",
                   RUSTFLAGS="--cfg ownership_delta_probe --check-cfg=cfg(ownership_delta_probe)")
        command = ["cargo", "build", "--manifest-path", "rrt/research/experiments/owning-degree-probe/Cargo.toml",
                   "--bins", "--locked", "--offline", "--message-format=json"]
        started = time.monotonic()
        with (out / "build.jsonl").open("w") as stdout, (out / "build.log").open("w") as stderr:
            subprocess.run(command, cwd=root, env=env, stdout=stdout, stderr=stderr, check=True)
        receipt["build_seconds"] = time.monotonic() - started
        receipt["build_command"] = command
        assert instrumented == snapshot(root)
        artifacts = [json.loads(line) for line in (out / "build.jsonl").read_text().splitlines() if line.startswith("{")]
        binaries = {}
        for name in ["workflows", "parallel", "reactor"]:
            artifact = next(row for row in artifacts if row.get("reason") == "compiler-artifact"
                            and row.get("executable") and row["target"]["name"] == name)
            data = Path(artifact["executable"]).read_bytes()
            binary = out / name
            binary.write_bytes(data)
            binary.chmod(0o755)
            binaries[name] = binary
        for name, tail in [("workflows", ["16", "8", "1"]), ("parallel", []), ("reactor", [])]:
            command = [str(binaries[name]), *tail]
            with (out / f"{name}.stdout").open("w") as stdout, (out / f"{name}.tsv").open("w") as stderr:
                subprocess.run(command, cwd=root, env=env, stdout=stdout, stderr=stderr, check=True)
            hist = collections.Counter()
            raw_occurrences = batches = distinct_entries = 0
            for line in (out / f"{name}.tsv").read_text().splitlines():
                values = line.split("\t")
                if values[0] == "OWNERSHIP_BATCH":
                    batches += 1
                    raw_occurrences += int(values[1])
                    distinct_entries += int(values[2])
                elif values[0] == "OWNERSHIP_DELTA":
                    hist[int(values[1])] += 1
            assert sum(hist.values()) == distinct_entries and batches > 0
            receipt["runs"].append({"fixture": name, "command": command, "exit_code": 0,
                                    "binary_sha256": sha(binaries[name].read_bytes()),
                                    "raw_reference_occurrences": raw_occurrences, "batches": batches,
                                    "net_entries_including_zero": distinct_entries,
                                    "signed_net_delta_histogram": dict(sorted(hist.items())),
                                    "nonzero_entries": sum(n for k, n in hist.items() if k),
                                    "entries_abs_gt_one": sum(n for k, n in hist.items() if abs(k) > 1)})
        assert instrumented == snapshot(root)
        receipt["instrumented_sources_unchanged"] = True
        receipt["passed"] = True
    finally:
        assert all(path.read_text() == text for path, text in patches.items()), "Refusing to overwrite an unexpected concurrent source change"
        for path, text in originals.items():
            path.write_text(text)
        receipt["baseline_sources_restored"] = snapshot(root) == before
        (out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    assert receipt["baseline_sources_restored"]
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
