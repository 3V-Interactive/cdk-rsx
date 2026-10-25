#!/usr/bin/env python3
"""Offline source/receipt checks; does not build or execute a guest."""
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path('/srv/shared/code/icrustmem')
OUT = ROOT / 'playground/minima-next-20261022/results/ic-review'
BASE = 'b20da38610a9717f021a39816e6dca63bc93c960'
COMMIT = '430ece6988d580566ddab2d4efcf749249c45883'
SOURCE = 'ver1/crates/cdk-rsx-engine-minima/src/storage.rs'
TREE = ROOT / 'playground/minima-next-20261022/worktrees/engine'
RECEIPT = ROOT / 'playground/minima-next-20261022/results/engine/receipt.json'

def digest(data):
    return hashlib.sha256(data).hexdigest()

def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT)

def block(text, anchor):
    start = text.index(anchor)
    opening = text.index('{', start)
    depth = 1
    at = opening + 1
    while depth:
        depth += (text[at] == '{') - (text[at] == '}')
        at += 1
    return text[start:at]

def normalized(text):
    return re.sub(r'\s+', '', re.sub(r'//[^\n]*', '', text))

receipt = json.loads(RECEIPT.read_bytes())
assert receipt['base'] == BASE and receipt['candidate'] == COMMIT
assert digest(RECEIPT.read_bytes()) == '4546da4f5df57a854d58e782073ed63bdca1c64aeae82b7ad9ec8cfcd626fea9'
paths = git('diff', '--name-only', BASE, COMMIT).decode().splitlines()
assert set(paths) == {r['path'] for r in receipt['sourceFiles']}
assert all(p.startswith(('ver1/crates/cdk-rsx-engine-minima/',
                         'ver1/crates/cdk-rsx-collections-minima/'))
           or p == 'bench/minima-papers/src/lab/mod.rs' for p in paths)
source_rows = []
for row in receipt['sourceFiles']:
    path = row['path']
    before = git('show', f'{BASE}:{path}')
    after = git('show', f'{COMMIT}:{path}')
    assert digest(before) == row['beforeSha256']
    assert digest(after) == row['afterSha256']
    assert (TREE / path).read_bytes() == after
    source_rows.append({'path': path, 'sha256': digest(after), 'bytes': len(after)})

old = git('show', f'{BASE}:{SOURCE}').decode()
new = git('show', f'{COMMIT}:{SOURCE}').decode()
unchanged = []
for name in ['CollectionId', 'Owner', 'Slot', 'Page', 'Authority', 'RootInner',
             'Root', 'BlockAuthority', 'Block', 'PageDirectory', 'Collection']:
    anchor = f'struct {name} '
    assert normalized(block(old, anchor)) == normalized(block(new, anchor)), name
    unchanged.append(name)
for anchor in ['fn validate_block(', 'fn release(', 'fn retire_owner(',
               'fn into_page(', 'impl Drop for Block ', 'impl Drop for Collection ']:
    assert normalized(block(old, anchor)) == normalized(block(new, anchor)), anchor
old_arena = old[old.index('Storage for Arena<M>'):]
new_arena = new[new.index('Storage for Arena<M>'):]
for anchor in ['fn read(', 'fn write(']:
    assert normalized(block(old_arena, anchor)) == normalized(block(new_arena, anchor))
production = re.sub(r'//[^\n]*', '', new[:new.index('#[cfg(test)]')])
assert production.count('CollectionBlockRef {') == 4
assert production.count('.retire_owner(') == 1
assert normalized(block(new, "pub struct CollectionBlockRef<'a>")) == normalized(
    "pub struct CollectionBlockRef<'a> { collection: &'a Collection, offset: u64, }")
diff = git('diff', '--unified=0', BASE, COMMIT, '--', SOURCE).decode()
assert not any(line.startswith('+') and not line.startswith('+++') and 'unsafe' in line
               for line in diff.splitlines())

evidence = []
for row in receipt['evidence']:
    path = ROOT / row['path']
    assert path.is_relative_to(ROOT / 'playground/minima-next-20261022/results/engine')
    content = path.read_bytes()
    assert len(content) == row['bytes'] and digest(content) == row['sha256']
    evidence.append({'path': row['path'], 'sha256': digest(content), 'bytes': len(content)})
native = {}
for name in ['native.log', 'native-core.log', 'native-paper.log']:
    text = (ROOT / 'playground/minima-next-20261022/results/engine' / name).read_text()
    groups = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', text)
    totals = {'passed': sum(int(r[0]) for r in groups),
              'failed': sum(int(r[1]) for r in groups),
              'ignored': sum(int(r[2]) for r in groups), 'resultGroups': len(groups)}
    assert totals == receipt['native'][name]
    native[name] = totals

report = {
    'status': 'PASS_INDEPENDENT_SOURCE_REVIEW_IC_QUALIFICATION_PENDING',
    'base': BASE, 'candidate': COMMIT,
    'authorReceipt': {'path': str(RECEIPT.relative_to(ROOT)), 'sha256': digest(RECEIPT.read_bytes())},
    'sourceFiles': source_rows, 'unchangedRetainedDeclarations': unchanged,
    'independentlyVerified': [
        'All sixteen changed tracked files match both exact commit and author source receipt.',
        'Raw read/write, owner validation, physical release, retirement, checked transfer and Drop bodies are unchanged after comments/whitespace normalization.',
        'Eleven retained struct declarations are unchanged; the new capability is exactly a whole Collection borrow plus u64 block base.',
        'Four private production construction sites follow admitted directory lookups; the sole production owner retirement is Collection Drop.',
        'Every author evidence hash and native-log result-group total is checked against its saved receipt.'
    ],
    'manualProofReview': [
        'Collection cannot be cloned/decoded; its genuine borrow excludes consuming retirement, Drop, truncation and directory page release. Payload writes do not revoke that ownership proof.',
        'Root aliases cannot retire the owner: retire_owner is private, called only by this Collection Drop. Decoded IDs and standalone raw Blocks keep live-generation checks.',
        'Arena retains exact Root Rc identity and checked local block bounds; base arithmetic follows the checked complete claimed extent. Whole logical request bounds precede split IO.',
        'Wrappers retain attempted counter/fault ordering and forward the strong capability; MeasuredStorage preserves IO instrumentation before forwarding.',
        'No retained layout, zero-on-allocation guarantee, shared SDK/Store path, fabricated ownership, journal or unsafe operation is introduced.'
    ],
    'nativeResultsReadFromAuthorLogs': native,
    'evidence': evidence,
    'scope': 'Independent read-only source and saved native-evidence review. Reviewer performed no build, native test execution, Wasm execution, canister call or performance measurement.',
    'remaining': ['Root-owned matched all26 actual endpoint measurements, uniform normal/reject/IO artifacts, actual KEEP/reopen/reject/trap-rollback gates.']
}
target = OUT / 'engine-430ece69-review.json'
target.write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps({'status': report['status'], 'path': str(target), 'sha256': digest(target.read_bytes()), 'native': native}))
