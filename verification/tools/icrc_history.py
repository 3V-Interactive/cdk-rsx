#!/usr/bin/env python3
"""Check an app-owned ICRC-3 reader design and representation-independent hash vectors."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tomllib

import app_kit
import async_delivery
from async_delivery import digest, require, validate

PROOFS = Path(__file__).resolve().parents[1] / 'proofs/icrc-history'
MANIFEST = Path(__file__).with_suffix('.toml')
LIBRARY = 'ICRCHistory.tla'
MODEL = 'HistoryReader'
FILES = (LIBRARY, MODEL + '.tla', MODEL + '.cfg')
INVARIANTS = ('LogPreserved', 'Pinned', 'Joined', 'Checked', 'Atomic', 'ExactPrefix')
WITNESSES = {
    'NeverArchivedRead': ('Issue', 'Issue', 'Issue', 'Offer', 'Fetch', 'Fetch', 'Fetch'),
    'NeverPartial': ('Offer', 'Fetch'),
    'NeverOmitted': ('Offer', 'Fetch', 'Fetch'),
    'NeverWrongType': ('Offer', 'Fetch'),
    'NeverOldTip': ('Offer', 'Fetch', 'Publish', 'Offer'),
    'NeverExpired': ('Offer',),
    'NeverFork': ('Publish', 'Fork'),
    'NeverHistorical': ('Offer', 'Fetch', 'Publish'),
    'NeverExtended': ('Offer', 'Fetch', 'Publish', 'Offer', 'Fetch', 'Publish'),
}
# Change one operator in the actual app library. Require a particular
# invariant failure and action, so a failed parse or deadlock cannot pass.
CONTROLS = {
    'BreakParent': ('Tip(log, Hash).hash', '<<>>', 'LogPreserved', 'Issue'),
    'LoseArchive': ('log.archive \\o SubSeq(log.local, 1, count)', 'log.archive', 'LogPreserved', 'Move'),
    'ForgedCertificate': ('cert.authentic', 'TRUE', 'Pinned', 'Offer'),
    'OtherLedger': ('cert.ledger = ledger', 'TRUE', 'Pinned', 'Offer'),
    'ExpiredCertificate': ('cert.fresh', 'TRUE', 'Pinned', 'Offer'),
    'OldTip': ('cert.last_block_index >= reader.saved.count', 'TRUE', 'Pinned', 'Offer'),
    'ReplaceTip': ('reader.phase = "idle"', 'TRUE', 'Pinned', 'Offer'),
    'IgnoreIndex': ('id+1 = reader.left', 'TRUE', 'Checked', 'Fetch'),
    'IgnoreHash': ('Hash(block) = reader.expected', 'TRUE', 'Checked', 'Fetch'),
    'IgnoreSchema': ('Valid(block)', 'TRUE', 'Checked', 'Fetch'),
    'AllowFork': ('block.phash = reader.saved.hash', 'TRUE', 'Joined', 'Fork'),
    'PublishPartial': ('reader.phase = "verified"', 'Len(reader.pending) > 0', 'Atomic', 'Publish'),
}


def leb128(value, signed=False):
    require(type(value) is int and (signed or value >= 0), 'Expected an integer of the requested sign')
    buf = bytearray()
    while True:
        byte = value & 0x7f
        value >>= 7
        if (value == 0 and (not signed or byte < 64)) or (signed and value == -1 and byte >= 64):
            buf.append(byte)
            return bytes(buf)
        buf.append(byte | 128)


def value_hash(item):
    """Reference implementation for small, typed ICRC-3 Value fixtures."""
    kind, value = item
    if kind in ('Int', 'Nat'):
        data = leb128(value, signed=kind == 'Int')
    elif kind == 'Text':
        data = value.encode('utf-8')
    elif kind == 'Blob':
        data = value
    elif kind == 'Array':
        data = b''.join(map(value_hash, value))
    elif kind == 'Map':
        # The preimage is sorted by the two hashes, independent of wire order.
        entries = [(value_hash(('Text', key)), value_hash(v)) for key, v in value]
        data = b''.join(key + val for key, val in sorted(entries))
    else:
        raise ValueError(f'Unsupported Value variant {kind}')
    return hashlib.sha256(data).digest()


def vectors():
    # https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-3/HASHINGVALUES.md
    rows = [('from', ('Blob', bytes.fromhex('00abcdef0012340056789a00bcdef000012345678900abcdef01'))),
            ('to', ('Blob', bytes.fromhex('00ab0def0012340056789a00bcdef000012345678900abcdef01'))),
            ('amount', ('Nat', 42)), ('created_at', ('Nat', 1699218263)), ('memo', ('Nat', 0))]
    examples = [
        ('Nat', 42, '684888c0ebb17f374298b65ee2807526c066094c701bcc7ebbe1c1095f494fc1'),
        ('Int', -42, 'de5a6f78116eca62d7fc5ce159d23ae6b889b365a1739ad2cf36f925a140d0cc'),
        ('Text', 'Hello, World!', 'dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f'),
        ('Blob', bytes([1, 2, 3, 4]), '9f64a747e1b97f131fabb6b447296c9b6f0201e79fb3c5356e6c77e89b6a806a'),
        ('Array', [('Nat', 3), ('Text', 'foo'), ('Blob', b'\x05\x06')],
         '514a04011caa503990d446b7dec5d79e19c221ae607fb08b2848c67734d468d6'),
        ('Map', rows, 'c56ece650e1de4269c5bdeff7875949e3e2033f85b2d193c2ff4f7f78bdcfc75'),
    ]
    for kind, value, expected in examples:
        require(value_hash((kind, value)).hex() == expected, f'{kind} vector differs')
    require(leb128(64, signed=True) == b'\xc0\x00' and leb128(64) == b'\x40'
            and value_hash(('Int', 64)) != value_hash(('Nat', 64)), 'Int must use signed LEB128')
    require(value_hash(('Nat', 42)) == value_hash(('Blob', b'\x2a')), 'Expected untagged value hashes')
    return [kind for kind, _, _ in examples]


def inputs():
    return [Path(__file__), Path(app_kit.__file__), Path(async_delivery.__file__), async_delivery.RESULTS, MANIFEST,
            *(PROOFS / name for name in FILES)]


def audit_source():
    require(not MANIFEST.is_symlink() and not PROOFS.is_symlink()
            and set(p.name for p in PROOFS.iterdir() if p.suffix in ('.tla', '.cfg')) == set(FILES)
            and all((PROOFS / name).is_file() and not (PROOFS / name).is_symlink() for name in FILES),
            'ICRC-3 model inventory changed')
    pins = tomllib.loads(MANIFEST.read_text())
    files = {name: (PROOFS / name).read_bytes() for name in FILES}
    require({k: digest(v) for k, v in files.items()} == pins['files'], 'ICRC-3 model inputs changed')
    cfg = files.pop(MODEL + '.cfg').decode()
    require(cfg.split() == ['INIT', 'Init', 'NEXT', 'Next', 'INVARIANTS', *INVARIANTS]
            and tuple(re.findall(r'^(Never\w+) ==', files[MODEL + '.tla'].decode(), re.M)) == tuple(WITNESSES),
            'ICRC-3 obligations changed')
    return files, cfg, pins['jar_sha256']


def cases(files, cfg):
    yield 'Safety', files, cfg, None
    for name in WITNESSES:
        yield name, files, cfg + f'\n  {name}\n', name
    for name, (old, new, invariant, _) in CONTROLS.items():
        require(files[LIBRARY].count(old.encode()) == 1, f'Ambiguous mutation {name}')
        faulty = files[LIBRARY].replace(old.encode(), new.encode())
        yield name, {**files, LIBRARY: faulty}, cfg, invariant


def check(name, expected, code, transcript):
    row = validate(name, expected, code, transcript)
    require('Finished in ' in transcript, f'{name}: truncated TLC output')
    if not expected:
        require((row['statesGenerated'], row['distinctStates']) == (11787, 744),
                'History state census changed')
        return dict(row, outcome='bounded')
    if name in WITNESSES:
        actions = iter(row['actions'])
        require(all(a in actions for a in WITNESSES[name])
                and (name != 'NeverArchivedRead' or 'Move' in row['actions']),
                f'Unexpected schedule for {name}')
        return dict(row, outcome='witness')
    require(row['actions'][-1] == CONTROLS[name][3], f'Unexpected counterexample for {name}')
    return dict(row, outcome='control')


def tool_hashes():
    return {path.name: digest(path.read_bytes()) for path in inputs() if path.parent != PROOFS}


def run(jar, output):
    tools = tool_hashes()
    files, cfg, pin = audit_source()
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    validated = vectors()
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for name, modules, settings, expected in cases(files, cfg):
        code, transcript = app_kit.execute(jar, output, modules, MODEL, name, settings)
        row = check(name, expected, code, transcript)
        print(f"{name}: {row['outcome']}, {row['distinctStates']} distinct states", flush=True)
        results.append(dict(row, configSha256=digest(settings.encode()), librarySha256=digest(modules[LIBRARY])))
    require((files, cfg, pin) == audit_source() and tools == tool_hashes() and digest(jar.read_bytes()) == pin,
            'ICRC-3 example inputs changed during execution')
    report = dict(schema=1, status='bounded', module=MODEL, importable=False, results=results,
                  scope='Three blocks and one archive, abstract certificate inputs and symbolic hashing',
                  invariants=INVARIANTS, referenceVectors=validated, jarSha256=pin, toolSha256=tools,
                  sourceSha256={k: digest(v) for k, v in files.items()}, configSha256=digest(cfg.encode()))
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'History check failed: {error}. See {args.output}\n')
