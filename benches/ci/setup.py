#!/usr/bin/env python3
"""Install the exact benchmark server and signed Nix runtime dependencies."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

CONFIG = json.loads(Path(__file__).with_name("config.json").read_text())
RUNTIME = [
    "/nix/store/i3ibgfskl99qd8rslafbpaa1dmxdzh1z-glibc-2.40-66",
    "/nix/store/q8ywsxjzpildpanxx5ssn8k4i1kqrbwr-libunwind-1.8.1",
    "/nix/store/cf1a53iqg6ncnygl698c4v0l8qam5a2q-gcc-14.3.0-lib",
    "/nix/store/6ab07lf8v6zjcjr8ysxcsf13kn8593vb-xz-5.8.1",
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--skip-runtime", action="store_true", help="Use already installed exact Nix paths")
    args = parser.parse_args()
    if not args.skip_runtime:
        subprocess.run(["nix-store", "--realise", *RUNTIME], check=True)
    if args.output.is_symlink():
        raise ValueError("Cached executable must not be a symlink")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    temporary = args.output.with_suffix(".download")
    try:
        # The harness repository is private. gh authenticates this one fixed
        # release request using the read-only job token, including asset redirects.
        if args.output.exists():
            candidate = args.output
        else:
            subprocess.run(["gh", "release", "download", "benchmark-runtime-6a9a75ad", "--repo",
                            "Neutrinomic/cdk-rsx-harness", "--pattern", "pocket-ic", "--output", str(temporary)], check=True)
            candidate = temporary
        if not candidate.is_file() or candidate.stat().st_size > 500_000_000:
            raise ValueError("Benchmark server download exceeds size bound")
        if hashlib.sha256(candidate.read_bytes()).hexdigest() != CONFIG["pocketIcSha256"]:
            raise ValueError("Benchmark server checksum mismatch")
        candidate.chmod(0o555)
        if candidate == temporary:
            temporary.rename(args.output)
    finally:
        temporary.unlink(missing_ok=True)
    env = dict(os.environ)
    env.pop("LD_LIBRARY_PATH", None)
    subprocess.run([str(args.output.resolve()), "--version"], env=env, check=True)


if __name__ == "__main__":
    main()
