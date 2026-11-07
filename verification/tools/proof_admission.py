"""Explicit admission of unchecked constructs in authored proof inputs.

This is a lexical authoring gate, not a proof of premises or Rust name resolution.
Each existing unchecked construct is identified by source, enclosing function,
kind, complete token digest and multiplicity, with an authored reason. A source
pin alone never authorizes adding another assumption or trusted helper.
Generated erasure targets retain their component's canonical/erasure controls.
"""
from collections import Counter
from functools import lru_cache
from pathlib import Path
import hashlib
import json
import re
import tomllib
from types import MappingProxyType

import rust_source

ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs'
POLICY = Path(__file__).with_suffix('.toml')
INPUTS = (Path(__file__), POLICY, *rust_source.INPUTS)


def require(ok, message):
    if not ok:
        raise RuntimeError('Proof premise admission: ' + message)


@lru_cache(maxsize=8)
def parse_policy(text):
    """Memoize only immutable policy values keyed by their complete contents."""
    def freeze(value):
        if isinstance(value, dict):
            return MappingProxyType({key: freeze(item) for key, item in value.items()})
        if isinstance(value, list):
            return tuple(map(freeze, value))
        return value
    return freeze(tomllib.loads(text))


def _end(items, start):
    """End of a source-known braced/declaration item, skipping its signature."""
    index, angles = start, 0
    while index < len(items):
        value = items[index].text
        if value in ('(', '[') or (value == '{' and angles):
            index = rust_source.closing(items, index) + 1
            continue
        if value == '<':
            angles += 1
        elif value == '>' and angles and (not index or items[index - 1].text != '-'):
            angles -= 1
        elif value == '{':
            return rust_source.closing(items, index)
        elif value == ';' and not angles:
            return index
        index += 1
    raise RuntimeError('Proof premise admission: incomplete unchecked item')


def _attribute_kinds(attribute):
    """Recognize privileged attributes, including nested cfg_attr branches."""
    if not attribute:
        return []
    if attribute[0].text == 'cfg_attr':
        require(len(attribute) > 2 and attribute[1].text == '(' and
                rust_source.closing(attribute, 1) == len(attribute) - 1,
                'unsupported conditional attribute')
        parts, start, index = [], 2, 2
        while index < len(attribute) - 1:
            value = attribute[index].text
            if value in ('(', '[', '{'):
                index = rust_source.closing(attribute, index) + 1
            elif value == ',':
                parts.append(attribute[start:index]);start = index = index + 1
            else:
                index += 1
        if start < len(attribute) - 1:
            parts.append(attribute[start:-1])
        require(len(parts) >= 2, 'conditional attribute needs a predicate and attribute')
        return [kind for part in parts[1:] for kind in _attribute_kinds(part)]
    names = [t.text for t in attribute]
    names = names[:names.index('(')] if '(' in names else names
    if names[-1] in ('trusted', 'extern_spec'):
        return [names[-1]]
    if names[:3] == ['kani', ':', ':'] and names[-1] in (
            'requires', 'ensures', 'modifies', 'stub', 'stub_verified'):
        return ['kani-contract']
    if names[-1] in ('external_body', 'external_fn_specification', 'external_trait_specification'):
        return ['verifier-external']
    return []


