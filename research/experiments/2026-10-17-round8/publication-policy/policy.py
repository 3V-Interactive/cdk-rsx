"""Exact publication-only lineage for the completed, rejected hint132653 screen."""
from pathlib import Path
from types import ModuleType
import hashlib
import json
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RUN = ROOT / "bench/results/2026-10-17-132653"
PIN_PATH = ROOT / "research/artifacts/2026-10-17-round8/hash-hint/publication-recovery/recovery-pin.json"
PIN_SHA = "2e08e040440553233c92dab568d4a784f423df7b0286accfa9e9a0ff35f84341"
METHODS = {"HashMap::expected_len", "HashMap::set_expected_len"}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    return json.loads(Path(path).read_text())


def module(path, source=None, logical_path=None, **globals):
    result = ModuleType("hint132653_" + Path(path).stem.replace("-", "_"))
    result.__file__ = str(logical_path or path)
    result.__dict__.update(globals)
    exec(compile(source or Path(path).read_bytes(), str(path), "exec"), result.__dict__)
    return result


def policy_pin():
    require(sha(PIN_PATH) == PIN_SHA, "132653 recovery pin changed")
    pin = read(PIN_PATH)
    require(ROOT / pin["run"] == RUN and set(pin["policy_methods"]) == METHODS,
            "recovery scope differs")
    for name, digest in pin["inputs"].items():
        require(sha(ROOT / name) == digest, "frozen recovery input changed: " + name)
    return pin


def publication_receipt():
    return {"path": str(PIN_PATH.relative_to(ROOT)), "sha256": PIN_SHA,
            "scope": "132653 only; two native-covered policy methods outside ordinary timing; dedicated timings pending"}


def publication_gate():
    path = HERE / "recover.py"
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path), "mode": "--check-only"}


def allowed_publication_hash(relative, measured_sha, publication_sha):
    pin = read(PIN_PATH)
    pair = pin["policy_inputs"].get(relative)
    if pair:
        return (measured_sha, publication_sha) == (pair["measured_sha256"], pair["publication_sha256"])
    manifest = read(RUN / "source-before-build.json")
    return measured_sha == publication_sha == manifest.get(relative)


def check_coverage_extension(coverage):
    require(coverage.get("publication_policy_successor") == publication_receipt(),
            "missing exact publication-policy receipt")
    require(coverage.get("ordinary_untimed_policy_methods") == sorted(METHODS),
            "policy methods incorrectly included in ordinary timing")


def verify_raw_identity(data):
    pin = read(PIN_PATH)
    manifest = read(RUN / "source-before-build.json")
    require(sha(RUN / "source-before-build.json") == pin["source_manifest_sha256"], "measured source identity changed")
    require(data["provenance"]["source_manifest"] == manifest, "raw measured source was rewritten")
    require({k: v for k, v in data["provenance"].items() if k not in {"source_manifest", "orchestration"}} == pin["runtime"],
            "raw runtime identity differs")
    require({k: data[k] for k in pin["configuration"]} == pin["configuration"], "recovery matrix differs")
    require({f"artifacts/api/{k}.wasm": v["sha256"] for k, v in data["artifacts"].items()} == pin["artifacts"],
            "measured artifacts differ")


def inventory_classes(checker, inventory, sources):
    """Original declaration closure plus the exact, reviewed policy classification."""
    pin = read(PIN_PATH)
    require(inventory == read(ROOT / pin["policy_inputs"]["api-coverage.json"]["publication_path"]),
            "publication inventory is not the exact reviewed successor")
    old = read(HERE / "measured-tools/api-coverage.json")
    require(inventory["case_catalog"] == old["case_catalog"] and inventory["full_suite"] == old["full_suite"],
            "ordinary timed catalog changed")
    binding = "../ver1/crates/cdk-rsx-collections/src/binding"
    selected = {path: content for path, content in sources.items()
                if path == binding + ".rs" or path.startswith(binding + "/") and path.endswith(".rs")}
    require(selected, "missing archived bindings")
    with tempfile.TemporaryDirectory(prefix="hint-policy-bindings-", dir=HERE) as temporary:
        checker.ROOT = Path(temporary)
        checker.BINDING = checker.ROOT / binding.removeprefix("../")
        for name, content in selected.items():
            path = checker.ROOT / name.removeprefix("../")
            require(path.resolve().is_relative_to(checker.ROOT), "binding path escapes archive")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        declarations = checker.source_inventory()
    require(declarations == inventory["source_declarations"], "archived declarations differ from exact policy successor")
    require([row for row in declarations if row not in old["source_declarations"]]
            == [row for row in declarations if row["method"] in METHODS], "unexpected source declaration addition")
    require(all(row in declarations for row in old["source_declarations"]), "source declaration removed")
    require(inventory["methods"][:-2] == old["methods"] and {row["method"] for row in inventory["methods"][-2:]} == METHODS,
            "existing method classification changed")
    required, known = {kind: set() for kind in checker.KINDS}, set()
    for entry in inventory["methods"]:
        method, category = entry["method"], entry["category"]
        require(method not in known, "duplicate method")
        known.add(method)
        if category == "configuration_policy":
            require(method in METHODS and entry["kinds"] == ["hash-map"]
                    and entry["timing_scope"] == "outside_ordinary_matrix", "unexpected policy exclusion")
        elif category == "capability_projection":
            require(method == "Collection::bind", "unexpected projection exclusion")
        else:
            require(category in {"timed_scoped", "timed_constructor", "composition"}, "unknown category")
            for kind in entry["kinds"]:
                required[kind].add(method)
    require({row["method"] for row in declarations} <= known, "unclassified declaration")
    return required, known, selected
