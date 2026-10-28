"""Verify the compact packet without opening original temporary evidence paths."""
import gzip
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parent
index = json.loads((root / "capture-index.json").read_text())
rows = index["files"]
expected = {row["path"] for row in rows}
actual = {str(path.relative_to(root)) for path in root.rglob("*")
          if path.is_file() and path != root / "capture-index.json"}
assert len(expected) == len(rows)
assert rows == sorted(rows, key=lambda row: row["path"])
assert actual == expected, ("packet file set changed", actual ^ expected)
for row in rows:
    data = (root / row["path"]).read_bytes()
    assert len(data) == row["bytes"], row["path"]
    assert hashlib.sha256(data).hexdigest() == row["sha256"], row["path"]
    if row.get("encoding") == "gzip-mtime-0":
        raw = gzip.decompress(data)
        assert len(raw) == row["original"]["bytes"], row["path"]
        assert hashlib.sha256(raw).hexdigest() == row["original"]["sha256"], row["path"]
identity = "".join(f"{row['sha256']}  {row['bytes']}  {row['path']}\n" for row in rows).encode()
assert hashlib.sha256(identity).hexdigest() == index["tree_sha256"]
assert len(rows) == index["indexed_file_count"]
assert sum(row["bytes"] for row in rows) == index["indexed_bytes"]
print(json.dumps({"status": "passed", "files": len(rows), "bytes": index["indexed_bytes"],
                  "tree_sha256": index["tree_sha256"]}, sort_keys=True))