@lru_cache(maxsize=256)
def constructs(source):
    """Return immutable (kind, function, digest) entries, retaining duplicates."""
    items = rust_source.item_tokens(source)
    words = {t.text for t in items}
    if not (words & {'trusted', 'extern_spec', 'assume', 'admit', 'conjure',
                     'stub', 'stub_verified', 'external_body', 'external_fn_specification',
                     'external_trait_specification'} or
            ('kani' in words and words & {'requires', 'ensures', 'modifies'})):
        return ()
    functions = []
    for i in range(len(items) - 1):
        if items[i].text == 'fn' and re.fullmatch(r'[A-Za-z_]\w*', items[i + 1].text):
            functions.append((i, _end(items, i), items[i + 1].text))
    found = []

    def append(kind, begin, end, owner=None):
        regions = [r for r in functions if r[0] <= begin <= r[1]]
        owner = owner or (max(regions)[2] if regions else '<module>')
        payload = json.dumps([t.text for t in items[begin:end + 1]], separators=(',', ':'))
        found.append((kind, owner, hashlib.sha256(payload.encode()).hexdigest()))

    i = 0
    while i < len(items):
        value = items[i].text
        if value == '#' and i + 1 < len(items) and items[i + 1].text == '[':
            last = rust_source.closing(items, i + 1)
            kinds = _attribute_kinds(items[i + 2:last])
            if kinds:
                finish = _end(items, last + 1) if functions else len(items) - 1
                following = [r for r in functions if last < r[0] <= finish]
                if following:
                    owner = following[0][2]
                elif any(t.text == 'const' for t in items[last + 1:finish + 1]):
                    owner = '<constant>'
                else:
                    require(not functions, 'unchecked attribute is not attached to a declared function')
                    owner = '<attribute-fragment>'
                # Include adjacent specification attributes preceding this one.
                begin = i
                while begin >= 2 and items[begin - 1].text == ']':
                    prior = [n for n in range(begin - 1)
                             if items[n].text == '#' and items[n + 1].text == '['
                             and rust_source.closing(items, n + 1) == begin - 1]
                    if not prior:
                        break
                    begin = prior[-1]
                for kind in kinds:
                    append(kind, begin, finish, owner)
            i = last + 1
            continue
        if value in ('assume', 'admit', 'conjure', 'extern_spec'):
            marker = i + 1
            macro = marker < len(items) and items[marker].text == '!'
            if macro:
                marker += 1
            if marker < len(items) and items[marker].text in ('(', '[', '{') and (
                    not i or items[i - 1].text != 'fn') and (
                    value != 'admit' or macro or marker + 1 < len(items) and
                    items[marker].text == '(' and items[marker + 1].text == ')'):
                begin = i
                while begin >= 3 and [t.text for t in items[begin - 2:begin]] == [':', ':']:
                    begin -= 3
                append(value, begin, rust_source.closing(items, marker))
        # Named imports could otherwise hide the spelling from this lexical gate.
        if value == 'use':
            last = next((n for n in range(i + 1, len(items)) if items[n].text == ';'), None)
            require(last is not None, 'unterminated use item')
            if any(t.text in ('assume', 'admit', 'conjure', 'trusted', 'extern_spec',
                              'stub', 'stub_verified') for t in items[i + 1:last]):
                append('premise-import', i, last)
        i += 1
    return tuple(found)


def source_name(path, proof_root=PROOFS):
    """Use one policy namespace even when a runner stages a component subroot."""
    path = Path(path)
    return path.relative_to(PROOFS if path.is_relative_to(PROOFS) else proof_root).as_posix()


def audit_file(path, *, policy=None, proof_root=PROOFS):
    path, proof_root = Path(path), Path(proof_root)
    require(path.is_relative_to(proof_root) and path.is_file() and not path.is_symlink(),
            'nonregular authored proof input')
    policy = parse_policy(POLICY.read_text()) if policy is None else policy
    require(policy.get('schema_version') == 1, 'unsupported policy schema')
    name = source_name(path, proof_root)
    permits = policy.get('files', {}).get(name, [])
    expected = Counter()
    for permit in permits:
        require(isinstance(permit, (list, tuple)) and len(permit) == 4 and
                all(isinstance(p, str) for p in permit) and len(permit[3].strip()) >= 12 and
                re.fullmatch('[0-9a-f]{64}', permit[2]), 'invalid precise permit for ' + name)
        expected[tuple(permit[:3])] += 1
    actual = Counter(constructs(path.read_text()))
    require(actual == expected, 'unchecked constructs changed in ' + name +
            '; missing permits ' + str(list((actual - expected).elements())) +
            '; stale permits ' + str(list((expected - actual).elements())))


def audit_inputs(root, metadata):
    """Audit authored Rust inputs present in the runner's captured declaration."""
    root = Path(root)
    proof_root = root / 'verification/proofs'
    selected = set()
    declared = set()

    def visit(value):
        if isinstance(value, str):
            path = Path(value)
            if not path.is_absolute():
                path = root / path
            declared.add(path)
            if path.is_relative_to(proof_root) and path.suffix in ('.rs', '.attrs'):
                selected.add(path)
        elif isinstance(value, dict):
            for key, item in value.items():
                visit(key)
                visit(item)
        elif isinstance(value, (list, tuple)):
            for item in value:
                visit(item)

    visit(metadata)
    if not selected:
        return ()
    policy = parse_policy((root / POLICY.relative_to(ROOT)).read_text())
    require(all(root / helper.relative_to(ROOT) in declared for helper in INPUTS),
            'captured input closure omits premise policy/implementation/lexer')
    for path in sorted(selected):
        audit_file(path, policy=policy, proof_root=proof_root)
    return tuple(selected)
