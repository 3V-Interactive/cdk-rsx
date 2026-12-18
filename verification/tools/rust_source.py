"""Small lexical source operations shared by proof staging and inventories.

This preserves byte offsets and literal spelling. It is not a Rust parser or
macro expander: callers still own source identities, item signatures and the
correspondence between selected items and checked algorithms.
"""
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
import re

INPUTS = (Path(__file__),)


def require(condition, message):
    if not condition:
        raise RuntimeError('Rust source: ' + message)


def replace_once(source, old, new=''):
    """Apply one reviewed source substitution and reject missing or ambiguous matches."""
    require(source.count(old) == 1, 'missing or ambiguous replacement')
    return source.replace(old, new)


@dataclass(frozen=True)
class Token:
    text: str
    offset: int


def tokens(source, *, raw_strings=False):
    """Keep literals/positions exact and discard whitespace and comments.

    Obligation inventories retain their narrower, explicitly reviewed literal
    grammar by default. Item selection admits Rust raw literals, whose contents
    must never contribute delimiters or source anchors.
    """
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
        raw = re.match(r'(?:b|c)?r(#+)?"', source[cursor:])
        if raw:
            require(raw_strings, 'raw string needs lexer review')
            terminator = '"' + (raw[1] or '')
            end = source.find(terminator, cursor + len(raw[0]))
            require(end >= 0, 'unterminated raw string')
            cursor = end + len(terminator)
        else:
            literal = re.match(r'(?:b|c)?"(?:[^"\\]|\\.)*"', source[cursor:], re.S)
            char_pattern = (r"(?:b)?'(?:[^'\\\n]|\\(?:u\{[0-9A-Fa-f_]+\}|x[0-9A-Fa-f]{2}|.))'"
                            if raw_strings else r"(?:b)?'(?:[^'\\\n]|\\.)'")
            char = re.match(char_pattern, source[cursor:])
            word = re.match(r'[A-Za-z_][A-Za-z_0-9]*|[0-9][A-Za-z_0-9]*', source[cursor:])
            match = literal or char or word
            if match:
                cursor += len(match[0])
            else:
                require(source[cursor] != '"', 'unterminated string')
                cursor += 1
        result.append(Token(source[start:cursor], start))
    return result


def closing(items, opening):
    pairs = {'(': ')', '[': ']', '{': '}'}
    require(0 <= opening < len(items) and items[opening].text in pairs,
            'opening delimiter required')
    stack = []
    for index in range(opening, len(items)):
        value = items[index].text
        if value in pairs:
            stack.append(pairs[value])
        elif value in pairs.values():
            require(stack and stack.pop() == value, 'unbalanced token tree')
            if not stack:
                return index
    raise RuntimeError('Rust source: Unterminated selected source item')


def complete_item(source, signature):
    """Select a unique braced item, retaining its exact original bytes.

    Signature anchors remain exact strings, including any requested indent.
    They must begin in code, not inside a comment or literal. Parenthesized,
    array and generic signature terms cannot be mistaken for the item body.
    """
    require(signature and source.count(signature) == 1,
            'Source anchor not unique (missing or ambiguous): ' + signature)
    start = source.index(signature)
    lexical = item_tokens(source)
    first = start + len(signature) - len(signature.lstrip())
    positions = [i for i, token in enumerate(lexical) if token.offset == first]
    require(len(positions) == 1, 'Source anchor is not in code: ' + signature)
    index, angles = positions[0], 0
    # Existing callers also select a named closure/statement block, with its
    # opening brace explicitly present in the anchor. Preserve that precise
    # fragment contract rather than skipping its surrounding call arguments.
    anchored = [i for i in range(index, len(lexical))
                if lexical[i].text == '{' and lexical[i].offset < start + len(signature)]
    if anchored:
        end = closing(lexical, anchored[0])
        return source[start:lexical[end].offset + 1]
    while index < len(lexical):
        value = lexical[index].text
        if value in ('(', '[') or (value == '{' and angles):
            index = closing(lexical, index) + 1
            continue
        if value == '<':
            angles += 1
        elif value == '>' and angles and (index == 0 or lexical[index - 1].text != '-'):
            angles -= 1
        elif value == '{':
            end = closing(lexical, index)
            return source[start:lexical[end].offset + 1]
        elif value == ';' and not angles:
            raise RuntimeError('Rust source: selected item has no body: ' + signature)
        index += 1
    raise RuntimeError('Rust source: Unterminated selected source item: ' + signature)


@lru_cache(maxsize=64)
def item_tokens(source):
    # The content itself is the cache key and both tokens/sequence are immutable.
    # Selecting many methods from one pinned SDK item must not lex it repeatedly.
    return tuple(tokens(source, raw_strings=True))
