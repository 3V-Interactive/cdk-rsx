#!/usr/bin/env python3
"""Lossless Minima paper evidence publication; no guest builds or benchmark runs."""
import argparse
import base64
import gzip
import hashlib
import io
import itertools
import json
import lzma
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import struct
import tarfile
import tempfile
import zlib

if not __debug__:
    raise RuntimeError("verification requires Python assertions; do not use -O")

HERE = Path(__file__).resolve().parent
FORBIDDEN = "game_of_compute_and_memory.md"
CHUNK = 1024 * 1024
EXCLUDED_DIRECTORIES = {"target", "targets", "tmp", "node_modules", ".git", ".cargo-home", "cargo-home", ".rustup", "rustup", ".cache", "__pycache__"}


def excluded_directory(name):
    return name in EXCLUDED_DIRECTORIES or name.startswith(("target-", "cargo-home-", ".cargo-home-"))


def digest(path):
    if path.name == FORBIDDEN:
        raise ValueError("excluded user file")
    result = hashlib.sha256()
    with path.open("rb") as stream:
        while data := stream.read(CHUNK):
            result.update(data)
    return result.hexdigest()


def encoded(value):
    return json.dumps(value, separators=(",", ":")).encode()


def gzip_stream(chunks, header, level):
    yield bytes.fromhex(header)
    compressor = zlib.compressobj(level, zlib.DEFLATED, -15)
    crc = length = 0
    for data in chunks:
        crc = zlib.crc32(data, crc)
        length += len(data)
        if output := compressor.compress(data):
            yield output
    yield compressor.flush()
    yield struct.pack("<II", crc, length & 0xffffffff)


def file_chunks(path):
    with path.open("rb") as stream:
        while data := stream.read(CHUNK):
            yield data


def source_chunks(recipe, objects):
    yield b"{"
    for index, (key, value) in enumerate(recipe["fields"]):
        if index:
            yield b","
        yield encoded(key) + b":"
        if key != "files":
            yield encoded(value)
            continue
        yield b"["
        for row_index, row in enumerate(value):
            if row_index:
                yield b","
            if PurePosixPath(row["path"]).name == FORBIDDEN:
                raise ValueError("excluded user file in source recipe")
            yield (b'{"path":' + encoded(row["path"]) + b',"bytes":' + str(row["bytes"]).encode()
                   + b',"sha256":' + encoded(row["sha256"]) + b',"contents_base64":"')
            # A multiple of three makes every independently encoded chunk final.
            with (objects / row["sha256"]).open("rb") as stream:
                while data := stream.read(3 * 262144):
                    yield base64.b64encode(data)
            yield b'"}'
        yield b"]"
    yield b"}"


def logical_chunks(row, objects):
    if row["encoding"] == "identity":
        return file_chunks(objects / row["object"])
    if row["encoding"] == "gzip":
        chunks = file_chunks(objects / row["object"])
    elif row["encoding"] == "gzip-parts":
        chunks = itertools.chain.from_iterable(file_chunks(objects / part) for part in row["parts"])
    elif row["encoding"] == "source-archive-gzip":
        recipe = json.loads((objects / row["recipe"]).read_text())
        chunks = source_chunks(recipe, objects)
    else:
        raise ValueError("unknown evidence encoding")
    return gzip_stream(chunks, row["gzipHeader"], row["gzipLevel"])


