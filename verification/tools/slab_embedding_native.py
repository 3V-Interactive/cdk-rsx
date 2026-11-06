"""Closed native admission for the slab embedding's three explicit imports.

This is reviewed cross-verifier correspondence, not theorem exchange. No chain,
whole allocator or allocation-history theorem is inferred from these records.
"""
from pathlib import Path
import datetime
from dataclasses import dataclass
import fcntl
import hashlib
import json
import subprocess
import tomllib
import uuid

import creusot_report
import kani
import run_receipt
import slab_chain
import slab_chain_fragments

ROOT = kani.ROOT
MANIFEST = Path(__file__).with_suffix('.toml')
PROOFS = ROOT / 'verification/proofs/allocator/kani'
LINKS = ('slab-links', 'slab-links-negative')
GEOMETRY = 'slab-chain-geometry'
WORDS = {
    'slab-embedding-words': ('slab_embedding_words.rs', {'word::link_word_read_bytes', 'word::link_word_write_uninitialized_bytes'}),
    'slab-embedding-word-read-negative': ('slab_embedding_word_read_negative.rs', {'word::negative_word_read_swaps_bytes'}),
    'slab-embedding-word-write-negative': ('slab_embedding_word_write_negative.rs', {'word::negative_word_write_changes_tail'}),
}
NEGATIVES = {
    'slab-links-negative': 'NEGATIVE_CONTROL_SLAB_PREDECESSOR',
    'slab-embedding-word-read-negative': 'NEGATIVE_CONTROL_SLAB_WORD_READ_ORDER',
    'slab-embedding-word-write-negative': 'NEGATIVE_CONTROL_SLAB_WORD_WRITE_TAIL',
}
SUITES = (*LINKS, GEOMETRY, *WORDS)
WORD_SCOPE = 'native64 little-endian aligned eight-byte MaybeUninit cell; u16 read/write low byte then high; six-byte tail frame; no slab algorithm or general Rust aliasing theorem'
GEOMETRY_SCOPE = ('native64 all77 scalar geometry; conditional exact scalar/owned-u16/list components with typed real Slab/Heap, '
    'selected-bin empty/singleton lists only, pop bump==capacity, variable counts/head/successor, '
    'separate initialized word frame; pointer offset/slot binding and '
    'full-stride owned span are consumer premises; NOT whole path, general chain embedding or allocator theorem')


@dataclass(frozen=True)
class ManifestInventory:
    path: Path
    raw: bytes
    data: dict
    parsed_sha: str

    def verify(self, sources):
        key = str(self.path.relative_to(ROOT))
        kani.require(hashlib.sha256(self.raw).hexdigest() == sources.get(key)
            and self.path.read_bytes() == self.raw, 'Native manifest retained-byte/source binding changed')
        kani.require(hashlib.sha256(json.dumps(self.data,sort_keys=True).encode()).hexdigest() == self.parsed_sha,
            'Retained parsed native inventory changed')


@dataclass(frozen=True)
class NativeInventories:
    words: ManifestInventory
    geometry: ManifestInventory
    links: ManifestInventory

    def verify(self, sources):
        for inventory in (self.words, self.geometry, self.links):
            inventory.verify(sources)

    def for_suite(self, suite):
        kani.require(suite in SUITES, 'Unknown slab native suite')
        return self.words if suite in WORDS else self.geometry if suite == GEOMETRY else self.links


def capture_manifest(path, sources):
    raw = path.read_bytes()
    kani.require(hashlib.sha256(raw).hexdigest() == sources.get(str(path.relative_to(ROOT))),
        'Native manifest does not match captured source bytes')
    data = tomllib.loads(raw.decode('utf-8'))
    captured = ManifestInventory(path,raw,data,hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest())
    captured.verify(sources)
    return captured


def capture_manifests(sources):
    captured = NativeInventories(*(capture_manifest(path,sources)
        for path in (MANIFEST,slab_chain.MANIFEST,kani.kani_obligations.MANIFEST)))
    captured.verify(sources)
    return captured


