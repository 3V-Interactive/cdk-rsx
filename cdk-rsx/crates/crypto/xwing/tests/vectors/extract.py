"""Reproduce the three Appendix C answers from the archived Internet-Draft."""
from hashlib import sha256
from pathlib import Path
import re
import sys

source = Path(sys.argv[1]).read_bytes()
assert sha256(source).hexdigest() == "1353f61f0d706199d86b6802eab83cabbb5195b2d99fb35bca20f5e4f83db786"
section = source.decode().split("\nAppendix C.  Test vectors")[-1].split("\nAppendix D.")[0]
rows = []
for line in section.splitlines():
    field = re.fullmatch(r"(seed|sk|pk|eseed|ct|ss)(?: +([a-f0-9]+))?", line)
    if field:
        name, value = field.groups()
        if name == "seed":
            rows.append({})
        assert name not in rows[-1]
        rows[-1][name] = value or ""
    elif re.fullmatch(r"  [a-f0-9]+", line):
        rows[-1][name] += line.strip()
assert len(rows) == 3
output = bytearray()
for row in rows:
    assert row["sk"] == row["seed"]
    for field, size in (("seed", 32), ("pk", 1216), ("eseed", 64), ("ct", 1120), ("ss", 32)):
        data = bytes.fromhex(row[field])
        assert len(data) == size, (field, len(data))
        output.extend(data)
Path(__file__).with_name("draft11.kat").write_bytes(output)
