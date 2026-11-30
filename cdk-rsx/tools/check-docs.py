#!/usr/bin/env python3
"""Check SDK Markdown links within the unified repository checkout."""
import argparse
import html
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]
ENTRIES = (
    "README.md", "AGENTS.md",
)


def blank(text):
    return re.sub(r"[^\n]", " ", text)


def prose(text):
    """Keep source line numbers while excluding examples and comments."""
    text = re.sub(r"<!--[\s\S]*?-->", lambda match: blank(match[0]), text)
    lines, fence = [], None
    for line in text.splitlines(keepends=True):
        marker = re.match(r"^ {0,3}(`{3,}|~{3,})", line)
        if fence:
            lines.append(blank(line))
            if marker and marker[1][0] == fence[0] and len(marker[1]) >= len(fence):
                fence = None
        elif marker:
            fence = marker[1]
            lines.append(blank(line))
        else:
            lines.append(blank(line) if line.startswith(("    ", "\t")) else line)
    return re.sub(r"(`+)([\s\S]*?)\1", lambda match: blank(match[0]), "".join(lines))


def destination_span(text, start):
    """Locate a Markdown destination, including angle paths and nested parentheses."""
    index, depth = start, 0
    if text[start:start + 1] == "<":
        end = text.find(">", start + 1)
        return (start + 1, end) if end >= 0 else (start, start)
    while index < len(text):
        char = text[index]
        if char == "\\" and index + 1 < len(text):
            index += 2
            continue
        if char.isspace() or char == ")" and depth == 0:
            break
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        index += 1
    return start, index


def link_spans(text):
    text = prose(text)
    definitions = {}
    normalize = lambda label: " ".join(label.split()).casefold()
    pattern = r"^ {0,3}\[([^\]\n]+)\]:[ \t]*(?:\n[ \t]+)?"
    for match in re.finditer(pattern, text, re.M):
        definitions.setdefault(normalize(match[1]), destination_span(text, match.end()))
    text = re.sub(pattern + r"[^\n]*", lambda match: blank(match[0]), text, flags=re.M)
    for match in re.finditer(r"(?<!\\)\]\([ \t\n]*", text):
        yield match.start(), destination_span(text, match.end()), None
    references = list(re.finditer(r"(?<!\\)\[([^\]\n]+)\][ \t]*\[([^\]\n]*)\]", text))
    for match in references:
        label = normalize(match[2] or match[1])
        yield match.start(), definitions.get(label), None if label in definitions else label
    for match in re.finditer(r"(?<!\\)\[([^\]\n]+)\](?![\[(])", text):
        label = normalize(match[1])
        if label in definitions and not any(full.start() <= match.start() < full.end() for full in references):
            yield match.start(), definitions[label], None


def links(text):
    for offset, span, undefined in link_spans(text):
        yield offset, text[slice(*span)] if span else "", undefined


def link_destination(target):
    return html.unescape(re.sub(r"\\([!\"#$%&'()*+,\-./:;<=>?@\[\]\\^_`{|}~])", r"\1", target))


def local_target(target):
    target = link_destination(target)
    if not target or target.startswith(("#", "//")):
        return None
    if "://" not in target:
        target = re.sub(r":\d+(?::\d+)?(?=[?#]|$)", "", target)
    parsed = urlsplit(target)
    if parsed.scheme or parsed.netloc or not parsed.path:
        return None
    return unquote(parsed.path)


def check_paths(paths, *, root):
    """Require local documents and their targets to stay inside the checkout."""
    root = root.resolve()
    paths = sorted({Path(path).resolve() for path in paths})
    failures, checked = set(), 0
    for path in paths:
        label = path.relative_to(root) if path.is_relative_to(root) else path
        if not path.is_relative_to(root):
            failures.add(f"{label}: documentation is outside the repository")
            continue
        if not path.is_file():
            failures.add(f"{label}: missing documentation file")
            continue
        text = path.read_text()
        for offset, target, undefined in links(text):
            line = text.count("\n", 0, offset) + 1
            if undefined is not None:
                failures.add(f"{label}:{line}: undefined link reference [{undefined}]")
                continue
            local = local_target(target)
            if local is not None:
                checked += 1
                target_path = (path.parent / local).resolve()
                if not target_path.is_relative_to(root):
                    failures.add(f"{label}:{line}: local target is outside the repository: {target}")
                elif not target_path.exists():
                    failures.add(f"{label}:{line}: missing local target {target}")
    for failure in sorted(failures):
        print(failure, file=sys.stderr)
    if failures:
        print(f"{len(failures)} documentation link error(s) in {len(paths)} scoped files.", file=sys.stderr)
        return 1
    print(f"Checked {checked} local links in {len(paths)} Markdown files.")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", type=Path, help="check these Markdown files instead of the SDK documentation")
    args = parser.parse_args()
    paths = args.files or [
        *(ROOT / name for name in ENTRIES), *(ROOT.parent / "docs").rglob("*.md"),
        *(path for path in (ROOT / "crates").rglob("*.md")
          if not {"vendor", "tmp", "target", "node_modules", ".rustup"} & set(path.parts)
          and not path.name.startswith("UPSTREAM-")),
        *(ROOT / "tools").rglob("*.md"),
    ]
    return check_paths(paths, root=ROOT.parent)


if __name__ == "__main__":
    raise SystemExit(main())
