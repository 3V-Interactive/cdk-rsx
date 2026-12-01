#!/usr/bin/env python3
"""Check current Newstack guides and research navigation with the SDK link engine."""
import argparse
import importlib.util
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
HISTORICAL_SDK_REPOSITORY = "https://github.com/Neutrinomic/cdk-rsx"
# Published counterparts for the cited paths verified during the history rewrite.
HISTORICAL_SDK_PUBLICATION_REVISIONS = {
    "409a7176096c06c2dd9b7e491e8dc630951e83b4": "66cf55e42ea23810546c5361c10dd5168f833728",
    "16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3": "c94343e76305ec64d93a3d9c9466ebf0c48d6994",
}
RESEARCH_ENTRIES = (
    "research/README.md",
    "research/experiments/README.md",
    "research/experiments/ashroot/README.md",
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
def maintained_markdown(directory):
    """Check authored guides, preserving frozen vendored documentation as source."""
    return (path for path in directory.rglob("*.md")
            if not {"vendor", "tmp", "target", "node_modules", ".rustup"} & set(path.relative_to(ROOT).parts)
            and not path.name.startswith("UPSTREAM-")
            and not path.is_relative_to(ROOT / "benches/rrt/controls/motoko/takt-fourcans"))


def current_paths():
    paths = [ROOT / name for name in (
        "README.md", "AGENTS.md", "benches/README.md", "tests/README.md",
        "tests/authoring/README.md", "tests/pocketic/README.md",
        "tests/fuzz/README.md", "tests/fuzz/AGENTS.md", "tests/verification/README.md",
    )]
    paths.extend(maintained_markdown(ROOT / "docs"))
    sdk = ROOT / "cdk-rsx"
    paths.extend(sdk / name for name in ("README.md", "AGENTS.md"))
    for directory in ("crates", "tools"):
        paths.extend(maintained_markdown(sdk / directory))
    paths.extend(ROOT / "verification" / name for name in ("README.md", "AGENTS.md"))
    paths.extend(maintained_markdown(ROOT / "verification/docs"))
    paths.extend(maintained_markdown(ROOT / "verification/proofs"))
    paths.extend(maintained_markdown(ROOT / "benches"))
    paths.extend((ROOT / "tests/canisters").glob("*/README.md"))
    paths.extend((ROOT / "tests/authoring/fixtures").glob("*/README.md"))
    paths.extend(ROOT / name for name in RESEARCH_ENTRIES)
    paths.extend(ROOT / name for name in (
        "research/crypto/README.md", "research/crypto/experiments/README.md",
        "research/crypto/benchmarks/README.md",
        "research/verification/README.md", "research/verification/experiments/README.md",
        "research/verification/reviews/README.md",
        "research/verification/qualifications/README.md", "tests/rrt-chat/README.md",
    ))
    return paths


def historical(path):
    """Qualification citations retain the exact source they originally checked."""
    return (path.is_relative_to(ROOT / 'research/verification/reviews')
        or path.is_relative_to(ROOT / 'verification/docs/workstreams')
        or path.is_relative_to(ROOT / 'research/verification/experiments')
        or (path.is_relative_to(ROOT / 'research') and path.name != 'README.md'))


def check_sdk_citations(paths, engine):
    """Current SDK links are local; historical SDK citations are immutable."""
    prefixes = tuple(f"{HISTORICAL_SDK_REPOSITORY}/{kind}/" for kind in ("blob", "tree"))
    failures = []
    for path in sorted({Path(path).resolve() for path in paths}):
        if not path.is_file() or not path.is_relative_to(ROOT):
            continue
        text = path.read_text()
        for offset, target, undefined in engine.links(text):
            if undefined is not None:
                continue
            line = text.count("\n", 0, offset) + 1
            label = f"{path.relative_to(ROOT)}:{line}"
            if target.startswith(prefixes):
                parts = urlsplit(target).path.split("/", 5)
                if historical(path) and len(parts) == 6 and re.fullmatch(r'[0-9a-f]{40}', parts[4]):
                    original = parts[4]
                    source_path = unquote(parts[5])
                    published = HISTORICAL_SDK_PUBLICATION_REVISIONS.get(original)
                    revisions = (original, published) if published else (original,)
                    found = any(subprocess.run(
                        ['git', '-C', str(ROOT), 'cat-file', '-e', f'{revision}:{source_path}'],
                        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                    ).returncode == 0 for revision in revisions)
                    if not found:
                        failures.append(f"{label}: missing historical SDK source {target}")
                elif historical(path):
                    failures.append(f"{label}: historical SDK target must use an exact commit: {target}")
                else:
                    failures.append(f"{label}: current SDK target must use a local repository link: {target}")
    for failure in failures:
        print(failure, file=sys.stderr)
    return bool(failures)


def check_authored_targets(paths, engine):
    """Local caches and empty leftover directories must not hide clone failures."""
    names = subprocess.check_output([
        "git", "ls-files", "--cached", "--others", "--exclude-standard", "-z",
    ], cwd=ROOT).decode().split("\0")
    files = {(ROOT / name).resolve() for name in names
             if name and (ROOT / name).is_file()}
    directories = {ROOT.resolve()}
    for path in files:
        if path.is_relative_to(ROOT):
            directories.update(parent for parent in path.parents if parent.is_relative_to(ROOT))
    failures = []
    for path in sorted({Path(path).resolve() for path in paths}):
        if not path.is_file() or not path.is_relative_to(ROOT):
            continue
        source = path.read_text()
        for offset, target, undefined in engine.links(source):
            local = engine.local_target(target) if undefined is None else None
            if local is None:
                continue
            destination = (path.parent / local).resolve()
            if destination.exists() and destination not in files and destination not in directories:
                line = source.count("\n", 0, offset) + 1
                failures.append(f"{path.relative_to(ROOT)}:{line}: local target has no authored source: {target}")
    for failure in failures:
        print(failure, file=sys.stderr)
    return bool(failures)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", type=Path, help="check these Markdown files instead of current guides and navigation")
    args = parser.parse_args()
    engine_path = ROOT / "cdk-rsx/tools/check-docs.py"
    if not engine_path.is_file():
        parser.error("Missing tracked SDK documentation checker: cdk-rsx/tools/check-docs.py")
    spec = importlib.util.spec_from_file_location("sdk_doc_links", engine_path)
    engine = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(engine)
    paths = args.files or current_paths()
    failed = check_sdk_citations(paths, engine)
    failed |= check_authored_targets(paths, engine)
    if failed:
        return 1
    return engine.check_paths(paths, root=ROOT)


if __name__ == "__main__":
    raise SystemExit(main())
