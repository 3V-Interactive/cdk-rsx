#!/usr/bin/env python3
"""Package an existing canonical SDK artifact for the normal RRT runners.

No canister compilation is repeated. The typed block verifier is built from the
same locked production workspace and all canonical source/output pins rechecked.
"""
import argparse
import importlib.util
import os
from pathlib import Path
from build import ROOT, SDK, APPS, publish


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", choices=APPS, default="fourcans")
    parser.add_argument("--artifact", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path,
                        default=Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "rrt/tmp/target")))
    parser.add_argument("--pocket-ic", type=Path, required=True)
    parser.add_argument("--reference-interface", type=Path)
    parser.add_argument("--jobs", type=int, default=16)
    args = parser.parse_args()
    args.output = args.artifact.resolve()
    assert not (args.output / "manifest.json").exists(), "RRT artifact is already published"
    spec = importlib.util.spec_from_file_location("canonical_builder", SDK / "tools/build-app.py")
    builder = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(builder)
    reference = args.reference_interface.resolve(strict=True) if args.reference_interface else None
    env = {**os.environ, "CARGO_TARGET_DIR": str(args.target_dir.resolve()), "CARGO_BUILD_JOBS": str(args.jobs),
           "CARGO_HOME": str(Path(os.environ.get("CARGO_HOME", SDK / ".cargo-home")).resolve()),
           "TMPDIR": str(Path(os.environ.get("TMPDIR", ROOT / "rrt/tmp/temp")).resolve())}
    Path(env["TMPDIR"]).mkdir(parents=True, exist_ok=True)
    publish(args, builder, env, None, builder.record(args.pocket_ic.resolve(strict=True)),
            reference, builder.record(reference) if reference else None)


if __name__ == "__main__":
    main()
