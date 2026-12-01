"""Project canonical Markdown links into SDK release layouts."""

from contextlib import redirect_stdout
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
from urllib.parse import quote, urlsplit, urlunsplit


CHECKER = runpy.run_path(str(Path(__file__).resolve().parents[2] / "cdk-rsx/tools/check-docs.py"))
LICENSE_MAP = Path("LICENSE.md")
SHARED_GUIDES = (
    "README.md", "building.md", "compatibility.md", "crates.md", "engines.md",
    "evolution.md", "orchestration.md", "profiling.md", "runtime-memory.md",
)
QUICKSTART = Path("tests/canisters/quickstart")
QUICKSTART_RELEASE = Path("examples/quickstart")
EXAMPLES = {
    QUICKSTART: QUICKSTART_RELEASE,
    Path("tests/canisters/hylix-quickstart"): Path("examples/hylix-quickstart"),
    Path("tests/canisters/rrt-chat"): Path("examples/rrt-chat"),
    Path("tests/canisters/ashroot-probe"): Path("examples/ashroot-mixed"),
    Path("tests/canisters/rrt-callback-probe"): Path("examples/reactor-peer"),
    Path("tests/canisters/rrt-pending-local-probe"): Path("examples/takt-pending"),
    Path("tests/canisters/rechain-archive-reader-probe"): Path("examples/rechain-archive-reader"),
    Path("tests/canisters/engine-composition-probe"): Path("examples/engine-composition-probe"),
}
POCKETIC_HOST = Path("tests/pocketic")
POCKETIC_RELEASE = Path("tools/pocketic-quickstart")


def documents(root):
    return sorted(path for path in root.rglob("*.md")
                  if "vendor" not in path.relative_to(root).parts
                  and path.name != "LICENSE-ICP3V.md"
                  and not path.name.startswith("UPSTREAM-"))


def rebase_links(text, resolve):
    replacements = {}
    for _, span, undefined in CHECKER["link_spans"](text):
        if undefined is not None:
            raise ValueError(f"undefined link reference [{undefined}]")
        if span is None or span in replacements:
            continue
        target = text[slice(*span)]
        local = CHECKER["local_target"](target)
        if local is not None:
            replacements[span] = resolve(target, local)
    for (start, end), replacement in sorted(replacements.items(), reverse=True):
        text = text[:start] + replacement + text[end:]
    return text


def suffix(target):
    target = CHECKER["link_destination"](target)
    path = re.split(r"[?#]", target, maxsplit=1)[0]
    line = re.search(r":(\d+)(?::\d+)?$", path)
    parsed = urlsplit(target)
    return urlunsplit(("", "", "", parsed.query, parsed.fragment or (f"L{line[1]}" if line else "")))


def project(checkout, bundle, repository, commit, members, *, git_root=None, license_links=None):
    """Create release docs without changing authored files or extracted crate bytes."""
    sdk = checkout / "cdk-rsx"
    packages = [sdk / member for member in members]
    tracked = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", "-z", commit], cwd=git_root or checkout, text=True,
    )
    files = {Path(name) for name in tracked.split("\0") if name}
    directories = {parent for path in files for parent in path.parents}
    sources = {path: sdk / path.relative_to(bundle) for path in documents(bundle)}
    license_links = license_links or {}
    guides = [(LICENSE_MAP, LICENSE_MAP), *((Path("docs") / name, Path("docs") / name)
                                             for name in SHARED_GUIDES)]
    guides.extend((source / "README.md", destination / "README.md")
                  for source, destination in EXAMPLES.items())
    for original, relative in guides:
        destination = bundle / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(checkout / original, destination)
        sources[destination] = checkout / original

    def bundled(path):
        if path == checkout / LICENSE_MAP:
            return bundle / LICENSE_MAP
        if path.is_relative_to(sdk):
            return bundle / path.relative_to(sdk)
        for source, destination in EXAMPLES.items():
            if path.is_relative_to(checkout / source):
                return bundle / destination / path.relative_to(checkout / source)
        if path.is_relative_to(checkout / POCKETIC_HOST):
            return bundle / POCKETIC_RELEASE / path.relative_to(checkout / POCKETIC_HOST)
        if path.is_relative_to(checkout / "docs"):
            return bundle / path.relative_to(checkout)
        return None

    for destination, source in sources.items():
        package = next((root for root in packages if source.is_relative_to(root)), None)

        def resolve(target, local):
            actual = (source.parent / local).resolve()
            if not actual.is_relative_to(checkout):
                raise ValueError(f"link escapes checkout: {target}")
            if license_copy := license_links.get(package, {}).get(actual):
                relative = os.path.relpath(license_copy, destination.parent)
                return quote(relative, safe="/") + suffix(target)
            if package is not None and actual.is_relative_to(package):
                return target
            in_bundle = bundled(actual)
            if package is None and in_bundle is not None and in_bundle.exists():
                relative = os.path.relpath(in_bundle, destination.parent)
                return quote(relative, safe="/") + suffix(target)
            path = actual.relative_to(checkout)
            if path not in files and path not in directories:
                raise ValueError(f"link target absent at {commit}: {target}")
            kind = "blob" if path in files else "tree"
            return f"{repository}/{kind}/{commit}/{quote(path.as_posix(), safe='/')}" + suffix(target)

        original = destination.read_text()
        try:
            projected = rebase_links(original, resolve)
        except ValueError as error:
            raise ValueError(f"{source.relative_to(checkout)}: {error}") from error
        if projected != original:
            destination.write_text(projected)


def check(root):
    with redirect_stdout(sys.stderr):
        if CHECKER["check_paths"](documents(root), root=root):
            raise ValueError(f"unresolved documentation links in {root}")
