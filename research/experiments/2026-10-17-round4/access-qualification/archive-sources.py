#!/usr/bin/env python3
"""Capture the exact frozen source closure before running IC qualification."""
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import tarfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(os.environ.get("RSX_ACCESS_QUALIFICATION_OUT",
                         ROOT / "research/artifacts/2026-10-17-round4/access-qualification")).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts/2026-10-17-round4")
source_path = OUT / "sources.json"
sources = json.loads(source_path.read_text())
archive = OUT / "source-snapshot.tar.gz"
with archive.open("xb") as raw:
    with gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as compressed:
        with tarfile.open(fileobj=compressed, mode="w") as target:
            for relative, expected in sorted(sources.items()):
                path = (ROOT / relative).resolve()
                assert path.is_relative_to(ROOT)
                content = path.read_bytes()
                assert hashlib.sha256(content).hexdigest() == expected, relative
                info = tarfile.TarInfo(relative)
                info.size, info.mode, info.mtime = len(content), 0o644, 0
                target.addfile(info, io.BytesIO(content))
with tarfile.open(archive, "r:gz") as snapshot:
    members = snapshot.getmembers()
    assert len(members) == len(sources)
    assert {member.name for member in members} == set(sources)
    for member in members:
        assert member.isfile()
        assert hashlib.sha256(snapshot.extractfile(member).read()).hexdigest() == sources[member.name]
receipt = {
    "status": "complete",
    "source_manifest_sha256": hashlib.sha256(source_path.read_bytes()).hexdigest(),
    "frozen_source_count": len(sources),
    "verified_archive_members": len(members),
    "archive_sha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
    "archive_bytes": archive.stat().st_size,
    "archival_script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
}
with (OUT / "source-archive.json").open("x") as stream:
    json.dump(receipt, stream, indent=2)
    stream.write("\n")
print(json.dumps(receipt))