class Builder:
    def __init__(self, staging):
        self.objects = staging
        self.rows = []
        self.by_source_hash = {}
        self.external = []
        self.object_sizes = {}

    def put(self, data):
        checksum = hashlib.sha256(data).hexdigest()
        path = self.objects / checksum
        if not path.exists():
            path.write_bytes(data)
        self.object_sizes[checksum] = len(data)
        return checksum

    def add(self, source, logical):
        if source.name == FORBIDDEN:
            raise ValueError("excluded user file")
        checksum = digest(source)
        row = dict(self.by_source_hash.get(checksum, {}))
        row.update(path=logical, bytes=source.stat().st_size, sha256=checksum)
        if "encoding" not in row:
            if source.name.endswith(".source-archive.json.gz"):
                with gzip.open(source, "rt") as stream:
                    archive = json.load(stream)
                for item in archive["files"]:
                    if PurePosixPath(item["path"]).name == FORBIDDEN:
                        raise ValueError("excluded user file in source archive")
                    content = base64.b64decode(item.pop("contents_base64"), validate=True)
                    assert len(content) == item["bytes"] and self.put(content) == item["sha256"]
                recipe = {"format": "source-archive-recipe-v1", "fields": list(archive.items())}
                row.update(encoding="source-archive-gzip", recipe=self.put(encoded(recipe)), gzipLevel=9)
            elif source.suffix == ".gz":
                with gzip.open(source, "rb") as stream:
                    raw = stream.read()
                # IC trace snapshots repeat a large immutable module catalog
                # and pricing rules. Cut exact raw byte slices at frozen JSON
                # field markers; never parse/re-serialize or alter trace bytes.
                module_key = b'"modules":'
                rules_key = b',"charge_rules":'
                following_key = b',"logical_executions":'
                start = raw.find(module_key) + len(module_key)
                rules = raw.find(rules_key, start)
                following = raw.find(following_key, rules + len(rules_key))
                if start >= len(module_key) and rules >= start and following > rules:
                    cuts = (0, start, rules, rules + len(rules_key), following, len(raw))
                    parts = [self.put(raw[left:right]) for left, right in zip(cuts, cuts[1:])]
                    row.update(encoding="gzip-parts", parts=parts, gzipLevel=6)
                else:
                    row.update(encoding="gzip", object=self.put(raw), gzipLevel=6)
            else:
                row.update(encoding="identity", object=self.put(source.read_bytes()))
            if row["encoding"] != "identity":
                with source.open("rb") as stream:
                    header = stream.read(10)
                assert header[:3] == b"\x1f\x8b\x08" and header[3] == 0, "gzip header requires explicit support"
                row["gzipHeader"] = header.hex()
                # JSON metadata uses Python gzip level 9; trace gzip uses level 6.
                candidates = [row["gzipLevel"], 9, 6]
                for level in dict.fromkeys(candidates):
                    row["gzipLevel"] = level
                    check = hashlib.sha256()
                    for data in logical_chunks(row, self.objects):
                        check.update(data)
                    if check.hexdigest() == checksum:
                        break
                else:
                    raise ValueError(f"gzip exact roundtrip failed: {source}")
            self.by_source_hash[checksum] = dict(row)
        self.rows.append(row)

    def tree(self, source, prefix, allow, extra_excluded=()):
        for directory, children, files in os.walk(source, followlinks=False):
            children[:] = sorted(name for name in children if not excluded_directory(name) and (Path(directory) / name).relative_to(source).parts[0] not in extra_excluded)
            for name in sorted(files):
                path = Path(directory) / name
                if name != FORBIDDEN and not path.is_symlink() and allow(path):
                    self.add(path, str(PurePosixPath(prefix) / path.relative_to(source).as_posix()))


TEXT_SUFFIXES = {".md", ".txt", ".json", ".jsonl", ".ndjson", ".gz", ".log", ".c", ".cpp", ".rs", ".h", ".py", ".csv", ".toml", ".lock", ".sha256", ".mjs", ".js", ".ts", ".sh", ".patch"}


def allow_note(path):
    if path.name == FORBIDDEN or path.suffix in {".pdf", ".hpp", ".so", ".wasm", ".jar"}:
        return False
    if "session" in path.parts and path.name not in {"receipt.json", "computation-catalog.json", "shutdown.json"}:
        return False
    return path.suffix in TEXT_SUFFIXES or path.name in {"LICENSE", "NOTICE", "SHA256SUMS"}


def read_plan(args):
    plan_path = HERE / args.plan
    plan = json.loads(plan_path.read_text())
    if plan["format"] != "minima-papers-publication-plan-v1":
        raise ValueError("unknown publication plan")
    results = (HERE / plan["resultsRoot"]).resolve()
    return plan_path, plan, results


