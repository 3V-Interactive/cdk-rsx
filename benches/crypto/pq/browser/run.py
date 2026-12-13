"""Run local Chromium smoke checks and an optional paired worker comparison."""

import argparse
import base64
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import tempfile
from threading import Event, Thread
from urllib.parse import urlsplit

CHECKS = [
    "wasm32_simd128", "keccak256", "shake128", "shake256",
    "mldsa44", "slhdsa_shake_128s", "verify_kat", "sign_kat",
    "slhdsa_sign", "lean_xmss", "xwing",
]


CHROMIUM = os.environ.get("CHROMIUM", "chromium")


def command(work):
    return [CHROMIUM, "--headless", "--disable-background-networking", "--disable-gpu",
            "--disable-dev-shm-usage", f"--user-data-dir={work}/profile"]


def smoke(data: bytes, scalar=False) -> None:
    checks = CHECKS[1:] if scalar else CHECKS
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
    for (stage of {json.dumps(checks)}) {{
        if (api[stage]() !== 1) throw Error("failed check");
        passed.push(stage);
    }}
    document.body.textContent = "PASS " + passed.join(" ");
}} catch (err) {{
    document.body.textContent = "FAIL " + stage + " " + err;
}}
</script></body>""", encoding="utf-8")
        result = subprocess.run(
            command(work) + ["--dump-dom", page.as_uri()],
            env={**os.environ, "TMPDIR": work}, capture_output=True, text=True, timeout=180,
        )
        expected = "PASS " + " ".join(checks)
        if result.returncode or f"<body>{expected}</body>" not in result.stdout:
            raise SystemExit(f"Chromium exit {result.returncode}\n{result.stdout[:512]}\n{result.stderr[-2048:]}")
        print(expected)


def compare(modules, workers, repeat):
    # A loopback origin allows real page reload, same-origin dedicated workers,
    # and isolated performance.now() clocks without virtual-time acceleration.
    here = Path(__file__).parent
    files = {
        "/": ("text/html", b'<!doctype html><script defer src="/bench.js"></script>'),
        "/bench.js": ("text/javascript", (here / "bench.js").read_bytes()),
        "/worker.js": ("text/javascript", (here / "worker.js").read_bytes()),
        **{f"/{arm}.wasm": ("application/wasm", data) for arm, data in modules.items()},
    }
    done = Event()
    result = {}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_GET(self):
            path = urlsplit(self.path).path
            if path not in files:
                return self.send_error(404)
            mime, data = files[path]
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("Cross-Origin-Opener-Policy", "same-origin")
            self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
            self.end_headers()
            self.wfile.write(data)

        def do_POST(self):
            size = int(self.headers.get("Content-Length", 0))
            if (self.path != "/result" or self.headers.get("Origin") != origin
                    or not 0 < size <= 8 * 1024 * 1024):
                return self.send_error(400)
            result.update(json.loads(self.rfile.read(size)))
            self.send_response(204)
            self.end_headers()
            done.set()

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server, \
            tempfile.TemporaryDirectory(prefix="pq-", dir="/tmp") as work:
        origin = f"http://127.0.0.1:{server.server_port}"
        url = f"{origin}/?workers={workers}&repeat={repeat}"
        Thread(target=server.serve_forever, daemon=True).start()
        try:
            with subprocess.Popen(command(work) + [url], env={**os.environ, "TMPDIR": work},
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as browser:
                try:
                    for _ in range(300):
                        if done.wait(1):
                            break
                        if browser.poll() is not None:
                            raise SystemExit(f"Chromium exit {browser.returncode}")
                    else:
                        raise SystemExit("Chromium worker timeout")
                finally:
                    browser.terminate()
                    try:
                        browser.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        browser.kill()
        finally:
            server.shutdown()
    if "error" in result:
        raise SystemExit(f"{result['error']}\n{result.get('stack', '')}")
    if (result.get("workers"), result.get("repeat")) != (workers, repeat):
        raise SystemExit("incomplete worker comparison")
    return result


def summarize(result):
    workers, repeat = result["workers"], result["repeat"]
    summary = {"workers": workers, "repeat": repeat, "keysSha256": result["keysSha256"],
               "longTasks": result["longTasks"]}
    for arm in ("scalar", "simd"):
        stats = {}
        for name in ("ready", "load", "fetch", "compileInstantiate", "keygen", "importKey",
                     "firstSign", "repeatSign", "firstRoundTrip", "repeatRoundTrip", "verify",
                     "rustCrypto", "transfer", "initialBytes", "finalBytes", "growthBytes"):
            values = result["results"][arm][name]
            factor = 1
            if name in ("repeatSign", "repeatRoundTrip"):
                factor = repeat
            if name in ("verify", "rustCrypto", "transfer"):
                factor = repeat + 1
            if len(values) != workers * factor:
                raise SystemExit(f"incomplete {arm} {name} samples")
            ordered = sorted(values)
            stats[name] = {
                "n": len(values),
                **{f"p{q}": round(ordered[(q * len(values) - 1) // 100], 6) for q in (50, 95, 99)},
                "max": round(ordered[-1], 6),
            }
        summary[arm] = stats
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wasm", type=Path, help="SIMD smoke artifact or scalar comparison arm")
    parser.add_argument("--simd", type=Path, help="compare against this SIMD128 + simd128-ntt build")
    parser.add_argument("--workers", type=int, default=100, help="fresh workers per arm")
    parser.add_argument("--repeat", type=int, default=10, help="additional signatures per worker")
    args = parser.parse_args()
    if not (1 <= args.workers <= 500 and 1 <= args.repeat <= 100 and args.workers * args.repeat <= 20000):
        parser.error("use 1..500 workers, 1..100 repeats and at most 20000 repeats per arm")
    print(subprocess.check_output([CHROMIUM, "--version"], text=True).strip())
    data = args.wasm.read_bytes()
    smoke(data, scalar=args.simd is not None)
    if args.simd:
        simd = args.simd.read_bytes()
        smoke(simd)
        summarize(compare({"scalar": data, "simd": simd}, args.workers, args.repeat))
