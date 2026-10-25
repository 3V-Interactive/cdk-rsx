#!/usr/bin/env python3
"""The benchmark's explicit compiler/RTS/plugin bundle and relocated Nix launcher."""

import json
import os
from pathlib import Path
import sys
from native import execute, launch_configuration

PLUGINS = ["candidx", "sha256", "mutable-map", "json", "cbor", "pure-map", "mutable-set",
           "pure-set", "queue", "history-ring", "indexed-priority-queue"]


def configuration():
    root = Path(os.environ.get("FKINCHAT_TOOLCHAIN_DIR", Path.home() / ".local/lib/motoko-compute")).resolve()
    plugins = Path(os.environ.get("MOTOKO_PLUGINS", root / "plugins")).resolve()
    compiler = Path(os.environ.get("FKINCHAT_MOC", root / "moc")).resolve()
    return {"compiler": str(compiler), "native": launch_configuration(compiler),
            "releaseRts": str(Path(os.environ.get("MOC_RELEASE_RTS", root / "mo-rts.wasm")).resolve()),
            "debugRts": str(Path(os.environ.get("MOC_DEBUG_RTS", root / "mo-rts-debug.wasm")).resolve()),
            "plugins": [{"name": name, "path": str(plugins / name)} for name in PLUGINS]}


if __name__ == "__main__":
    config = configuration()
    if sys.argv[1:] == ["--toolchain-info"]:
        print(json.dumps(config))
        sys.exit(0)
    env = dict(os.environ, MOC_RELEASE_RTS=config["releaseRts"], MOC_DEBUG_RTS=config["debugRts"])
    packages_file = env.get("FKINCHAT_PACKAGES_FILE")
    arguments = []
    incoming = iter(sys.argv[1:])
    for argument in incoming:
        # Takt's generator invokes its own compiler helper. Keep one explicit
        # plugin bundle and use this application's dependency resolution there.
        if argument == "--plugin":
            next(incoming)
        elif argument == "--package" and packages_file:
            next(incoming)
            next(incoming)
        else:
            arguments.append(argument)
    prefix = [item for plugin in config["plugins"] for item in ["--plugin", plugin["path"]]]
    if packages_file:
        packages = json.loads(Path(packages_file).read_text())
        prefix += [item for package in packages for item in ["--package", package["name"], package["path"]]]
    execute(config["compiler"], prefix + arguments, env)
