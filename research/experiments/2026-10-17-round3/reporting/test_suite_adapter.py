"""Temporary offline data contracts; never build, run or publish measurements."""
import copy
import gzip
import hashlib
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

import suite_adapter as adapter


class SelectedSuiteContracts(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="selected-contract-", dir=Path(__file__).parent)
        self.root = Path(self.temporary.name).resolve()
        self.selected = [["cell", "retained", 100], ["cell", "stable", 100]]

    def tearDown(self):
        self.temporary.cleanup()

    @staticmethod
    def write(path, value):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(json.dumps(value, sort_keys=True, indent=2).encode() + b"\n")

    def fixture(self, trials=1, mutation=None):
        """Assemble a disposable structural fixture, explicitly not IC evidence."""
        suite, bench = self.root / f"fixture-{trials}", adapter.ROOT / "bench"
        merged = suite / "merged"
        merged.mkdir(parents=True)
        names = ("report-api.py", "json_io.py", "check-api-coverage.py", "run-api-shards.py", "merge-api-shards.py")
        sources = {"tools/" + name: (bench / "tools" / name).read_bytes() for name in names}
        sources["api-coverage.json"] = (bench / "api-coverage.json").read_bytes()
        sources["fixture.rs"] = b"// Offline archive contract, never compiled.\n"
        binding = adapter.ROOT / "ver1/crates/cdk-rsx-collections/src/binding"
        for path in [binding.with_suffix(".rs"), *sorted(binding.rglob("*.rs"))]:
            sources["../" + path.relative_to(adapter.ROOT).as_posix()] = path.read_bytes()
        manifest = {path: hashlib.sha256(content).hexdigest() for path, content in sources.items()}
        for name in ("report-api.py", "json_io.py", "check-api-coverage.py"):
            (merged / name).write_bytes(sources["tools/" + name])
        (merged / "api-coverage.json").write_bytes(sources["api-coverage.json"])
        self.write(suite / "source-before-build.json", manifest)
        (suite / "source-manifest.json").write_bytes((suite / "source-before-build.json").read_bytes())
        with tarfile.open(suite / "source-inputs.tar.gz", "w:gz") as archive:
            archived = dict(sources)
            if mutation == "source": archived["fixture.rs"] += b"changed"
            if mutation == "closure": archived["extra.rs"] = b"extra"
            for path, content in archived.items():
                info = tarfile.TarInfo("inputs/" + path.replace("..", "_parent"))
                info.size = len(content)
                archive.addfile(info, io.BytesIO(content))
        inventory = json.loads(sources["api-coverage.json"])
        with adapter.readers(merged):
            checker = adapter.module(merged / "check-api-coverage.py")
        required, known, binding_sources = adapter.FROZEN.inventory_classes(checker, inventory, sources)
        shared = dict(schema_version=1, metric="offline body contract", memory_metric="offline capacity contract",
            fixture="SYNTHETIC OFFLINE FIXTURE", workload="SYNTHETIC OFFLINE FIXTURE", status="complete",
            started_unix_ms=4, finished_unix_ms=6,
            provenance=dict(source_manifest=manifest, runner_sha256="a" * 64, pocketic_sha256="b" * 64,
                            pocketic_version="offline-not-executed", toolchain="offline-not-compiled"))
        cases, samples, shards, artifacts, workers, receipts, dependencies = [], [], [], {}, [], [], {}
        for index, (kind, placement, size) in enumerate(self.selected):
            name = f"{kind}-{placement}"
            wasm = merged / f"artifacts/{name}.wasm"
            wasm.parent.mkdir(exist_ok=True)
            wasm.write_bytes(b"OFFLINE DATA CONTRACT; NOT A WASM BINARY: " + name.encode())
            artifact = dict(path=str(wasm.relative_to(merged)), bytes=wasm.stat().st_size, sha256=adapter.sha(wasm), target="wasm64")
            artifacts[name] = artifact
            worker = dict(id=f"{name}-{size}", role="measurement", kinds=[kind], placements=[placement], sizes=[size], trials=trials)
            workers.append(worker)
            own_cases, own_samples = [], []
            catalog = inventory["case_catalog"][kind]
            if mutation == "missing-catalog-case": catalog = catalog[:-1]
            for entry in catalog:
                case = dict(kind=kind, placement=placement, size=size, operation=entry["operation"], methods=entry["methods"], operations=1, unit="call")
                own_cases.append(case)
                for trial in range(1, trials + 1):
                    memory = dict(wasm_capacity_bytes=1000, stable_capacity_bytes=2000, total_capacity_bytes=3000,
                                  state=dict(entries=1, counters=[["allocated_block_bytes", 500]]))
                    step = dict(verified=True, instructions=100, loop_instructions=50, memory_before=memory,
                                memory_after=memory, request={"fixture_case": entry["operation"]}, output={"fixture_value": 17})
                    own_samples.append(dict(case, trial=trial, verified=True, instructions=100, loop_instructions=50,
                                            messages=1, memory_before=memory, memory_after=memory, steps=[step]))
            coverage = self.case_coverage(own_cases)
            shard = dict(shared, kinds=[kind], placements=[placement], sizes=[size], trials=trials,
                         expected_cases=own_cases, samples=own_samples, coverage=coverage,
                         artifacts={name: dict(artifact, path=f"/offline-fixture/bench/artifacts/api/{name}.wasm")})
            if mutation == "shard-invalid-artifact-path" and index == 0: shard["artifacts"][name]["path"] = ""
            raw = suite / f"workers/worker-{index:04}/api.json"
            self.write(raw, shard)
            receipt = dict(id=worker["id"], role="measurement", status="complete", exit_code=0, pid=100 + index,
                selection={field: worker[field] for field in ("kinds", "placements", "sizes", "trials")},
                output=str(raw.relative_to(suite)), sha256=adapter.sha(raw), samples=len(own_samples),
                started_unix_ms=3, finished_unix_ms=7,
                driver_cleanup=dict(reaped=True, exit_code=0, pid=100 + index), temporary_removed=True,
                server_cleanup=[dict(stopped=True, final_state="gone")])
            receipts.append(receipt)
            archive = merged / f"inputs/shard-{index}/api.json.gz"
            archive.parent.mkdir(parents=True)
            archive.write_bytes(gzip.compress(raw.read_bytes(), mtime=0))
            shards.append(dict(source_path=str(raw), archive_path=str(archive.relative_to(merged)),
                source_encoding="json", archive_encoding="gzip", sha256=adapter.sha(raw), bytes=raw.stat().st_size,
                archive_sha256=adapter.sha(archive), archive_bytes=archive.stat().st_size,
                selected_samples=len(own_samples), selected_cohorts=[[kind, placement, size]],
                original_status="complete", discarded_incomplete_cohorts=[]))
            dep = suite / f"dep-info/{name}.d"
            dep.parent.mkdir(exist_ok=True)
            dep.write_text("fixture.wasm: /offline-fixture/bench/fixture.rs\n")
            dependencies[name] = dict(dep_info_sha256=adapter.sha(dep), inputs=["fixture.rs"])
            cases.extend(own_cases)
            samples.extend(own_samples)
        if mutation == "dep-info": dependencies["cell-retained"]["inputs"] = ["not-in-closure.rs"]
        self.write(suite / "compiler-input-audit.json", dict(missing=[], dependencies=dependencies))
        configuration = dict(kinds=["cell"], placements=["retained", "stable"], sizes=[100], trials=trials)
        plan = dict(schema_version=1, bench_root="/offline-fixture/bench", runner="/offline-fixture/api-runner", runner_sha256="a" * 64,
                    source_manifest_sha256=adapter.sha(suite / "source-before-build.json"), configuration=configuration,
                    artifacts={f"artifacts/api/{name}.wasm": artifact["sha256"] for name, artifact in artifacts.items()}, workers=workers)
        self.write(suite / "parallel-plan.json", plan)
        (suite / "launcher.py").write_bytes(sources["tools/run-api-shards.py"])
        (suite / "merge-api-shards.py").write_bytes(sources["tools/merge-api-shards.py"])
        guard = dict(status="verified", plan_sha256=adapter.sha(suite / "parallel-plan.json"), launcher_sha256=adapter.sha(suite / "launcher.py"),
                     runner_sha256=plan["runner_sha256"], source_manifest_sha256=plan["source_manifest_sha256"],
                     artifacts=plan["artifacts"], source_files=len(manifest))
        execution = dict(status="complete", errors=[], plan_sha256=guard["plan_sha256"], launcher_sha256=guard["launcher_sha256"],
                         started_unix_ms=1, finished_unix_ms=9, before=dict(guard, checked_unix_ms=2),
                         after=dict(guard, checked_unix_ms=8), jobs=8, effective_jobs=2, workers=receipts)
        if mutation == "guard": execution["before"]["unexpected"] = "not permitted"
        if mutation == "driver-cleanup": execution["workers"][0]["driver_cleanup"]["exit_code"] = 1
        if mutation == "server-cleanup": execution["workers"][0]["server_cleanup"][0]["final_state"] = "running"
        self.write(suite / "execution.json", execution)
        host_records = []
        for filename in ("source-before-build.json", "source-inputs.tar.gz", "compiler-input-audit.json", "parallel-plan.json",
                         "launcher.py", "merge-api-shards.py", "execution.json"):
            path = suite / filename
            archived = merged / "orchestration" / filename
            archived.parent.mkdir(exist_ok=True)
            archived.write_bytes(path.read_bytes())
            host_records.append(dict(source_path=str(path), archive_path=str(archived.relative_to(merged)), sha256=adapter.sha(path), bytes=path.stat().st_size))
        matrix_record = next(record for record in host_records if record["source_path"].endswith("/parallel-plan.json"))
        orchestration = dict(source_inputs=shards, host_orchestration_inputs=host_records, selected_cohorts=2,
            selected_samples=len(samples), mandatory_publication_gate=dict(path="bench/tools/report-api.py",
                sha256=manifest["tools/report-api.py"], mode="--check-only"),
            requested_matrix=dict(configuration=configuration, full_default_matrix=False, allow_subset=True, plan=matrix_record))
        data = dict(shared, **configuration, expected_cases=cases, samples=samples, artifacts=artifacts,
                    coverage=self.case_coverage(cases), provenance=dict(shared["provenance"], orchestration=orchestration))
        if mutation == "runner": data["provenance"]["runner_sha256"] = "c" * 64
        if mutation == "scope": orchestration["requested_matrix"]["allow_subset"] = False
        raw_path = merged / "api.json.gz"
        raw_path.write_bytes(gzip.compress(json.dumps(data).encode(), mtime=0))
        # Preserve a valid publication receipt except where the test deliberately
        # supplies an incomplete catalog; the adapter must independently reject it.
        if mutation == "missing-catalog-case":
            summary = dict(status="pass", scope="explicit subset/custom configuration", samples=len(samples), cohorts=2,
                           required_methods_by_kind={"cell": len(required["cell"])})
        else:
            summary = checker.validate_results(data, required, known, inventory, allow_subset=True)
        coverage = dict(summary, input_sha256=adapter.sha(raw_path), inventory_sha256=manifest["api-coverage.json"],
            checker_sha256=manifest["tools/check-api-coverage.py"], json_io_sha256=manifest["tools/json_io.py"],
            checked_source_inputs={"api-coverage.json": manifest["api-coverage.json"], "tools/check-api-coverage.py": manifest["tools/check-api-coverage.py"],
                "tools/json_io.py": manifest["tools/json_io.py"], **{path: manifest[path] for path in binding_sources}})
        published = dict(input_sha256=adapter.sha(raw_path), input_file="api.json.gz", input_encoding="gzip",
            generator_sha256=manifest["tools/report-api.py"], json_io_sha256=manifest["tools/json_io.py"],
            full_default_matrix=False, coverage=coverage, provenance=data["provenance"], artifacts=artifacts)
        self.write(merged / "coverage.json", coverage)
        self.write(merged / "provenance.json", published)
        self.write(merged / "merge-provenance.json", dict(orchestration, aggregate_sha256=adapter.sha(raw_path)))
        if mutation == "actual-worker": (suite / receipts[0]["output"]).write_text("changed after publication")
        if mutation == "journal": (suite / receipts[0]["output"]).with_suffix(".jsonl").write_text("recovery")
        return raw_path

    @staticmethod
    def case_coverage(cases):
        methods = {}
        for case in cases:
            for method in case["methods"]:
                methods.setdefault(method, set()).add(f"{case['kind']}/{case['operation']}")
        return dict(methods={method: sorted(labels) for method, labels in methods.items()}, classifications={})

    def test_one_and_three_trial_selected_suites(self):
        for trials in (1, 3):
            raw = self.fixture(trials)
            data, groups, inventory, evidence = adapter.load_selected(raw, self.selected, trials)
            expected = 2 * len(inventory["case_catalog"]["cell"])
            self.assertEqual(len(groups), expected)
            self.assertEqual(len(data["samples"]), expected * trials)
            self.assertTrue(all(len(rows) == trials for rows in groups.values()))
            self.assertEqual(len([path for path in evidence if path.suffix == ".d"]), 2)

    def test_source_execution_catalog_and_cleanup_rejections(self):
        mutations = {"source": "archived source changed", "closure": "source archive closure", "dep-info": "compiler input closure",
            "guard": "execution guard differs", "runner": "plan runner differs", "scope": "requested matrix/scope",
            "driver-cleanup": "driver cleanup failed", "server-cleanup": "process cleanup failed",
            "missing-catalog-case": "case catalog mismatch", "shard-invalid-artifact-path": "missing artifact path",
            "actual-worker": "actual worker raw hash differs", "journal": "recovery cleanup incomplete"}
        for mutation, message in mutations.items():
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory(dir=self.root) as temporary:
                original = self.root
                self.root = Path(temporary)
                try:
                    raw = self.fixture(mutation=mutation)
                    with self.assertRaisesRegex(ValueError, message): adapter.load_selected(raw, self.selected, 1)
                finally:
                    self.root = original

    def test_profiles_reject_duplicates_omissions_and_nonrectangles(self):
        bad = [self.selected[:1], self.selected + self.selected[:1], self.selected + [["blob", "stable", 100]],
               [["cell", "retained", 101], ["cell", "stable", 101]]]
        for selected in bad:
            with self.subTest(selected=selected), self.assertRaises(ValueError): adapter.profile(selected, 1)
        for trials in (True, 0, 2, 4):
            with self.assertRaises(ValueError): adapter.profile(self.selected, trials)

    def test_archived_shards_survive_removal_of_redundant_raw_originals(self):
        raw = self.fixture()
        suite = raw.parent.parent
        execution = adapter.read_json(suite / "execution.json")
        for worker in execution["workers"]:
            (suite / worker["output"]).unlink()
        data, groups, _, evidence = adapter.load_selected(raw, self.selected, 1)
        self.assertEqual(len(groups), len(data["samples"]))
        self.assertTrue(all(path.is_file() for path in evidence))

    def test_cleanup_rejects_path_escape_and_symlinks_without_deleting(self):
        raw = self.fixture()
        suite = raw.parent.parent
        execution = adapter.read_json(suite / "execution.json")
        external = self.root / "external"
        external.mkdir()
        outside = external / "api.json"
        outside.write_text("must remain")
        (suite / "workers/link").symlink_to(external, target_is_directory=True)
        for output in (str(outside), "../external/api.json", "workers/link/api.json"):
            bad = copy.deepcopy(execution)
            bad["workers"][0]["output"] = output
            with self.assertRaises(ValueError): adapter.worker_cleanup(suite, bad, [])
            self.assertEqual(outside.read_text(), "must remain")


if __name__ == "__main__":
    unittest.main()
