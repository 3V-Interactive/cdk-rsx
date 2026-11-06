"""Complete attributed Rust functions for small, source-pinned trusted leaves.

Reuse the obligation lexer's balanced token trees. This deliberately supports
only ordinary function items and fails closed on ambiguous names or modifiers;
it is not a Rust parser. Whitespace and comments may separate attributes.
"""
import re

import kani_obligations


TRUSTED_ATTRIBUTE = re.compile(r'#\[\s*(?:[A-Za-z_]\w*\s*::\s*)*trusted\s*\]')


def decorated_function(source, name):
    items = kani_obligations.tokens(source)
    matches = [i for i in range(len(items) - 1)
               if items[i].text == 'fn' and items[i + 1].text == name]
    kani_obligations.require(len(matches) == 1, 'missing or ambiguous trusted function ' + name)
    function = matches[0]
    first = function
    while first and items[first - 1].text in ('unsafe', 'const', 'async', 'pub'):
        first -= 1
    ends, cursor = {}, 0
    while cursor < first:
        if items[cursor].text == '#' and items[cursor + 1].text == '[':
            end = kani_obligations.closing(items, cursor + 1) + 1
            ends[end] = cursor
            cursor = end
        else:
            cursor += 1
    while first in ends:
        first = ends[first]
    kani_obligations.require(first < function and items[first].text == '#',
                            'missing complete trusted attributes: ' + name)
    cursor = function + 2
    while cursor < len(items) and items[cursor].text != '{':
        kani_obligations.require(items[cursor].text != ';', 'trusted function has no body: ' + name)
        cursor = (kani_obligations.closing(items, cursor) + 1
                  if items[cursor].text in ('(', '[') else cursor + 1)
    kani_obligations.require(cursor < len(items), 'trusted function has no body: ' + name)
    last = kani_obligations.closing(items, cursor)
    return source[items[first].offset:items[last].offset + 1]


def trusted_functions(source):
    """Inventory every namespace-qualified trusted attribute, ignoring comments."""
    items = kani_obligations.tokens(source)
    result, cursor = [], 0
    while cursor < len(items):
        if items[cursor].text != '#' or cursor + 1 == len(items) or items[cursor + 1].text != '[':
            cursor += 1
            continue
        end = kani_obligations.closing(items, cursor + 1) + 1
        attribute = ''.join(t.text for t in items[cursor:end])
        matched = TRUSTED_ATTRIBUTE.fullmatch(attribute)
        kani_obligations.require(matched or not any(t.text == 'trusted' for t in items[cursor:end]),
                                'unsupported trusted attribute form')
        if matched:
            following = end
            while following < len(items) and items[following].text == '#':
                kani_obligations.require(items[following + 1].text == '[', 'unsupported trusted item attribute')
                following = kani_obligations.closing(items, following + 1) + 1
            while following < len(items) and items[following].text in ('unsafe', 'const', 'async', 'pub'):
                following += 1
            kani_obligations.require(following + 1 < len(items) and items[following].text == 'fn',
                                    'trusted attribute is not on a supported function')
            result.append(items[following + 1].text)
        cursor = end
    return result
