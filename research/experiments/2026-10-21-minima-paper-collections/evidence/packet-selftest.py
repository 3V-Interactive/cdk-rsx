#!/usr/bin/env python3
"""Small independent packaging fixtures; no guest builds or benchmark runs."""
import base64
import copy
import gzip
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("packet", HERE / "packet.py")
packet = importlib.util.module_from_spec(spec)
spec.loader.exec_module(packet)


with tempfile.TemporaryDirectory(prefix=".packet-selftest-", dir=HERE) as scratch:
    root = Path(scratch)
    shutil.copyfile(HERE / "packet.py", root / "packet.py")
    objects = root / "objects"; objects.mkdir()
    builder = packet.Builder(objects)
    plain = root / "plain.dat"; plain.write_bytes(bytes(range(256)))
    builder.add(plain, "plain.dat")
    content = b"fixed source\x00\xff"
    archive = {"format": "fixture", "files": [{"path": "src/\u03b1.rs", "bytes": len(content),
        "sha256": hashlib.sha256(content).hexdigest(),
        "contents_base64": base64.b64encode(content).decode()}]}
    source = root / "test.source-archive.json.gz"
    source.write_bytes(gzip.compress(packet.encoded(archive), compresslevel=9, mtime=0))
    builder.add(source, "test.source-archive.json.gz")
    trace = root / "trace.json.gz"
    trace.write_bytes(gzip.compress(b'{"modules":{"same":[1,2,3]},"charge_rules":[4,5],"logical_executions":[6]}', compresslevel=6, mtime=0))
    builder.add(trace, "trace.json.gz")
    assert [row["encoding"] for row in builder.rows] == ["identity", "source-archive-gzip", "gzip-parts"]
    index = {"format": "minima-papers-evidence-v1", "runRoles": {"selected": ["fixture"], "control": [], "partial": []}, "files": builder.rows,
        "objects": [{"sha256": key, "bytes": size} for key, size in sorted(builder.object_sizes.items())]}

    def write_packet(document, corrupt_object=False):
        encoded = packet.encoded(document)
        with tarfile.open(root / "test.tar.xz", "w:xz") as output:
            def add(name, data):
                info = tarfile.TarInfo(name); info.size = len(data)
                output.addfile(info, io.BytesIO(data))
            add("index.json", encoded)
            for pos, row in enumerate(document["objects"]):
                data = (objects / row["sha256"]).read_bytes()
                if corrupt_object and pos == 0:
                    data = bytes([data[0] ^ 1]) + data[1:]
                add("objects/" + row["sha256"], data)
        summary = {key: document[key] for key in ["format", "runRoles"]}
        summary.update(archive="test.tar.xz", archiveSha256=packet.digest(root / "test.tar.xz"),
            indexSha256=hashlib.sha256(encoded).hexdigest(), logicalFiles=len(document["files"]), objects=len(document["objects"]))
        (root / "test.json").write_text(json.dumps(summary))

    checks = []
    def check(name, success):
        result = subprocess.run([sys.executable, "-B", "packet.py", "verify", "--sidecar", "test.json"],
            cwd=root, capture_output=True, text=True)
        assert (result.returncode == 0) == success, (name, result.stdout, result.stderr)
        checks.append({"name": name, "status": "PASS", "accepted": success})

    write_packet(index); check("portable exact identity/source-gzip/trace-parts roundtrip", True)
    data = (root / "test.tar.xz").read_bytes()
    (root / "test.tar.xz").write_bytes(data[:-1] + bytes([data[-1] ^ 1]))
    check("outer archive corruption rejected", False)
    write_packet(index, corrupt_object=True); check("resigned archive with corrupt byte object rejected", False)
    bad = copy.deepcopy(index); bad["files"][0]["bytes"] += 1
    write_packet(bad); check("wrong reconstructed logical size rejected", False)
    bad = copy.deepcopy(index); bad["files"][0]["path"] = "../../outside"
    write_packet(bad); check("unsafe logical path rejected", False)
    bad = copy.deepcopy(index); bad["files"][2]["gzipLevel"] = 0
    write_packet(bad); check("wrong gzip recipe rejected", False)
    (root / "preparing.json").write_text(json.dumps({"format": "minima-papers-publication-plan-v1",
        "state": "PREPARING", "sourceFreeze": None, "resultsRoot": "."}))
    result = subprocess.run([sys.executable, "-B", "packet.py", "build", "--plan", "preparing.json"],
        cwd=root, capture_output=True, text=True)
    assert result.returncode != 0 and "final source/results freeze" in result.stderr
    checks.append({"name": "PREPARING plan cannot assemble publication", "status": "PASS", "accepted": False})
    print(json.dumps({"status": "PASS", "verifierSha256": packet.digest(HERE / "packet.py"),
        "zlib": packet.zlib.ZLIB_RUNTIME_VERSION, "checks": checks}, indent=2))
