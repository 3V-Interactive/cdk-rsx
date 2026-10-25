"""Read only the pinned 132653 publication successor through its frozen reader.

The measured source manifest, shards and runtime identities retain their original
meaning. Only the reviewed checker/catalog publication lineage is substituted;
all source, compiler, sample, artifact and cleanup checks remain in the adapter.
"""
from pathlib import Path
import hashlib
from types import ModuleType

import policy


SOURCE = Path(__file__).resolve().parent.parent / "reporting/suite_adapter.py"
SOURCE_SHA256 = "d8991dd51debf6b6603d53443a8ac95a34f923103dc2dc9a15693d623d176e55"


def _reader():
    original = SOURCE.read_bytes()
    if hashlib.sha256(original).hexdigest() != SOURCE_SHA256:
        raise ValueError("frozen round8 archive reader changed")
    source = original.decode("utf-8")
    substitutions = (
        (
            "    raw_path = Path(raw_path).resolve()\n",
            "    raw_path = Path(raw_path).resolve()\n"
            "    policy.policy_pin()\n"
            "    require(raw_path == Path(policy.RUN).resolve() / 'merged/api.json.gz',\n"
            "            'publication successor is restricted to pinned 132653')\n",
        ),
        (
            "    published, coverage, inventory = (read_json(directory / name) for name in files[:3])\n",
            "    published, coverage, inventory = (read_json(directory / name) for name in files[:3])\n"
            "    policy.check_coverage_extension(coverage)\n",
        ),
        (
            "        data = load_json(raw_path)\n",
            "        data = load_json(raw_path)\n"
            "        policy.verify_raw_identity(data)\n",
        ),
        (
            '            require(digest == manifest[relative], f"archived tool/catalog differs from source manifest: {filename}")\n',
            '            require(policy.allowed_publication_hash(relative, manifest[relative], digest),\n'
            '                    f"archived tool/catalog differs from pinned publication lineage: {filename}")\n',
        ),
        (
            '        require(orchestration["mandatory_publication_gate"] == dict(path="bench/tools/report-api.py",\n'
            '                sha256=published["generator_sha256"], mode="--check-only"), "publication gate differs")\n',
            '        require(orchestration["mandatory_publication_gate"] == policy.publication_gate(),\n'
            '                "publication successor gate differs")\n'
            '        require(orchestration.get("publication_policy_successor") == policy.publication_receipt(),\n'
            '                "publication successor receipt differs")\n',
        ),
        (
            "        required, known, binding_sources = FROZEN.inventory_classes(checker, inventory, sources)\n",
            "        required, known, binding_sources = policy.inventory_classes(checker, inventory, sources)\n",
        ),
    )
    for before, after in substitutions:
        if source.count(before) != 1:
            raise ValueError("frozen archive-reader substitution is not unique")
        source = source.replace(before, after, 1)
    reader = ModuleType("round8_publication_successor_reader")
    # The frozen adapter also uses __file__ for its disposable binding-source
    # scan: keep it beside this successor, outside historical experiment files.
    reader.__file__ = str(Path(__file__).resolve())
    reader.policy = policy
    exec(compile(source, str(SOURCE), "exec"), reader.__dict__)
    return reader


ADAPTER = _reader()


def load_selected(raw_path, cohorts, trials):
    """Return the original reader's result plus this publication-lineage evidence."""
    data, groups, inventory, evidence = ADAPTER.load_selected(raw_path, cohorts, trials)
    evidence.extend((SOURCE, Path(policy.__file__).resolve(), Path(policy.PIN_PATH).resolve(),
                     Path(__file__).resolve().with_name("recover.py")))
    return data, groups, inventory, sorted(set(evidence))
