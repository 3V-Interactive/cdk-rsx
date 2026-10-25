#!/usr/bin/env python3
"""Archive only newly published canister artifacts, not build/cache trees."""
import hashlib
import json
from pathlib import Path
import shutil
import sys

repository, output = map(Path, sys.argv[1:])
source = repository / "ver1/target/ic-apps"
output.mkdir(parents=True, exist_ok=True)
names = [f"{app}-v{revision}" for revision in (1, 2)
         for app in ("quickstart", "shop", "workflow", "world", "async-probe")]
suffixes = ("wasm", "did", "memory.json", "inspect.json", "build.json",
            "SHA256SUMS", "toolchain.txt")
files = [f"{name}.{suffix}" for name in names for suffix in suffixes]
files += ["source-before-build.sha256", "source-after-build.sha256",
          "SHA256SUMS", "toolchain.txt"]
inventory = {}
for name in files:
    target = output / name
    shutil.copy2(source / name, target)
    digest = hashlib.sha256(target.read_bytes()).hexdigest()
    assert digest == hashlib.sha256((source / name).read_bytes()).hexdigest()
    inventory[name] = {"sha256": digest, "bytes": target.stat().st_size}
assert (output / "source-before-build.sha256").read_bytes() == (
    output / "source-after-build.sha256").read_bytes()
(output / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n")
print(json.dumps({"archived_wasms": len(names), "files": len(files), "output": str(output)}))
