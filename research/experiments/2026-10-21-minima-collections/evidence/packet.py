#!/usr/bin/env python3
"""Lossless, content-addressed Minima evidence publication; no guest builds/runs."""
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
                if source.name == "trace.json.gz" and start >= len(module_key) and rules >= start and following > rules:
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

    def tree(self, source, prefix, allow):
        excluded = {"target", "tmp", "node_modules", ".git", ".cargo-home", "cargo-home", ".rustup", "rustup", ".cache", "__pycache__"}
        for directory, children, files in os.walk(source, followlinks=False):
            children[:] = sorted(name for name in children if name not in excluded)
            for name in sorted(files):
                path = Path(directory) / name
                if name != FORBIDDEN and not path.is_symlink() and allow(path):
                    self.add(path, str(PurePosixPath(prefix) / path.relative_to(source).as_posix()))


def build(args):
    results = Path(args.results) if args.results else HERE.parents[3] / "playground/minima-collections-20261021/results"
    results = results.resolve()
    selected = results / args.selected
    controls = [results / value for value in args.control]
    completed = [selected, *controls]
    for path in completed:
        result = json.loads((path / "results.json").read_text())
        if result["status"] != "PASS":
            raise ValueError(f"not fully qualified: {path}")
        for audit in (f"ic-audit-{path.name}.json", f"profiles-{path.name}.json"):
            document = json.loads((results / "review" / audit).read_text())
            if document["status"] != "PASS":
                raise ValueError(f"independent audit not PASS: {audit}")
    extensions = [results / value for value in [*args.extension, *args.extension_control]]
    if extensions and not args.extension_audit:
        raise ValueError("family extensions require explicit independent audit receipts")
    for path in extensions:
        if json.loads((path / "results.json").read_text())["status"] != "PASS":
            raise ValueError(f"extension not fully qualified: {path}")
    for value in args.extension_audit:
        path = results / value
        if json.loads(path.read_text())["status"] != "PASS":
            raise ValueError(f"extension independent audit not PASS: {value}")
    prefix = args.draft or "minima-2026-10-21"
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", prefix):
        raise ValueError("invalid packet name")
    output = HERE / f"{prefix}.tar.xz"
    sidecar = HERE / (f"{prefix}.json" if args.draft else "packet.json")
    if output.exists() or sidecar.exists():
        raise FileExistsError("refusing to replace a sealed packet")
    with tempfile.TemporaryDirectory(prefix=".objects-", dir=HERE) as scratch:
        packet = Builder(Path(scratch))
        packet.add(Path(__file__).resolve(), "publication/packet.py")
        packet.add(HERE / "packet-selftest.py", "publication/packet-selftest.py")
        packet.add(HERE / "packet-selftest.json", "publication/packet-selftest.json")
        for owner in ("foundation", "indexed", "filters", "frozen", "hll", "review", "count-min", "counting-bloom", "cuckoo", "binary-fuse", "capability-audit"):
            def notes(path):
                if path.suffix in (".pdf", ".hpp") or path.name in ("ertl.txt", "hllplusplus.txt"):
                    return False
                if "session" in path.parts and path.name not in ("receipt.json", "computation-catalog.json", "shutdown.json"):
                    return False
                return (path.suffix in (".md", ".txt", ".json", ".jsonl", ".gz", ".log", ".c", ".cpp", ".rs", ".h", ".py", ".csv", ".toml", ".lock", ".sha256", ".mjs", ".js", ".ts", ".sh")
                        or path.name in ("SHA256SUMS", "LICENSE", "xxhash-LICENSE", "NOTICE"))
            packet.tree(results / owner, f"notes/{owner}", notes)
        # Earlier copied notes can contain overwritten hypotheses or receipts.
        # Preserve these checkpoint bytes too; identical files deduplicate.
        packet.tree(HERE / "checkpoint", "checkpoint", notes)
        for path in sorted(results.glob("*.log")):
            packet.add(path, f"logs/root/{path.name}")
        for value in args.extension_audit:
            packet.add(results / value, f"audits/{value}")
        runs = [*completed, *extensions, results / "ic-v1"]
        variants = set()
        for path in runs:
            packet.tree(path, f"runs/{path.name}", lambda p: p.suffix in (".json", ".jsonl", ".gz", ".md") and p.name != "pocket-ic")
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
            for artifact in artifacts(json.loads((path / "artifacts.json").read_text())):
                variants.add(Path(artifact["manifestPath"]).parent)
        for variant in sorted(variants):
            manifest = json.loads((variant / "minima.manifest.json").read_text())
            omitted = (".raw.wasm", ".stripped.raw.wasm", ".debug-sources.json.gz", ".wasm-tool")
            for path in sorted(variant.iterdir()):
                if path.is_file() and not path.name.endswith(omitted):
                    packet.add(path, f"artifacts/{variant.name}/{path.name}")
            for row in manifest["outputs"]:
                if Path(row["path"]).name.endswith(omitted):
                    packet.external.append({**row, "reason": "optional raw/debug/native build output; exact prepared module/source archive are included"})
        # Preserve the exact host sources named in each run's receipt, even if
        # the live host has since changed. Canonical archives contain the app;
        # current sources are copied only when their recorded bytes still match.
        for run in runs:
            receipt = json.loads((run / "host-receipt.json").read_text())
            for key, row in receipt["provenance"].items():
                # Original rows name the source in a `path` field; the sketch
                # runner uses the absolute source path as the map key.
                path = Path(row.get("path", key))
                if path.name == FORBIDDEN:
                    raise ValueError("excluded user file")
                checksum = row["sha256"]
                if checksum not in packet.object_sizes:
                    if not path.exists() or digest(path) != checksum:
                        raise ValueError(f"missing exact host source for {run.name}: {key}")
                    packet.put(path.read_bytes())
                alias = PurePosixPath(key)
                if alias.is_absolute():
                    try:
                        alias = PurePosixPath(path.relative_to(results.parents[2]).as_posix())
                    except ValueError:
                        alias = PurePosixPath("absolute") / str(alias).lstrip("/")
                else:
                    alias = PurePosixPath(key.replace("../", "__up__/"))
                packet.rows.append({"path": f"hosts/{run.name}/{alias}", "bytes": row["bytes"], "sha256": checksum, "encoding": "identity", "object": checksum})
        logical_names = [row["path"] for row in packet.rows]
        if len(logical_names) != len(set(logical_names)):
            raise ValueError("duplicate logical evidence path")
        index = {"format": "minima-exact-evidence-v1", "selectedRun": args.selected,
                 "qualifiedControlRuns": args.control, "extensionRuns": args.extension,
                 "qualifiedExtensionControlRuns": args.extension_control,
                 "extensionAudits": args.extension_audit, "partialRuns": ["ic-v1"],
                 "gzipReconstruction": {"zlib": zlib.ZLIB_RUNTIME_VERSION,
                     "method": "exact source files and trace module/rule byte slices deduplicated; retained 10-byte gzip header, raw DEFLATE at recorded level, computed CRC/ISIZE; every reconstructed file matches original SHA256"},
                 "files": sorted(packet.rows, key=lambda row: row["path"]),
                 "objects": [{"sha256": key, "bytes": value} for key, value in sorted(packet.object_sizes.items())],
                 "externalOutputs": packet.external,
                 "externalInputs": [{"kind": "PocketIC", "pin": "runs/*/session/receipt.json", "reason": "binary excluded; exact executable hash/version/catalog/source audit retained"},
                    {"kind": "Ertl reference headers and primary papers", "pin": "notes/hll/receipt.json", "reason": "raw downloads excluded; upstream revision, source hashes, oracle driver and vectors retained"},
                    {"kind": "dependency installations and pinned compiler", "pin": "canonical manifests, metadata, toolchain.txt and source archives", "reason": "binary toolchains/node_modules excluded; exact sources/locks and compiler facts retained"}]}
        index_bytes = encoded(index)
        with lzma.open(output, "wb", preset=6) as compressed:
            with tarfile.open(fileobj=compressed, mode="w|") as archive:
                def add(name, size, stream):
                    info = tarfile.TarInfo(name); info.size = size; info.mtime = 0; info.mode = 0o644
                    archive.addfile(info, stream)
                add("index.json", len(index_bytes), io.BytesIO(index_bytes))
                for checksum, size in sorted(packet.object_sizes.items()):
                    with (packet.objects / checksum).open("rb") as stream:
                        add(f"objects/{checksum}", size, stream)
        summary = {"format": index["format"], "archive": output.name, "archiveBytes": output.stat().st_size,
                   "archiveSha256": digest(output), "indexSha256": hashlib.sha256(index_bytes).hexdigest(),
                   "logicalFiles": len(index["files"]), "objects": len(index["objects"]),
                   "logicalBytes": sum(row["bytes"] for row in index["files"]),
                   "objectBytesBeforeXz": sum(packet.object_sizes.values()),
                   "selectedRun": args.selected, "qualifiedControlRuns": args.control,
                   "extensionRuns": args.extension, "extensionAudits": args.extension_audit,
                   "qualifiedExtensionControlRuns": args.extension_control,
                   "partialRuns": ["ic-v1"], "zlib": zlib.ZLIB_RUNTIME_VERSION, "draft": bool(args.draft),
                   "verifierSha256": digest(Path(__file__).resolve()),
                   "artifactModules": [row for row in index["files"] if row["path"].endswith("/minima.wasm")]}
        sidecar.write_text(json.dumps(summary, indent=2) + "\n")
        print(json.dumps(summary, indent=2))


