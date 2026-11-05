"""Source-declared Kani obligations, independent of successful verifier output.

This is a deliberately small lexer for the checked proof sources, not Rust macro
expansion or call-graph analysis. The reviewed manifest pins each complete input
file and declares the harness/helper functions whose assertion and cover macros
must survive into that harness's report. Unsupported macro syntax fails closed.
"""
from dataclasses import dataclass
from pathlib import Path
import hashlib
import json
import re
import tomllib


ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs'
MANIFEST = Path(__file__).with_suffix('.toml')
INPUTS = (Path(__file__), MANIFEST)


def require(condition, message):
    if not condition:
        raise RuntimeError('Kani obligation inventory: ' + message)


@dataclass(frozen=True)
class Token:
    text: str
    offset: int


def tokens(source):
    """Keep literals intact and positions exact; discard whitespace/comments."""
    result, cursor = [], 0
    while cursor < len(source):
        start = cursor
        if source[cursor].isspace():
            cursor += 1
            continue
        if source.startswith('//', cursor):
            end = source.find('\n', cursor)
            cursor = len(source) if end < 0 else end
            continue
        if source.startswith('/*', cursor):
            cursor += 2
            depth = 1
            while depth:
                require(cursor < len(source), 'unterminated block comment')
                if source.startswith('/*', cursor):
                    depth += 1
                    cursor += 2
                elif source.startswith('*/', cursor):
                    depth -= 1
                    cursor += 2
                else:
                    cursor += 1
            continue
        # No admitted obligation uses raw strings. Refuse them instead of
        # interpreting braces or comment markers in a new literal grammar.
        require(not re.match(r'(?:b|c)?r#*"', source[cursor:]), 'raw string needs lexer review')
        literal = re.match(r'(?:b|c)?"(?:[^"\\]|\\.)*"', source[cursor:], re.S)
        char = re.match(r"(?:b)?'(?:[^'\\\n]|\\.)'", source[cursor:])
        word = re.match(r'[A-Za-z_][A-Za-z_0-9]*|[0-9][A-Za-z_0-9]*', source[cursor:])
        match = literal or char or word
        if match:
            cursor += len(match[0])
        else:
            require(source[cursor] != '"', 'unterminated string')
            cursor += 1
        result.append(Token(source[start:cursor], start))
    return result


def normalized(source):
    return tuple(token.text for token in tokens(source))


def closing(items, opening):
    pairs = {'(': ')', '[': ']', '{': '}'}
    stack = []
    for index in range(opening, len(items)):
        value = items[index].text
        if value in pairs:
            stack.append(pairs[value])
        elif value in pairs.values():
            require(stack and stack.pop() == value, 'unbalanced token tree')
            if not stack:
                return index
    raise RuntimeError('Kani obligation inventory: unclosed token tree')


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
    return items[index + 1:closing(items, index)]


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


def source_obligations(path, name):
    path = Path(path).resolve()
    source = path.read_text()
    items = function_tokens(source, name)
    result = []
    for index, token in enumerate(items):
        require(token.text != 'macro_rules', 'expand proof macros explicitly before registration')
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
        for expression in excluded:
            matches = [item for item in obligations
                       if item.category == 'assertion' and item.description == normalized(expression)]
            require(len(matches) == 1, 'missing or ambiguous compile-time exclusion')
            obligations.remove(matches[0])
        require(obligations, 'empty semantic inventory: ' + harness)
        require(len(obligations) == len(set(obligations)), 'overlapping helper inventories')
        result[harness] = obligations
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


def validate(checks, obligations, harness, *, negative=False):
    identities = [check_identity(check) for check in checks]
    for required_check in obligations:
        require(identities.count(required_check) == 1,
                'missing, replaced or duplicate required ' + required_check.category + ' in '
                + harness + ' at ' + required_check.file + ':' + str(required_check.line))
        if required_check.category == 'assertion':
            status = checks[identities.index(required_check)]['status']
            require(status in (('Success', 'Failure') if negative else ('Success',)),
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