def selected_notes(plan, results):
    for row in plan["notes"]:
        source = results / row["source"]
        for directory, children, files in os.walk(source, followlinks=False):
            children[:] = sorted(name for name in children if not excluded_directory(name) and (Path(directory) / name).relative_to(source).parts[0] not in row["exclude"])
            for name in sorted(files):
                path = Path(directory) / name
                if not path.is_symlink() and allow_note(path):
                    yield path, str(PurePosixPath(row["prefix"]) / path.relative_to(source).as_posix())
    for name in plan["extraNotes"]:
        path = results / name
        if path.name == FORBIDDEN or path.is_symlink():
            raise ValueError("invalid explicit note")
        yield path, "notes/" + name
    for path in sorted(results.glob("*.log")):
        yield path, "logs/root/" + path.name
    cleanup = results / "old-private-binary-cleanup.json"
    if cleanup.exists():
        yield cleanup, "notes/old-private-binary-cleanup.json"


def inventory(args):
    _, plan, results = read_plan(args)
    files = [{"source": str(source.relative_to(results)), "path": logical,
              "bytes": source.stat().st_size, "sha256": digest(source)}
             for source, logical in selected_notes(plan, results)]
    print(json.dumps({"status": "PREPARATION_INVENTORY", "planState": plan["state"],
        "scope": "Selected notes and licenses only; no actual qualification or archive is implied.",
        "files": files, "totalBytes": sum(row["bytes"] for row in files)}, indent=2))


def artifacts(value):
    if isinstance(value, dict):
        if "manifestPath" in value:
            yield value
        else:
            for nested in value.values():
                yield from artifacts(nested)
    elif isinstance(value, list):
        for nested in value:
            yield from artifacts(nested)


