"""Generate deterministic *public lab* inputs. Keep signing keys off disk."""
import hashlib
from pathlib import Path
import subprocess
import sys


def openssl(*args, key):
    return subprocess.check_output(["openssl", *args], input=key)


def generate(out, name, keys):
    # PKCS#8 ML-DSA-44, seed-only private key. No production entropy here.
    prefix = bytes.fromhex("3034020100300b060960864801650304031104228020")
    message = out / "message"
    with (out / name).open("xb") as rows:
        for i in range(500):
            seed = hashlib.sha256(f"rsx-ml4/{name}/key/{i % keys}".encode()).digest()
            key = prefix + seed
            spki = openssl("pkey", "-pubout", "-outform", "DER", key=key)
            msg = hashlib.shake_256(f"rsx-ml4/{name}/message/{i}".encode()).digest(36)
            message.write_bytes(msg)
            sig = openssl("pkeyutl", "-sign", "-rawin", "-inkey", "/dev/stdin",
                          "-keyform", "DER", "-in", message, "-pkeyopt", "deterministic:1", key=key)
            assert len(spki) == 1334 and len(sig) == 2420
            rows.write(spki[-1312:] + msg + sig)
    message.unlink()


if __name__ == "__main__":
    root = Path(sys.argv[1])
    root.mkdir()
    generate(root, "one", 1)
    generate(root, "mixed", 13)
    for window in range(5):
        generate(root, f"distinct{window}", 500)
    subprocess.run(["node", Path(__file__).with_name("oracle.mjs"), root], check=True)
