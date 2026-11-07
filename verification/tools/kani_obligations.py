"""Source-declared Kani obligations, independent of successful verifier output.

This is a deliberately small lexer for the checked proof sources, not Rust macro
expansion or call-graph analysis. The reviewed manifest pins each complete input
file and declares the harness/helper functions whose assertion and cover macros
must survive into that harness's report. Unsupported macro syntax fails closed.
"""
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
import hashlib
import json
import re
import tomllib
from rust_source import Token, tokens, closing
import rust_source
import proof_admission


ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs'
MANIFEST = Path(__file__).with_suffix('.toml')
INPUTS = (Path(__file__), MANIFEST, *proof_admission.INPUTS)
_AUDITED_MANIFESTS = set()


def require(condition, message):
    if not condition:
        raise RuntimeError('Kani obligation inventory: ' + message)


# The lexer is shared with source selection; this module retains the narrower
# obligation grammar and owns semantic registration/admission.
def normalized(source):
    return tuple(token.text for token in tokens(source))


@lru_cache(maxsize=256)
def function_tokens(source, name):
    items = tokens(source)
    starts = [i for i in range(len(items) - 1)
              if items[i].text == 'fn' and items[i + 1].text == name]
    require(len(starts) == 1, 'missing or ambiguous source function ' + name)
    index = starts[0] + 2
    while index < len(items) and items[index].text != '{':
        require(items[index].text != ';', 'function has no body: ' + name)
        index = closing(items, index) + 1 if items[index].text in ('(', '[') else index + 1
    require(index < len(items), 'function has no body: ' + name)
    return tuple(items[index + 1:closing(items, index)])


def arguments(items):
    result, start, index = [], 0, 0
    while index < len(items):
        value = items[index].text
        if value in ('(', '[', '{'):
            index = closing(items, index) + 1
        elif value == ',':
            result.append(items[start:index])
            start = index = index + 1
        else:
            index += 1
    if start < len(items):
        result.append(items[start:])
    return result


@dataclass(frozen=True)
class Obligation:
    file: str
    line: int
    column: int
    category: str
    description: tuple

    def check(self, status=None):
        """Build a synthetic check for validator tests, never proof evidence."""
        return {'category': self.category,
                'description': ' '.join(self.description),
                'location': {'file': self.file, 'line': str(self.line), 'column': str(self.column)},
                'status': status or ('Satisfied' if self.category == 'cover' else 'Success')}


def source_obligations(path, name=None):
    path = Path(path).resolve()
    source = path.read_text()
    items = function_tokens(source, name) if name is not None else tokens(source)
    result = []
    for index, token in enumerate(items):
        require(token.text != 'macro_rules', 'expand proof macros explicitly before registration')
        require(not (token.text in ('debug_assert', 'debug_assert_eq', 'debug_assert_ne') and
                     index + 1 < len(items) and items[index + 1].text == '!'),
                'authored debug assertions need explicit unconditional semantic registration')
        if token.text not in ('assert', 'assert_eq', 'assert_ne', 'cover'):
            continue
        if index + 2 >= len(items) or items[index + 1].text != '!':
            continue
        opening = index + 2
        require(items[opening].text == '(', 'unsupported assertion delimiter')
        args = arguments(items[opening + 1:closing(items, opening)])
        category = 'cover' if token.text == 'cover' else 'assertion'
        minimum = 1 if token.text == 'assert' else 2
        if category == 'cover':
            require(index >= 3 and [t.text for t in items[index - 3:index]] == ['kani', ':', ':'],
                    'cover must be kani::cover!')
            require(len(args) == 2 and len(args[-1]) == 1 and args[-1][0].text.startswith('"'),
                    'cover needs one explicit literal identity')
            description = (json.loads(args[-1][0].text),)
            start = items[index - 3].offset
        elif len(args) == minimum:
            expression = tuple(t.text for t in args[0])
            if minimum == 2:
                operator = ('=', '=') if token.text == 'assert_eq' else ('!', '=')
                expression += operator + tuple(t.text for t in args[1])
            description = normalized('assertion failed:') + expression
            start = token.offset
        else:
            require(len(args) == minimum + 1 and len(args[-1]) == 1
                    and args[-1][0].text.startswith('"'), 'unsupported assertion message')
            description = (args[-1][0].text,)
            start = token.offset
        result.append(Obligation(str(path), source.count('\n', 0, start) + 1,
                                 start - source.rfind('\n', 0, start), category, description))
    require(len(result) == len(set(result)), 'duplicate source obligation')
    return result


