"""Check selected X-only coefficients, carry conservation and closed bounds."""
from pathlib import Path
import hashlib
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
shared = root / "src/backend/serial/wasm_simd128/field.rs"
assert hashlib.sha256(shared.read_bytes()).hexdigest() == "267e27b3aac6e61baacf81b2cda47634050d95deb8df636597e50476ec31cb6a"
checks = root / "tools/x25519-field"
for flags in (("--check",), ("--square", "--check")):
    subprocess.run([sys.executable, str(checks / "generate.py"), *flags], check=True)
subprocess.run([sys.executable, str(checks / "probe.py")], check=True,
               stdout=subprocess.DEVNULL)
print("PASS: selected X-only coefficients, carry conservation and closed bounds; shared Ed field unchanged.")
