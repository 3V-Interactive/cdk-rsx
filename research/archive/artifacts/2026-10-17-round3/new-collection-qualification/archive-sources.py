#!/usr/bin/env python3
"""Archive and independently verify the frozen qualification source closure."""
import gzip
import hashlib
import io
import json
from pathlib import Path
import tarfile

OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
source_path = OUT / "sources.json"
sources = json.loads(source_path.read_text())
ready_directory = Path("research/experiments/2026-10-17-new-collections/qualification")
ready = json.loads((ROOT / ready_directory / "source-ready.json").read_text())
extras = {str(ready_directory / name): expected for name, expected in ready.items()
          if str(ready_directory / name) not in sources}
all_files = {**sources, **extras}
archive = OUT / "source-snapshot.tar.gz"
with archive.open("xb") as raw:
    with gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as compressed:
        with tarfile.open(fileobj=compressed, mode="w") as target:
            for relative, expected in sorted(all_files.items()):
                path = (ROOT / relative).resolve()
                assert path.is_relative_to(ROOT)
                content = path.read_bytes()
                assert hashlib.sha256(content).hexdigest() == expected, relative
                info = tarfile.TarInfo(relative)
                info.size = len(content)
                info.mode = 0o644
                info.mtime = 0
                target.addfile(info, io.BytesIO(content))
with tarfile.open(archive, "r:gz") as snapshot:
    members = snapshot.getmembers()
    assert len(members) == len(all_files)
    assert {member.name for member in members} == set(all_files)
    for member in members:
        assert member.isfile()
        content = snapshot.extractfile(member).read()
        assert hashlib.sha256(content).hexdigest() == all_files[member.name], member.name
receipt = {
    "status": "complete",
    "method": "Each archived file is verified against frozen sources.json or its frozen source-ready supporting-file hash, then read back and verified independently.",
    "source_manifest_sha256": hashlib.sha256(source_path.read_bytes()).hexdigest(),
    "frozen_source_count": len(sources),
    "supporting_sources": extras,
    "verified_archive_members": len(all_files),
    "archive_sha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
    "archive_bytes": archive.stat().st_size,
    "archival_script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
}
with (OUT / "source-archive.json").open("x") as stream:
    json.dump(receipt, stream, indent=2)
    stream.write("\n")
print(json.dumps(receipt))