def _descriptor(obligation):
    return hashlib.sha256(json.dumps(obligation.description,
                                    separators=(',', ':')).encode()).hexdigest()


def _separate_entrypoints(source):
    """Other explicitly annotated proof functions are separate claims, not helpers."""
    items = tokens(source)
    result = []
    for i in range(len(items) - 2):
        if [t.text for t in items[i:i + 2]] != ['#', '[']:
            continue
        end = closing(items, i + 1)
        attribute = [t.text for t in items[i + 2:end]]
        if attribute[:4] not in (['kani', ':', ':', 'proof'],
                                ['kani', ':', ':', 'proof_for_contract']):
            continue
        cursor = end + 1
        while cursor + 1 < len(items) and [t.text for t in items[cursor:cursor + 2]] == ['#', '[']:
            cursor = closing(items, cursor + 1) + 1
        while cursor < len(items) and items[cursor].text not in ('fn', '{', ';'):
            cursor += 1
        require(cursor + 1 < len(items) and items[cursor].text == 'fn',
                'proof attribute is not attached to a function')
        result.append(items[cursor + 1].text)
    return result


def manifest_obligations(manifest, proof_root=PROOFS):
    """Audit the authored macro population, separately from implicit safety VCs.

    Registration is a union across the manifest, not a demand that unrelated
    harnesses execute each other's assertions. The report gate below separately
    checks that an emitted authored macro belongs to its selected harness.
    """
    policy_text = proof_admission.POLICY.read_text()
    policy = proof_admission.parse_policy(policy_text)
    hashes = []
    for filename, expected in manifest['files'].items():
        path = proof_root / filename
        require(path.is_file() and not path.is_symlink(), 'missing reviewed source ' + filename)
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        require(digest == expected, 'source obligations changed without manifest review: ' + filename)
        hashes.append((filename, digest))
    key = (str(proof_root), json.dumps(manifest, sort_keys=True), policy_text, tuple(hashes))
    if key in _AUDITED_MANIFESTS:
        return
    declared = {}
    for harnesses in manifest['suites'].values():
        for selectors in harnesses.values():
            for selector in selectors:
                filename, function = selector.rsplit('::', 1)
                require(filename in manifest['files'], 'unbound helper source ' + filename)
                path = proof_root / filename
                declared.setdefault(filename, set()).update(source_obligations(path, function))
    for filename, digest in manifest['files'].items():
        path = proof_root / filename
        require(path.is_file() and not path.is_symlink() and
                hashlib.sha256(path.read_bytes()).hexdigest() == digest,
                'source obligations changed without manifest review: ' + filename)
        if path.suffix != '.rs':
            continue
        proof_admission.audit_file(path, policy=policy, proof_root=proof_root)
        policy_name = proof_admission.source_name(path, proof_root)
        if policy_name in policy.get('non_kani', {}):
            require(isinstance(policy['non_kani'][policy_name], str) and
                    len(policy['non_kani'][policy_name].strip()) >= 12,
                    'non-Kani population needs an explicit reason: ' + filename)
            require(filename not in declared,
                    'non-Kani source cannot also supply harness obligations: ' + filename)
            continue
        found = set(source_obligations(path))
        for harness, function, descriptor, reason in policy.get('branch_unreachable', {}).get(policy_name, []):
            require(isinstance(harness, str) and len(reason.strip()) >= 12 and
                    sum(_descriptor(item) == descriptor for item in source_obligations(path, function)) == 1,
                    'stale or ambiguous specialized branch exclusion: ' + filename)
        separate = set()
        for name in _separate_entrypoints(path.read_text()):
            separate.update(source_obligations(path, name))
        # Per-action manifests may select a positive or negative entrypoint
        # from the same file. Other annotated harnesses are not helper claims.
        # If their checks appear in this report, validate() still rejects them.
        found -= separate - declared.get(filename, set())
        extra = found - declared.get(filename, set())
        permits = policy.get('assertion_exclusions', {}).get(policy_name, [])
        allowed = set()
        for mode, function, descriptor, reason in permits:
            require(mode in ('compile-time', 'forbidden-call', 'native-helper') and len(reason.strip()) >= 12,
                    'invalid authored assertion exclusion')
            candidates = (source_obligations(path, function) if function else source_obligations(path))
            matches = [x for x in candidates if _descriptor(x) == descriptor]
            require(len(matches) == 1, 'stale or ambiguous authored assertion exclusion: ' + filename)
            if mode == 'compile-time':
                source = path.read_text();offset = source.splitlines(keepends=True)
                byte = sum(map(len, offset[:matches[0].line - 1])) + matches[0].column - 1
                lexical = tokens(source)
                constants = [(t.offset, proof_admission._end(lexical, i))
                             for i, t in enumerate(lexical[:-2])
                             if t.text == 'const' and
                             [x.text for x in lexical[i + 1:i + 3]] == ['_', ':']]
                require(any(start <= byte <= lexical[end].offset for start, end in constants),
                        'compile-time assertion moved into runtime code: ' + filename)
            allowed.update(matches)
        require(extra == allowed,
                'authored assertions/covers lack explicit helper registration: ' + filename +
                ' at ' + str(sorted((x.line, x.column) for x in extra - allowed)))
    # Content, policy and complete manifest are keys; edits cannot inherit an
    # earlier admission. Keep this per-process memo bounded for fixture runs.
    if len(_AUDITED_MANIFESTS) >= 64:
        _AUDITED_MANIFESTS.clear()
    _AUDITED_MANIFESTS.add(key)


