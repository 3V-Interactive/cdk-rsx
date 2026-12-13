"""Run a local, import-free Wasm smoke test with a fresh Chromium profile."""

import base64
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

CHECKS = [
    "wasm32_simd128", "keccak256", "shake128", "shake256",
    "mldsa44", "slhdsa_shake_128s", "verify_kat", "sign_kat",
    "slhdsa_sign", "lean_xmss", "xwing",
]


def run(wasm: Path) -> None:
    chromium = os.environ.get("CHROMIUM", "chromium")
    data = wasm.read_bytes()
    print(subprocess.check_output([chromium, "--version"], text=True).strip())
    print(f"{len(data)} bytes, SHA-256 {hashlib.sha256(data).hexdigest()}", flush=True)

    # Keep Chromium's Unix socket names short even in a deeply nested checkout.
    with tempfile.TemporaryDirectory(prefix="pq-", dir="/tmp") as work:
        page = Path(work) / "smoke.html"
        page.write_text(f"""<!doctype html><body><script>
let stage = "instantiate";
try {{
    const bytes = Uint8Array.from(atob("{base64.b64encode(data).decode()}"), c => c.charCodeAt(0));
    const module = new WebAssembly.Module(bytes);
    if (WebAssembly.Module.imports(module).length) throw Error("unexpected imports");
    const api = new WebAssembly.Instance(module).exports;
    const passed = [];
    for (stage of {json.dumps(CHECKS)}) {{
        if (api[stage]() !== 1) throw Error("failed check");
        passed.push(stage);
    }}
    document.body.textContent = "PASS " + passed.join(" ");
}} catch (err) {{
    document.body.textContent = "FAIL " + stage + " " + err;
}}
</script></body>""", encoding="utf-8")
        result = subprocess.run(
            [chromium, "--headless", "--disable-background-networking", "--disable-gpu",
             "--disable-dev-shm-usage", f"--user-data-dir={work}/profile",
             "--dump-dom", page.as_uri()],
            env={**os.environ, "TMPDIR": work}, capture_output=True, text=True, timeout=180,
        )
        expected = "PASS " + " ".join(CHECKS)
        if result.returncode or f"<body>{expected}</body>" not in result.stdout:
            raise SystemExit(f"Chromium exit {result.returncode}\n{result.stdout[:512]}\n{result.stderr[-2048:]}")
        print(expected)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: run.py PATH_TO_WASM")
    run(Path(sys.argv[1]))