def validate_native(output, suite, code, inventories, **hashes):
    kani.require(suite in SUITES, 'Unknown slab native suite')
    if suite in WORDS:
        kani.EXPECTED_HARNESSES[suite] = WORDS[suite][1]
    elif suite == GEOMETRY:
        kani.EXPECTED_HARNESSES[suite] = slab_chain.SUITES[suite][1]
    if suite in NEGATIVES:kani.NEGATIVE_CONTROLS[suite] = NEGATIVES[suite]
    manifest = inventories.for_suite(suite).data
    summary=kani.validate_run(output,suite,code,manifest=manifest,**hashes)
    if suite in NEGATIVES:
        obligations=kani.kani_obligations.required(suite,kani.EXPECTED_HARNESSES[suite],manifest=manifest)
        marker=(json.dumps(NEGATIVES[suite]),)
        designated=[o for items in obligations.values() for o in items
            if o.category=='assertion' and o.description==marker]
        report=creusot_report.parse_report((output/'result.json').read_text())
        failed=[c for result in report['verification_results']['results'] for c in result['checks']
            if c['status']=='Failure']
        kani.require(len(designated)==1 and len(failed)==1
            and kani.kani_obligations.check_identity(failed[0])==designated[0],
            'Native negative did not fail at its unique authored source marker')
    return summary