def required(suite, harnesses, *, manifest=None, proof_root=PROOFS):
    manifest = tomllib.loads(MANIFEST.read_text()) if manifest is None else manifest
    require(suite in manifest['suites'], 'no qualified source inventory for suite ' + suite)
    entries = manifest['suites'][suite]
    require(set(entries) == set(harnesses), 'harness/source inventory mismatch: ' + suite)
    result = {}
    for harness, selectors in entries.items():
        obligations = []
        require(len(selectors) == len(set(selectors)), 'duplicate helper selector')
        for selector in selectors:
            filename, function = selector.rsplit('::', 1)
            path = proof_root / filename
            require(filename in manifest['files'] and path.is_file(), 'missing reviewed source ' + filename)
            require(hashlib.sha256(path.read_bytes()).hexdigest() == manifest['files'][filename],
                    'source obligations changed without manifest review: ' + filename)
            obligations += source_obligations(path, function)
        excluded = manifest.get('excluded', {}).get(harness, [])
        policy = proof_admission.parse_policy(proof_admission.POLICY.read_text())
        for expression in excluded:
            matches = [item for item in obligations
                       if item.category == 'assertion' and item.description == normalized(expression)]
            require(len(matches) == 1, 'missing or ambiguous compile-time exclusion')
            item = matches[0]
            name = proof_admission.source_name(Path(item.file), proof_root)
            permits = policy.get('branch_unreachable', {}).get(name, [])
            require(sum(row[0] == harness and row[2] == _descriptor(item) and
                        len(row[3].strip()) >= 12 and
                        item in source_obligations(Path(item.file), row[1]) for row in permits) == 1,
                    'specialized branch exclusion needs a precise authored reason: ' + harness)
            obligations.remove(matches[0])
        require(obligations, 'empty semantic inventory: ' + harness)
        require(len(obligations) == len(set(obligations)), 'overlapping helper inventories')
        result[harness] = obligations
    manifest_obligations(manifest, proof_root)
    return result