def verify(args):
    summary = json.loads((HERE / args.sidecar).read_text())
    archive_path = HERE / summary["archive"]
    assert digest(archive_path) == summary["archiveSha256"]
    with tempfile.TemporaryDirectory(prefix=".verify-", dir=HERE) as scratch:
        objects = Path(scratch)
        with tarfile.open(archive_path, "r|xz") as archive:
            members = iter(archive)
            first = next(members)
            assert first.name == "index.json" and first.isfile()
            content = archive.extractfile(first).read()
            assert hashlib.sha256(content).hexdigest() == summary["indexSha256"]
            index = json.loads(content)
            for key in ("format", "selectedRun", "qualifiedControlRuns", "partialRuns"):
                assert summary[key] == index[key], key
            for key in ("extensionRuns", "extensionAudits", "qualifiedExtensionControlRuns"):
                assert summary.get(key, []) == index.get(key, []), key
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
            checksum = hashlib.sha256(); length = 0
            destination = None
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
                          "selectedRun": index["selectedRun"], "controls": index["qualifiedControlRuns"],
                          "extensions": index.get("extensionRuns", []),
                          "extensionControls": index.get("qualifiedExtensionControlRuns", []),
                          "partialRuns": index["partialRuns"], "archiveSha256": summary["archiveSha256"],
                          "zlib": zlib.ZLIB_RUNTIME_VERSION}, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("build"); make.add_argument("--selected", required=True); make.add_argument("--control", action="append", default=[]); make.add_argument("--draft")
    make.add_argument("--extension", action="append", default=[]); make.add_argument("--extension-audit", action="append", default=[])
    make.add_argument("--extension-control", action="append", default=[])
    make.add_argument("--results", help="explicit original results directory; verification needs no repository checkout")
    check = commands.add_parser("verify"); check.add_argument("--extract"); check.add_argument("--sidecar", default="packet.json")
    arguments = parser.parse_args()
    (build if arguments.command == "build" else verify)(arguments)