def producer_paths(suite):
    base = [Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    if suite in LINKS:
        return [kani.PLATFORM/'allocation.rs', kani.PLATFORM/'transient.rs',
            PROOFS/kani.SUITES[suite][0], PROOFS/'slab_support.rs', *base]
    if suite == GEOMETRY:
        return slab_chain.paths()
    kani.require(suite in WORDS, 'Unknown slab embedding native suite')
    return [Path(__file__), MANIFEST, Path(run_receipt.__file__), Path(creusot_report.__file__),
        PROOFS/WORDS[suite][0], PROOFS/'slab_word_support.rs', *base]


def inputs():
    return list(dict.fromkeys([Path(__file__), MANIFEST, Path(run_receipt.__file__),
        Path(creusot_report.__file__), *[p for suite in SUITES for p in producer_paths(suite)]]))


def staging(suite):
    if suite in WORDS:
        main = ('extern crate core;\n#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
            'compile_error!("native64 little-endian only");\n#[path='
            + json.dumps(str(PROOFS/WORDS[suite][0])) + '] mod word;\nfn main() {}\n').encode()
        return {'main.rs': main}, None, None
    original = (kani.PLATFORM/'transient.rs').read_bytes()
    if suite in LINKS:
        proof = PROOFS/kani.SUITES[suite][0]
        wrapper, fragments = b'', None
    else:
        kani.require(suite == GEOMETRY, 'Unknown slab producer stage')
        proof = PROOFS/slab_chain.SUITES[suite][0]
        wrapper, fragments = slab_chain_fragments.stage(original)
    tail = wrapper + ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    main = ('extern crate core;\n#[path=' + json.dumps(str(kani.PLATFORM/'allocation.rs'))
        + '] mod allocation;\nmod transient;\nfn main() {}\n').encode()
    return {'main.rs': main, 'transient.rs': original + tail}, len(original), fragments


def expected_metadata(suite, checkout, tool, hashes, sources):
    if suite in LINKS:
        return {'factory':checkout['factory'], 'sdk':checkout['sdk'], 'sdkStatus':'',
            'sources':sources, 'toolIdentity':tool, 'staged':hashes,
            'exactProductionPrefixBytes':len((kani.PLATFORM/'transient.rs').read_bytes())}
    if suite == GEOMETRY:
        _, _, fragments = staging(suite)
        return {**checkout, 'staged':hashes, 'sources':sources, 'toolIdentity':tool,
            'fragments':fragments, 'scope':GEOMETRY_SCOPE}
    return {**checkout, 'staged':hashes, 'sources':sources, 'toolIdentity':tool,
        'suite':suite, 'scope':WORD_SCOPE}


def record(output, suite, code):
    staged, _, _ = staging(suite)
    return {'output':str(output), 'exit_code':code,
        'hashes':{name:kani.sha(output/name) for name in ('inputs.json','result.json','run.log',*staged)}}


def verify(records, before, checkout, tool, inventories):
    kani.require(type(records) is dict and set(records) == set(SUITES),
        'Missing, extra or duplicate slab import family')
    kani.require(before == {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()},
        'Slab import source changed')
    kani.require(checkout == run_receipt.checkout(ROOT), 'Slab import checkout changed')
    inventories.verify(before)
    kani.kani_install.verify(tool, kani.TEMP)
    for suite, entry in records.items():
        kani.require(type(entry) is dict and set(entry) == {'output','exit_code','hashes'}
            and type(entry['output']) is str and type(entry['exit_code']) is int
            and entry['exit_code'] == int(suite.endswith('-negative')), 'Malformed slab producer record')
        output = Path(entry['output'])
        staged, _, _ = staging(suite)
        names = {'inputs.json','result.json','run.log',*staged}
        kani.require(output.parent == kani.TEMP/'runs' and output.parent.is_dir() and not output.parent.is_symlink()
            and output.is_dir() and not output.is_symlink()
            and type(entry['hashes']) is dict and set(entry['hashes']) == names,
            'Wrong slab native artifact location/inventory')
        for name in names:
            p = output/name; digest = entry['hashes'][name]
            kani.require(type(digest) is str and len(digest) == 64 and all(c in '0123456789abcdef' for c in digest)
                and p.is_file() and not p.is_symlink() and kani.sha(p) == digest,
                'Changed slab native artifact: ' + name)
        kani.require(all((output/n).read_bytes() == value for n,value in staged.items()),
            'Slab native stage differs from exact input source')
        sources = {str(p.relative_to(ROOT)):kani.sha(p) for p in producer_paths(suite)}
        kani.require(all(before.get(n) == d for n,d in sources.items()), 'Producer not bound to consumer sources')
        hashes = {n:entry['hashes'][n] for n in staged}
        kani.require(creusot_report.parse_report((output/'inputs.json').read_text())
            == expected_metadata(suite, checkout, tool, hashes, sources), 'Slab producer original metadata mismatch')
        hashes={'expected_report_sha256':entry['hashes']['result.json'],
            'expected_log_sha256':entry['hashes']['run.log']}
        validate_native(output,suite,entry['exit_code'],inventories,**hashes)
    inventories.verify(before)


def run_word(suite, checkout, tool, inventories):
    proof, harnesses = WORDS[suite]
    sources = {str(p.relative_to(ROOT)):kani.sha(p) for p in producer_paths(suite)}
    inventories.words.verify(sources)
    kani.kani_obligations.required(suite, harnesses, manifest=inventories.words.data)
    output = kani.TEMP/'runs'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged, _, _ = staging(suite)
    for name,value in staged.items(): (output/name).write_bytes(value)
    hashes = {n:kani.sha(output/n) for n in staged}
    sources = {str(p.relative_to(ROOT)):kani.sha(p) for p in producer_paths(suite)}
    receipt = run_receipt.write(ROOT, output, expected_metadata(suite, checkout, tool, hashes, sources))
    env = kani.environment(); env['CARGO_HOME'] = str(kani.TEMP/'slab-embedding-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER/'kani', output/'main.rs', '--target-dir',output/'target', '-Z','unstable-options',
        '--harness-timeout','90s', '--export-json',output/'result.json','--jobs','1','--output-format','terse']
    print('WORD_RUN',suite,output,flush=True)
    with (output/'run.log').open('w') as log:
        code = subprocess.run([str(x) for x in argv],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
    receipt.verify(); kani.kani_install.verify(tool,kani.TEMP)
    kani.require(sources == {str(p.relative_to(ROOT)):kani.sha(p) for p in producer_paths(suite)}, 'Word source changed')
    inventories.words.verify(sources)
    validate_native(output,suite,code,inventories)
    return record(output,suite,code)


def qualify(parent):
    checkout = run_receipt.checkout(ROOT)
    before = {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
    inventories = capture_manifests(before)
    tool = kani.kani_install.capture(kani.TEMP)
    records = {}
    with (kani.TEMP/'.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        for suite in LINKS:
            entry = kani.run(suite,90)
            records[suite] = record(Path(entry['output']),suite,entry['exit_code'])
            kani.require(records[suite]['hashes']['inputs.json'] == entry['inputs_sha256']
                and records[suite]['hashes']['result.json'] == entry['result_sha256']
                and records[suite]['hashes']['run.log'] == entry['log_sha256']
                and all(records[suite]['hashes'][n] == d for n,d in entry['staged_sha256'].items()),
                'Changed just-produced native link output')
        out = slab_chain.run_source(GEOMETRY,90)
        records[GEOMETRY] = record(out,GEOMETRY,0)
        for suite in WORDS: records[suite] = run_word(suite,checkout,tool,inventories)
    verify(records,before,checkout,tool,inventories)
    ticket = {'records':records,'sources':before,'checkout':checkout,'tool':tool}
    (parent/'native-imports.json').write_text(json.dumps(ticket,indent=2)+'\n')
    return ticket,inventories


def reconsume(imports):
    ticket,inventories=imports
    kani.require(type(ticket) is dict and set(ticket) == {'records','sources','checkout','tool'}, 'Malformed slab imports ticket')
    verify(ticket['records'],ticket['sources'],ticket['checkout'],ticket['tool'],inventories)