def check_identity(check):
    location = check.get('location')
    if not isinstance(location, dict) or not all(key in location for key in ('file', 'line', 'column')):
        return None
    try:
        category = check['category']
        description = ((check['description'],) if category == 'cover'
                       else normalized(check['description']))
        return Obligation(str(Path(location['file']).resolve()), int(location['line']),
                          int(location['column']), category, description)
    except (TypeError, ValueError, KeyError):
        return None


def validate(checks, obligations, harness, *, negative=False, unreachable=None):
    # Some dedicated fatal-boundary consumers prove a named no-return marker
    # unreachable, then independently require its exact fatal panic/check.
    # Such authored exceptions must stay in the full inventory with a reason.
    unreachable = {} if unreachable is None else unreachable
    require(isinstance(unreachable, dict) and set(unreachable) <= set(obligations) and
            all(isinstance(reason, str) and len(reason.strip()) >= 12
                for reason in unreachable.values()), 'invalid explicit no-return obligation')
    identities = [check_identity(check) for check in checks]
    for required_check in obligations:
        require(identities.count(required_check) == 1,
                'missing, replaced or duplicate required ' + required_check.category + ' in '
                + harness + ' at ' + required_check.file + ':' + str(required_check.line))
        if required_check.category == 'assertion':
            status = checks[identities.index(required_check)]['status']
            allowed_status = (('Unreachable',) if required_check in unreachable else
                              ('Success', 'Failure') if negative else ('Success',))
            require(status in allowed_status,
                    'required semantic assertion is not reachable: ' + harness + ' at '
                    + required_check.file + ':' + str(required_check.line))
    # Covers establish specifically named witnesses, so an unregistered cover
    # is also a manifest error. Compiler/library safety checks remain permitted
    # and all their statuses are validated by kani.validate_report.
    require(all(identity is not None for check, identity in zip(checks, identities)
                if check['category'] == 'cover'), 'cover has no source identity')
    require({item for item in identities if item is not None and item.category == 'cover'}
            == {item for item in obligations if item.category == 'cover'},
            'unexpected cover identity: ' + harness)
    # Compiler-generated bounds/overflow/forbidden-call checks may legitimately
    # be unreachable. A syntactic authored macro in our proof tree is different:
    # reaching or emitting it requires this harness to declare it explicitly.
    policy = proof_admission.parse_policy(proof_admission.POLICY.read_text())
    authored = {}
    for check, identity in zip(checks, identities):
        if identity is None or identity in obligations:
            continue
        path = Path(identity.file)
        if not path.is_relative_to(PROOFS) or not path.is_file():
            continue
        name = path.relative_to(PROOFS).as_posix()
        if path not in authored:
            authored[path] = set(source_obligations(path))
        macros = authored[path]
        if identity not in macros:
            continue
        allowed = [row for row in policy.get('assertion_exclusions', {}).get(name, [])
                   if row[2] == _descriptor(identity)]
        branches = [row for row in policy.get('branch_unreachable', {}).get(name, [])
                    if row[0] == harness and row[2] == _descriptor(identity) and
                    len(row[3].strip()) >= 12 and
                    identity in source_obligations(path, row[1])]
        require((len(branches) == 1 and check['status'] == 'Unreachable') or
                (len(allowed) == 1 and (
                    allowed[0][0] == 'compile-time' or
                    allowed[0][0] == 'forbidden-call' and check['status'] == 'Unreachable')),
                'emitted authored assertion is not registered for harness ' + harness +
                ' at ' + name + ':' + str(identity.line))