def build(args):
    plan_path, plan, results = read_plan(args)
    if plan["state"] != "FROZEN" or not plan["sourceFreeze"]:
        raise ValueError("publication requires the explicit final source/results freeze")
    roles = {role: [row["name"] for row in plan["runs"] if row["role"] == role]
             for role in ("selected", "control", "partial")}
    if not roles["selected"] or sum(map(len, roles.values())) != len(plan["runs"]):
        raise ValueError("one or more selected runs and explicit roles are required")
    for row in plan["runs"]:
        if row["role"] == "partial":
            continue
        path = results / row["name"] / row.get("resultFile", "result.json")
        if json.loads(path.read_text())["status"] != "PASS" or digest(path) != row["resultSha256"]:
            raise ValueError("run is not the frozen complete PASS result")
        if not row["audits"]:
            raise ValueError("selected/control run has no independent audit")
        for audit in row["audits"]:
            value = json.loads((results / audit["path"]).read_text())
            if value["status"] != "PASS":
                raise ValueError("independent audit is not PASS")
            if audit.get("resultHashField") and value[audit["resultHashField"]] != row["resultSha256"]:
                raise ValueError("audit/result identity mismatch")
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*\.tar\.xz", plan["archive"]):
        raise ValueError("invalid archive name")
    output, sidecar = HERE / plan["archive"], HERE / "packet.json"
    if output.exists() or sidecar.exists():
        raise FileExistsError("refusing to replace published evidence")
    with tempfile.TemporaryDirectory(prefix=".objects-", dir=HERE) as scratch:
        packet = Builder(Path(scratch))
        for name in ("packet.py", "packet-selftest.py", "packet-selftest.json", "native-checkpoint.json", "native-final.json", "notes-preparation.source-archive.json.gz", "notes-checkpoint.json", "smoke-checkpoint.json", "known-inputs.json"):
            packet.add(HERE / name, "publication/" + name)
        packet.add(plan_path, "publication/plan.json")
        packet.add(HERE.parent / "references.json", "publication/references.json")
        packet.add(HERE.parent / "failure-notes.md", "publication/failure-notes.md")
        packet.add(HERE.parent / "README.md", "publication/experiment.md")
        packet.add(HERE / "README.md", "publication/README.md")
        for name in ("papers-2026-10-21.md", "papers-2026-10-21.json"):
            packet.add(HERE.parents[2] / "benchmarks/minima" / name, "publication/" + name)
        for name in plan.get("extraSourceArchives", []):
            packet.add(HERE / name, "publication/" + name)
        for source, logical in selected_notes(plan, results):
            packet.add(source, logical)
        variants = set()
        variants.update(results / name for name in plan.get("extraArtifacts", []))
        for row in plan["runs"]:
            run = results / row["name"]
            packet.tree(run, "runs/" + run.name, lambda p: allow_note(p) and p.suffix in {".json", ".jsonl", ".ndjson", ".gz", ".md", ".mjs", ".log"})
            artifact_path = run / "artifacts.json"
            if row["role"] == "partial" and not artifact_path.exists():
                continue
            for item in artifacts(json.loads(artifact_path.read_text())):
                variants.add(Path(item["manifestPath"]).parent)
        omitted = (".raw.wasm", ".stripped.raw.wasm", ".debug-sources.json.gz", ".wasm-tool")
        for variant in sorted(variants):
            manifests = list(variant.glob("*.manifest.json"))
            if len(manifests) != 1:
                raise ValueError("one canonical manifest per variant is required")
            manifest = json.loads(manifests[0].read_text())
            for path in sorted(variant.iterdir()):
                if path.is_file() and not path.is_symlink() and not path.name.endswith(omitted):
                    packet.add(path, f"artifacts/{variant.name}/{path.name}")
            for row in manifest["outputs"]:
                if Path(row["path"]).name.endswith(omitted):
                    packet.external.append({**row, "reason": "optional raw/debug/native output; exact prepared module and canonical source archive are included"})
        for row in plan["runs"]:
            run = results / row["name"]
            receipt_path = run / row.get("sourcePins", "sources.json")
            if row["role"] == "partial" and not receipt_path.exists():
                continue
            receipt = json.loads(receipt_path.read_text())
            for key, source in receipt.items():
                path = Path(source.get("path", key))
                if path.name == FORBIDDEN:
                    raise ValueError("excluded user file")
                checksum = source["sha256"]
                if checksum not in packet.object_sizes:
                    if not path.exists() or digest(path) != checksum:
                        raise ValueError("missing frozen host source: " + key)
                    packet.put(path.read_bytes())
                alias = PurePosixPath(key)
                if alias.is_absolute():
                    try:
                        alias = PurePosixPath(path.relative_to(results.parents[2]).as_posix())
                    except ValueError:
                        alias = PurePosixPath("absolute") / str(alias).lstrip("/")
                else:
                    alias = PurePosixPath(key.replace("../", "__up__/"))
                packet.rows.append({"path": f"hosts/{run.name}/{alias}", "bytes": source["bytes"],
                    "sha256": checksum, "encoding": "identity", "object": checksum})
        names = [row["path"] for row in packet.rows]
        if len(set(names)) != len(names):
            raise ValueError("duplicate logical path")
        index = {"format": "minima-papers-evidence-v1", "runRoles": roles,
            "sourceFreeze": plan["sourceFreeze"], "planSha256": digest(plan_path),
            "gzipReconstruction": {"zlib": zlib.ZLIB_RUNTIME_VERSION,
                "method": "Exact source files and trace module/rule byte slices deduplicated; original gzip header/level retained; every reconstructed gzip must match its original SHA256."},
            "files": sorted(packet.rows, key=lambda row: row["path"]),
            "objects": [{"sha256": key, "bytes": size} for key, size in sorted(packet.object_sizes.items())],
            "externalOutputs": packet.external, "externalInputs": plan["externalInputs"]}
        content = encoded(index)
        with lzma.open(output, "wb", preset=6) as compressed:
            with tarfile.open(fileobj=compressed, mode="w|") as archive:
                def add(name, size, stream):
                    info = tarfile.TarInfo(name); info.size = size; info.mtime = 0; info.mode = 0o644
                    archive.addfile(info, stream)
                add("index.json", len(content), io.BytesIO(content))
                for checksum, size in sorted(packet.object_sizes.items()):
                    with (packet.objects / checksum).open("rb") as stream:
                        add("objects/" + checksum, size, stream)
        summary = {"format": index["format"], "runRoles": roles, "archive": output.name,
            "archiveBytes": output.stat().st_size, "archiveSha256": digest(output),
            "indexSha256": hashlib.sha256(content).hexdigest(), "logicalFiles": len(index["files"]),
            "objects": len(index["objects"]), "logicalBytes": sum(row["bytes"] for row in packet.rows),
            "objectBytesBeforeXz": sum(packet.object_sizes.values()), "zlib": zlib.ZLIB_RUNTIME_VERSION,
            "verifierSha256": digest(Path(__file__).resolve()), "planSha256": digest(plan_path),
            "artifactModules": [row for row in index["files"] if row["path"].endswith(".wasm")]}
        sidecar.write_text(json.dumps(summary, indent=2) + "\n")
        print(json.dumps(summary, indent=2))


