#!/usr/bin/env python3
"""Check this compact archive's retained bytes and README links; no builds."""
from pathlib import Path
import hashlib
import json
import re
from urllib.parse import unquote, urlsplit

root = Path(__file__).resolve().parent
archive = json.loads((root / "ARCHIVE.json").read_text())
assert archive["files"], "Archive file inventory is empty"
for name, expected in archive["files"].items():
    data = (root / name).read_bytes()
    assert len(data) == expected["bytes"], f"Size mismatch: {name}"
    assert hashlib.sha256(data).hexdigest() == expected["sha256"], name

links = re.findall(r"(?<!!)\[[^\]]*\]\(([^)]+)\)", (root / "README.md").read_text())
for link in links:
    parsed = urlsplit(link)
    assert not parsed.scheme and not parsed.netloc, f"Expected local link: {link}"
    assert (root / unquote(parsed.path)).is_file(), f"Missing link: {link}"

print(f"PASS: {len(archive['files'])} retained file hashes; {len(links)} local README links")
