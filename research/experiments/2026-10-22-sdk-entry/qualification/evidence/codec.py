#!/usr/bin/env python3
"""Lossless closed-capsule codec adapted from the proven Minima paper packet helper."""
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
            yield b"{"
            for field_index, (field, item) in enumerate(row.items()):
                if field_index:
                    yield b","
                yield encoded(field) + b":" + encoded(item)
            yield b',"contents_base64":"'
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
        row.update(path=logical, bytes=source.stat().st_size, sha256=checksum, mode=source.stat().st_mode & 0o777)
        if "encoding" not in row:
            if source.name.endswith((".source-archive.json.gz", ".debug-sources.json.gz")):
                with gzip.open(source, "rt") as stream:
                    archive = json.load(stream)
                for item in archive["files"]:
                    if PurePosixPath(item["path"]).name == FORBIDDEN:
                        raise ValueError("excluded user file in source archive")
                    content = base64.b64decode(item.pop("contents_base64"), validate=True)
                    assert len(content) == item["bytes"] and self.put(content) == item["sha256"]
                recipe = {"format": "source-archive-recipe-v1", "fields": list(archive.items())}
                row.update(encoding="source-archive-gzip", recipe=self.put(encoded(recipe)), gzipLevel=9)
            elif source.name.endswith("trace.json.gz"):
                with gzip.open(source, "rb") as stream:
                    raw = stream.read()
                # Proven exact byte slices: retain every module/rule byte, and
                # every byte before, between and after those frozen markers.
                # No JSON parsing, field removal or reserialization occurs.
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
