#!/usr/bin/env python3
"""Check current Newstack guides and research navigation with the SDK link engine."""
import argparse
import importlib.util
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

from sdk_links import SDK_REPOSITORY, SDK_REVISION


ROOT = Path(__file__).resolve().parents[1]
RESEARCH_ENTRIES = (
    "research/README.md",
    "research/experiments/README.md",
    "research/benchmarks/README.md",
    "research/benchmarks/minima/README.md",
    "research/benchmarks/minima/collections-2026-10-22.md",
    "research/benchmarks/heavy16/README.md",
    "research/archive/README.md",
    "research/archive/benchmarks/README.md",
    "research/archive/benchmarks/reports/README.md",
    "research/experiments/worktree-recovery/README.md",
    "research/experiments/2026-10-25-factory-harness-cleanup/README.md",
    "research/archive/tools/2026-10-25-encoded-collection-api/README.md",
    "research/archive/docs/2026-10-25-obsolete-authoring-fixtures/README.md",
)
WORKSPACE_GUIDES = (
    "crates/*/README.md", "crates/*/UPSTREAM.md",
    "crates/*/src/memory/README.md", "crates/*/tests/*/README.md",
    "crates/*/spec/README.md", "examples/*/README.md",
    "tests/*/README.md", "bench/*/README.md",
)


def current_paths():
    paths = [
        ROOT / "README.md", ROOT / "AGENTS.md", ROOT / "bench/README.md",
        ROOT / "tests/README.md", ROOT / "tests/authoring/README.md",
        ROOT / "tests/pocketic/README.md",
    ]
    paths.extend((ROOT / "docs").rglob("*.md"))
    paths.extend(ROOT / "verification" / name for name in ("README.md", "AGENTS.md"))
    paths.extend((ROOT / "verification/docs").rglob("*.md"))
    paths.extend((ROOT / "verification/proofs").rglob("*.md"))
    paths.extend((ROOT / "verification/research").rglob("*.md"))
    paths.extend(ROOT / "ashroot" / name for name in ("README.md", "AGENTS.md"))
    paths.extend((ROOT / "ashroot/docs").rglob("*.md"))
    paths.extend((ROOT / "bench").glob("*/README.md"))
    paths.append(ROOT / "bench/four-way/instrument/README.md")
    paths.extend(ROOT / "compression" / name for name in (
        "README.md", "AGENTS.md", "TODO.md", "bench/README.md",
    ))
    paths.extend((ROOT / "compression/algo").glob("*/*.md"))
    paths.extend(ROOT / "crypto" / name for name in (
        "README.md", "AGENTS.md", "TODO.md", "best.md", "BENCHMARKS.md", "algo/README.md", "bench/README.md",
    ))
    paths.extend(path for path in (ROOT / "crypto/algo").glob("*/*.md")
                 if not path.name.startswith("UPSTREAM-"))  # Frozen upstream snapshots keep original links.
    paths.extend((ROOT / "crypto/bench").glob("*.md"))
    paths.extend((ROOT / "crypto/research").glob("*.md"))
    paths.extend((ROOT / "tests/canisters").glob("*/README.md"))
    paths.extend((ROOT / "tests/authoring/fixtures").glob("*/README.md"))
    paths.extend(ROOT / name for name in RESEARCH_ENTRIES)
    for name in ("rrt", "rrts", "hrrt"):
        workspace = ROOT / name
        paths.extend((workspace / "README.md", workspace / "AGENTS.md"))
        for pattern in WORKSPACE_GUIDES:
            paths.extend(workspace.glob(pattern))
    return paths


def check_sdk_boundary(paths, engine):
    """GitHub cannot follow a parent-repository file link through a gitlink."""
    sdk_root = (ROOT / "cdk-rsx").resolve()
    prefixes = tuple(f"{SDK_REPOSITORY}/{kind}/" for kind in ("blob", "tree"))
    failures = []
    for path in sorted({Path(path).resolve() for path in paths}):
        if not path.is_file() or not path.is_relative_to(ROOT):
            continue
        text = path.read_text()
        # Qualification notes cite the exact implementation they checked.
        # Updating the factory pin must not rewrite those historical identities.
        historical = (path.is_relative_to(ROOT / 'verification/docs/reviews')
            or path.is_relative_to(ROOT / 'verification/docs/workstreams')
            or path == ROOT / 'verification/docs/allocator.md'
            or path.is_relative_to(ROOT / 'verification/research/experiments')
            or (path.is_relative_to(ROOT / 'research') and path.name != 'README.md'))
        for offset, target, undefined in engine.links(text):
            if undefined is not None:
                continue
            line = text.count("\n", 0, offset) + 1
            label = f"{path.relative_to(ROOT)}:{line}"
            local = engine.local_target(target)
            if local is not None and (path.parent / local).resolve().is_relative_to(sdk_root):
                failures.append(f"{label}: local target crosses the SDK submodule; use a pinned SDK repository URL: {target}")
            elif target.startswith(prefixes):
                parts = urlsplit(target).path.split("/", 5)
                if historical and len(parts) == 6 and re.fullmatch(r'[0-9a-f]{40}', parts[4]):
                    found = subprocess.run(['git', '-C', str(sdk_root), 'cat-file', '-e',
                        parts[4] + ':' + unquote(parts[5])], stdout=subprocess.DEVNULL,
                        stderr=subprocess.DEVNULL)
                    if found.returncode:
                        failures.append(f"{label}: missing historical SDK source {target}")
                elif len(parts) != 6 or parts[4] != SDK_REVISION:
                    failures.append(f"{label}: SDK target must use revision {SDK_REVISION}: {target}")
                elif not (sdk_root / unquote(parts[5])).exists():
                    failures.append(f"{label}: missing SDK target {target}")
    for failure in failures:
        print(failure, file=sys.stderr)
    return bool(failures)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", type=Path, help="check these Markdown files instead of current guides and navigation")
    args = parser.parse_args()
    engine_path = ROOT / "cdk-rsx/tools/check-docs.py"
    if not engine_path.is_file():
        parser.error("Initialize the pinned SDK with git submodule update --init --recursive")
    spec = importlib.util.spec_from_file_location("sdk_doc_links", engine_path)
    engine = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(engine)
    paths = args.files or current_paths()
    if check_sdk_boundary(paths, engine):
        return 1
    return engine.check_paths(paths, root=ROOT)


if __name__ == "__main__":
    raise SystemExit(main())