def verify(args):
    summary = json.loads((HERE / args.sidecar).read_text())
    archive_path = HERE / summary["archive"]
    assert digest(archive_path) == summary["archiveSha256"]
    with tempfile.TemporaryDirectory(prefix=".verify-", dir=HERE) as scratch:
        objects = Path(scratch)
        with tarfile.open(archive_path, "r|xz") as archive:
            members = iter(archive); first = next(members)
            assert first.name == "index.json" and first.isfile()
            content = archive.extractfile(first).read()
            assert hashlib.sha256(content).hexdigest() == summary["indexSha256"]
            index = json.loads(content)
            for key in ("format", "runRoles"):
                assert summary[key] == index[key], key
            assert summary["logicalFiles"] == len(index["files"])
            assert summary["objects"] == len(index["objects"])
            if "verifierSha256" in summary:
                assert next(row["sha256"] for row in index["files"] if row["path"] == "publication/packet.py") == summary["verifierSha256"]
            expected = {row["sha256"]: row["bytes"] for row in index["objects"]}
            assert len(expected) == len(index["objects"])
            found = set()
            for member in members:
                assert member.isfile() and re.fullmatch(r"objects/[0-9a-f]{64}", member.name)
                checksum = member.name.split("/")[1]
                assert checksum not in found and member.size == expected[checksum]
                found.add(checksum)
                with (objects / checksum).open("wb") as output:
                    shutil.copyfileobj(archive.extractfile(member), output)
                assert digest(objects / checksum) == checksum
            assert found == set(expected)
        names = set()
        for row in index["files"]:
            path = PurePosixPath(row["path"])
            assert not path.is_absolute() and ".." not in path.parts and path.name != FORBIDDEN
            assert str(path) not in names; names.add(str(path))
            checksum = hashlib.sha256(); length = 0; destination = None
            if args.extract:
                target = Path(args.extract) / str(path)
                target.parent.mkdir(parents=True, exist_ok=True)
                destination = target.open("xb")
            try:
                for data in logical_chunks(row, objects):
                    checksum.update(data); length += len(data)
                    if destination:
                        destination.write(data)
            finally:
                if destination:
                    destination.close()
            assert checksum.hexdigest() == row["sha256"] and length == row["bytes"], row["path"]
        print(json.dumps({"status": "PASS", "files": len(names), "objects": len(found),
            "runRoles": index["runRoles"], "archiveSha256": summary["archiveSha256"],
            "zlib": zlib.ZLIB_RUNTIME_VERSION}, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("inventory", "build"):
        command = commands.add_parser(name); command.add_argument("--plan", default="plan.json")
    check = commands.add_parser("verify"); check.add_argument("--extract"); check.add_argument("--sidecar", default="packet.json")
    arguments = parser.parse_args()
    {"inventory": inventory, "build": build, "verify": verify}[arguments.command](arguments)
