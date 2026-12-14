"""Reproduce the upstream leanXMSS vectors and check the nine one-bit offsets."""
from pathlib import Path
import subprocess
import sys

repo = Path(sys.argv[1])
pin = "05d8a464e96ee79132fdfc3ca9323ea6b427f76f"
path = "crates/lean_xmss/tests/lean_xmss"
assert subprocess.check_output(["git", "-C", repo, "rev-parse", "HEAD"]).decode().strip() == pin


def lines(name):
    return subprocess.check_output(
        ["git", "-C", repo, "show", f"{pin}:{path}/{name}.hex"]
    ).decode().splitlines()


pk, sig = map(bytes.fromhex, lines("known_answer"))
assert len(pk) == 36 and len(sig) == 1894
known = pk + bytes(7 * i + 3 for i in range(36)) + sig
rejects = lines("known_answer_rejects")
assert len(rejects) == 11
for row, offset in zip(rejects[:9], [72, 76, 94, 1389, 1390, 1965, 0, 18, 36], strict=True):
    flipped = bytearray(known)
    flipped[offset] ^= 1
    assert bytes.fromhex(row.split(" ", 1)[1]) == flipped

changes = bytearray()
for row, total in zip(rejects[9:], (146, 148), strict=True):
    name, data = row.split(" ", 1)
    assert name == f"digit_sum_{total}"
    bad = bytes.fromhex(data)
    # Only R and the 72 chain values are replaced.
    assert bad == known[:76] + bad[76:1390] + known[1390:]
    changes.extend(bad[76:1390])
out = Path(__file__).parent
(out / "known.kat").write_bytes(known)
(out / "wrong-sums.kat").write_bytes(changes)
