"""Extract the pinned leanVM KAT and only the changed bytes of its six off-sum cases."""
from pathlib import Path
import sys

source = Path(sys.argv[1]) / "crates/lean_sphincs/tests/lean_sphincs"
out = Path(__file__).parent
pk, sig = map(bytes.fromhex, (source / "known_answer.hex").read_text().splitlines())
msg = bytes(7 * i + 3 for i in range(36))
assert len(pk) == 36 and len(sig) == 5646
(out / "known.kat").write_bytes(pk + msg + sig)
changes = bytearray()
for line in (source / "known_answer_rejects.hex").read_text().splitlines():
    name, data = line.split(" ", 1)
    if not name.startswith("digit_sum_"):
        continue
    layer = len(changes) // 652 // 2
    target = 339 if len(changes) // 652 % 2 == 0 else 341
    assert name == f"digit_sum_{target}_{layer}"
    offset = 36 + 36 + 18 + 16 * 198 + layer * 742
    bad = bytes.fromhex(data)
    expected = bytearray(pk + msg + sig)
    expected[offset:offset+652] = bad[offset:offset+652]
    assert expected == bad
    changes += bad[offset:offset+652]
assert len(changes) == 6 * 652
(out / "wrong-sums.kat").write_bytes(changes)
