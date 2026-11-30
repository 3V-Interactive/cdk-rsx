#!/usr/bin/env python3
"""Check SDK package ownership and the repository's source/document boundaries."""
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SDK = ROOT / "cdk-rsx"


def main():
    problems = []
    workspace = tomllib.loads((SDK / "Cargo.toml").read_text())["workspace"]
    members = set(workspace["members"])
    discovered = {
        str(path.parent.relative_to(SDK))
        for pattern in ("crates/*/Cargo.toml", "crates/crypto/*/Cargo.toml",
                        "crates/compression/*/Cargo.toml")
        for path in SDK.glob(pattern)
    }
    for missing in sorted(discovered - members):
        problems.append(f"Unregistered SDK crate: {missing}")
    for member in sorted(members):
        directory = SDK / member
        manifest = directory / "Cargo.toml"
        if not manifest.is_file():
            problems.append(f"Missing workspace manifest: {member}")
            continue
        data = tomllib.loads(manifest.read_text())
        package = data["package"]
        relative = directory.relative_to(SDK / "crates")
        if relative.parts[:2] == ("crypto", "vendor"):
            # Vendored backends keep upstream directories and use SDK registry names.
            name_matches = package["name"].startswith("cdk-rsx-crypto-")
        else:
            expected = ("cdk-rsx-" + "-".join(relative.parts)
                        if relative.parts[0] in ("crypto", "compression") else directory.name)
            name_matches = package["name"] == expected
        if not name_matches:
            problems.append(f"Package name/layout disagree: {member}: {package['name']}")
        readme = package.get("readme", "README.md")
        if not isinstance(readme, str) or not (directory / readme).is_file():
            problems.append(f"Missing packaged crate README: {member}")
        elif not (directory / readme).resolve().is_relative_to(directory.resolve()):
            problems.append(f"Crate README must live in its package: {member}")
        if not package.get("repository"):
            problems.append(f"Missing crate repository metadata: {member}")
        sections = [data]
        sections.extend(data.get("target", {}).values())
        for section in sections:
            for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
                for name, dependency in section.get(kind, {}).items():
                    if not isinstance(dependency, dict) or "path" not in dependency:
                        continue
                    target = (directory / dependency["path"]).resolve()
                    if not (target / "Cargo.toml").is_file():
                        problems.append(f"Dangling {kind}: {member}: {name}: {target}")
                    elif not target.is_relative_to((ROOT / "cdk-rsx").resolve()):
                        problems.append(f"SDK package depends on harness source: {member}: {name}")

    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode().split("\0")
    for name in filter(None, tracked):
        path = Path(name)
        if path.parts[0] in ("bench", "crypto", "compression", "fuzz"):
            problems.append(f"Retired source root is tracked: {name}")
        if "research" in path.parts and path.parts[0] != "research":
            problems.append(f"Research must live under research/: {name}")
        if name.startswith("cdk-rsx/ver1/"):
            problems.append(f"SDK source must live directly under cdk-rsx/: {name}")
        if name.startswith("cdk-rsx/docs/"):
            problems.append(f"SDK overview belongs in docs/ and crate guides in their crates: {name}")
    if not (ROOT / "docs/README.md").is_file():
        problems.append("Missing SDK documentation entry point: docs/README.md")
    if not (ROOT / "benches/README.md").is_file():
        problems.append("Missing shared benchmark index: benches/README.md")
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        print(f"FAIL: {len(problems)} layout violations", file=sys.stderr)
        return 1
    print(f"PASS: {len(members)} SDK packages, grouped algorithms, owned READMEs and unified docs/research/benches")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
