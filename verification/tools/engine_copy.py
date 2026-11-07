#!/usr/bin/env python3
"""Source-bound Hylix copy scheduler, checked byte adapter, and native callers."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import native_witness
import run_receipt
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/engine-copy'
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs'
MEMORY = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory.rs'
ERROR = MEMORY.with_name('memory') / 'error.rs'
PIN = Path(__file__).with_suffix('.toml')
KANI_SUITES = {'range': 'bounds_equivalence', 'range-model': 'wrong_range_model', 'range-body': 'changed_range_body'}
NEGATIVES = {'range-model': 'NEGATIVE_COPY_RANGE_STRICT_END_MODEL',
             'range-body': 'NEGATIVE_COPY_RANGE_CHANGED_SOURCE_END'}
CREUSOT_SUITES = ('bytes', 'neighbor', 'origin', 'bounds-negative', 'erasure')
EXPECTED = {'image/impl_Image/' + n + '/proof.json': 'vc_' + n for n in ('len', 'transfer')} | {
    'proof/impl_Image/bounds_checked/proof.json': 'vc_bounds_checked',
    **{'proof/' + n + '/proof.json': 'vc_' + n for n in
       ('checked', 'admitted_copy', 'owner_backward', 'owner_forward', 'owner_empty_and_rejected')}}
GUARD = '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\n'
CONSTANT = '    const COPY_BYTES: usize = 4_080;\n'
CALLBACK = '    mut transfer: impl FnMut(u64, u64, &mut [u8]) -> Result<()>,\n'
CONCRETE = "    memory: &mut Image<'_>,\n"
RANGE_CHAIN = 'offset\n            .checked_add(len as u64)\n            .is_none_or(|end| end > self.len())'
RANGE_MATCH = 'match offset.checked_add(len as u64) { None => true, Some(end) => end > self.len() }'
SCOPE = ('native64 little-endian; exact actual copy_chunks scheduling specialized to checked one-image read-then-write; '
         'full arbitrary admitted slice memmove/exterior-frame theorem, zero and overlapping multi-chunk clients; '
         'source-normalized bounds with independently reconsumed full-u64 Kani correspondence; '
         'explicit raw prefix initialization and standard slice/Vec/MaybeUninit leaves; '
         'finite original whole WorkingSet module native image/failure witnesses over exact minimal Memory interface; '
         'not a general callback/cache/Arena/resize/provider ownership theorem or IC rollback/VM/compiler proof')
CORRESPONDENCE = ('actual WorkingSet::bounds offset/usize-len and scalar receiver len(); native64 arbitrary u64 limit; '
                  'exact checked_add/is_none_or versus match body, acceptance and number/order of len observations; '
                  'same normalized body in Image::bounds_checked with checked Image::len == owned slice length; '
                  'Error::Bounds projected to unit, no other errors; no payload authority or cross-kernel theorem import')
ENVIRONMENT_KEYS = ('PATH', 'RUSTC', 'CARGO', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN',
                    'RUSTUP_AUTO_INSTALL', 'CARGO_HOME', 'CARGO_TARGET_DIR', 'XDG_CACHE_HOME',
                    'XDG_CONFIG_HOME', 'LD_LIBRARY_PATH', 'LD_PRELOAD', 'LD_AUDIT', 'WHY3CONFIG', 'WHY3_CONFIG')


def require(condition, message):
    kani.require(condition, 'Engine copy: ' + message)


def pin():
    return tomllib.loads(PIN.read_text())


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def source_items():
    cfg = pin()
    require({str(p.relative_to(ROOT)): kani.sha(p) for p in (PRODUCT, MEMORY, ERROR)} == cfg['product_files'],
            'production source changed')
    source = PRODUCT.read_text()
    items = {name: complete_item(source, marker) for name, marker in
             (('scheduler', 'pub(crate) fn copy_chunks('), ('bounds', 'fn bounds('))}
    items['workspace'] = complete_item(items['scheduler'], 'let bytes = unsafe')
    items['abort'] = complete_item(MEMORY.read_text(), 'fn abort(')
    signatures = []
    for name in ('len', 'grow_to', 'read', 'write'):
        matches = re.findall(r'^    fn ' + name + r'\([^\n]+;\n', MEMORY.read_text(), re.M)
        require(len(matches) == 1, 'minimal Memory signature changed')
        signatures.append(matches[0])
    items['memory_interface'] = ''.join(signatures)
    require({name: digest(body) for name, body in items.items()} == cfg['fragments'], 'selected source changed')
    return items


def inputs():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
               if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([PRODUCT, MEMORY, ERROR, ROOT / 'cdk-rsx/ver1/rust-toolchain.toml',
        *helpers, *sorted(PROOFS.iterdir()),
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))


def snapshot():
    paths = inputs()
    require(all(run_receipt.regular(path) for path in paths), 'source closure must be regular files')
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def audit_proofs():
    cfg = pin()
    require({p.name: kani.sha(p) for p in PROOFS.iterdir()} == cfg['proof_files'], 'proof changed without pin review')
    for path in PROOFS.iterdir():
        if path.name in ('workspace.attrs', 'native.rs'):
            continue
        code = '\n'.join(line for line in path.read_text().splitlines() if not line.lstrip().startswith('//'))
        require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body|extern_spec|unsafe)\b', code),
                'unchecked proof helper')
        require(not re.search(r'\b(?:copy_source|bounds_source)\s*\(', code), 'unchecked target called')
    require((PROOFS / 'workspace.attrs').read_text().count('#[trusted]') == 1, 'raw leaf declaration changed')


def bounds_source(name, *, normalize):
    original = source_items()['bounds']
    require(original.count(RANGE_CHAIN) == 1, 'range normalization anchor changed')
    selected = original.replace('fn bounds(', 'fn ' + name + '(', 1).replace('Err(Error::Bounds)', 'Err(())')
    if normalize:
        selected = selected.replace(RANGE_CHAIN, RANGE_MATCH)
    restored = selected.replace('fn ' + name + '(', 'fn bounds(', 1).replace('Err(())', 'Err(Error::Bounds)')
    if normalize:
        restored = restored.replace(RANGE_MATCH, RANGE_CHAIN)
    require(restored == original, 'range specialization was not reversible')
    return selected


def scheduler_source():
    items = source_items()
    original = items['scheduler']
    callback = 'transfer(source + at, target + at, &mut bytes[..count as usize])?;'
    replacement = 'memory.' + callback
    raw = items['workspace']
    for anchor in (CONSTANT, CALLBACK, callback, raw):
        require(original.count(anchor) == 1, 'scheduler specialization anchor changed')
    selected = original.replace('pub(crate) fn copy_chunks(', 'fn copy_source(', 1)
    selected = selected.replace(CONSTANT, '').replace(CALLBACK, CONCRETE)
    selected = selected.replace(callback, replacement).replace(raw, 'let bytes = initialize_prefix(&mut workspace, count)')
    restored = selected.replace('fn copy_source(', 'pub(crate) fn copy_chunks(', 1)
    restored = restored.replace(CONCRETE, CALLBACK).replace(replacement, callback)
    restored = restored.replace('let bytes = initialize_prefix(&mut workspace, count)', raw)
    restored = restored.replace(') -> Result<()> {\n', ') -> Result<()> {\n' + CONSTANT, 1)
    require(restored == original, 'scheduler specialization was not reversible')
    return selected


def sources(suite):
    audit_proofs()
    items = source_items()
    if suite in KANI_SUITES:
        original = bounds_source('original_bounds', normalize=False)
        if suite == 'range-body':
            require(original.count('end > self.len()') == 1, 'range-body mutation anchor changed')
            original = original.replace('end > self.len()', 'end >= self.len()')
        main = ('#![allow(dead_code,unexpected_cfgs)]\n' + GUARD + 'type Result<T>=core::result::Result<T,()>;\n'
                '#[cfg(kani)]mod proofs{use super::*;include!(' + json.dumps(str(PROOFS / 'range.rs')) + ');\n'
                'impl RangeProbe{\n' + original + '\n' + bounds_source('normalized_bounds', normalize=True) +
                '\n}}\nfn main(){}\n')
        return {'main.rs': main.encode()}
    if suite == 'native':
        main = ('#![allow(dead_code,unexpected_cfgs)]\n' + GUARD + 'extern crate self as cdk_rsx_platform;\n'
                '#[path=' + json.dumps(str(ERROR)) + ']mod actual_error;\n'
                'pub use actual_error::{MemoryError as Error,MemoryResult as Result};\n'
                'pub mod memory{use crate::{Error,Result};pub unsafe trait Memory{\n' + items['abort'] + '\n' +
                items['memory_interface'] + '}}\n#[path=' + json.dumps(str(PRODUCT)) + ']mod working_set;\n'
                'const COPY_BYTES:usize=4_080;\n'
                'fn workspace_prefix(workspace:&mut core::mem::MaybeUninit<[u8;COPY_BYTES]>,count:usize)->&mut[u8]{\n' +
                items['workspace'] + ';\nbytes\n}\n#[path=' + json.dumps(str(PROOFS / 'native.rs')) +
                ']mod native;\nfn main(){native::run();}\n')
        return {'main.rs': main.encode()}
    require(suite in CREUSOT_SUITES, 'unknown suite')
    target = scheduler_source()
    attrs = (PROOFS / 'scheduler.attrs').read_text()
    condition = 'source == 0u64 && target == 1u64 && len == 4093u64 && backward && memory.bytes@.len() == 8192'
    if suite == 'neighbor':
        attrs += '#[ensures(' + condition + ' ==> (^memory).bytes@[7000] != memory.bytes@[7000])]\n'
    if suite == 'origin':
        attrs += '#[ensures(' + condition + ' && memory.bytes@[0] != memory.bytes@[1] ==> (^memory).bytes@[1] == memory.bytes@[1])]\n'
    checked = target.replace('fn copy_source(', 'pub fn checked(', 1)
    checked = checked.replace('    let mut remaining = len;', '    let old = snapshot!(memory.bytes);\n    let mut remaining = len;', 1)
    checked = checked.replace('    while remaining > 0 {', (PROOFS / 'loop.attrs').read_text() + '    while remaining > 0 {', 1)
    if suite == 'erasure':
        require(checked.count('remaining - count') == 1, 'erasure mutation anchor changed')
        checked = checked.replace('remaining - count', 'remaining')
    clients = (PROOFS / 'clients.rs').read_text()
    if suite == 'bounds-negative':
        clients = clients.replace('pub fn admitted_copy(',
            '#[ensures(source == u64::MAX && len == 2usize && memory.bytes@.len() == 16 ==> result == Ok(()))]\npub fn admitted_copy(', 1)
    root = ('#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\n' + GUARD +
            'use creusot_std::prelude::*;\n#[trusted]\n#[constant(eval)]\nconst COPY_BYTES:usize=4_080;\n'
            'mod image;use image::*;type Result<T>=core::result::Result<T,()>;\n' +
            (PROOFS / 'workspace.attrs').read_text() +
            'fn initialize_prefix(workspace:&mut core::mem::MaybeUninit<[u8;COPY_BYTES]>,count:usize)->&mut[u8]{\n' +
            items['workspace'] + ';\nbytes\n}\n#[trusted]\n' + target +
            "\nimpl Image<'_>{#[trusted]\n" + bounds_source('bounds_source', normalize=True) + '\n}\nmod proof;\n')
    proof = ('use super::*;\n' + attrs + checked + "\nimpl Image<'_>{\n" +
             (PROOFS / 'bounds.attrs').read_text() + bounds_source('bounds_checked', normalize=True) + '\n}\n' + clients)
    return {'src/lib.rs': root.encode(), 'src/proof.rs': proof.encode(),
            'src/image.rs': (PROOFS / 'image.rs').read_bytes(),
            **{n: (creusot.PROOF_DIR / n).read_bytes() for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')}}


def stage(output, suite):
    files = sources(suite)
    for name, body in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(body)
    return {name: kani.sha(output / name) for name in files}


def verify_stage(output, suite):
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == body
                for name, body in sources(suite).items()), 'canonical stage changed')


def manifest(suite):
    path = 'engine-copy/range.rs'
    return {'files': {path: pin()['proof_files']['range.rs']},
            'suites': {'engine-copy-' + suite: {'proofs::' + KANI_SUITES[suite]: [path + '::' + KANI_SUITES[suite]]}}}


def register(suite):
    key = 'engine-copy-' + suite
    kani.EXPECTED_HARNESSES[key] = {'proofs::' + KANI_SUITES[suite]}
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    return key


def directory(suite):
    result = kani.TEMP / ('engine-copy-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + suite + '-' + uuid.uuid4().hex[:8])
    result.mkdir()
    return result


def commands(output, suite):
    if suite in KANI_SUITES:
        return [[str(x) for x in (kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json',
            '--jobs', '1', '--output-format', 'terse', '--harness', 'proofs::' + KANI_SUITES[suite])]]
    if suite == 'native':
        return [[native_witness.compiler_identity()['path'], '--edition=2024', '--target', 'x86_64-unknown-linux-gnu',
                 '-Cpanic=unwind', str(output / 'main.rs'), '-o', str(output / 'witness')], [str(output / 'witness')]]
    binary = str(creusot.TOOL / 'bin/cargo-creusot')
    return [[binary, 'creusot', '--erasure-check=error', '--only=coma', '--', '--locked', '--offline'],
            [binary, 'creusot', '--only=prove', '-j', '4', '--', '--locked', '--offline']]


def environment(suite, output):
    if suite in KANI_SUITES:
        env = kani.environment()
        env.update(CARGO_HOME=str(output / 'cargo-home'), RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)')
    elif suite == 'native':
        env = native_witness.environment(Path(native_witness.compiler_identity()['path']))
    else:
        env = creusot.environment(output)
    env.update(RUSTUP_AUTO_INSTALL='0')
    env.pop('LD_PRELOAD', None)
    env.pop('LD_AUDIT', None)
    return env


def environment_identity(env):
    return {key: env.get(key) for key in ENVIRONMENT_KEYS}


def process(output, label, argv, env, timeout):
    # Own a process group so an outer cap cannot strand Cargo's solver children.
    with (output / (label + '.stdout')).open('wb') as stdout, (output / (label + '.stderr')).open('wb') as stderr:
        child = subprocess.Popen(argv, cwd=output, env=env, stdout=stdout, stderr=stderr, start_new_session=True)
        capped = False
        try:
            code = child.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            capped = True
            try:
                os.killpg(child.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
            # The group can survive even when Cargo itself exits on TERM.
            try:
                os.killpg(child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            code = child.wait()
    record = {'command': argv, 'returncode': code, 'capped': capped, 'timeout_seconds': timeout}
    (output / (label + '-process.json')).write_text(json.dumps(record, indent=2) + '\n')
    (output / (label + '.log')).write_bytes((output / (label + '.stdout')).read_bytes() + (output / (label + '.stderr')).read_bytes())
    require(not capped, label + ' exceeded its cap (retained unqualified)')
    return code


def inventory(output, *, scratch=None):
    original = output / 'verif/page_pool_creusot_rlib'
    root, printed = original, output / 'goal-inventory'
    if scratch is not None:
        root, printed = Path(scratch) / 'translation', Path(scratch) / 'printed'
        originals = {p.relative_to(original): p for p in original.rglob('*')
                     if p.is_file() and p.suffix in ('.coma', '.why', '.mlw')}
        require(originals and all(run_receipt.regular(p) for p in originals.values()), 'raw translations missing or symlinked')
        for relative, source in originals.items():
            target = root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(source.read_bytes())
        require(all((root / n).read_bytes() == p.read_bytes() for n, p in originals.items()), 'raw translation copy changed')
    return creusot_report.goal_inventory(root, EXPECTED, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=environment('bytes', output), output_dir=printed, translation_root=root)


def validate_creusot(output, suite, code, obligations):
    root = output / 'verif/page_pool_creusot_rlib'
    log = (output / 'prove.log').read_text()
    if suite == 'bytes':
        creusot.require_no_fatal_diagnostics(log, ())
        require(code == 0, 'byte proof failed')
        return creusot_report.validate_directory(root, obligations, EXPECTED)
    target = 'admitted_copy' if suite == 'bounds-negative' else 'checked'
    creusot.require_logical_rejection(log, code, 'vc_' + target)
    return creusot_report.validate_negative_directory(root, obligations, EXPECTED, 'proof/' + target + '/proof.json')


def tools_identity(suite):
    if suite in KANI_SUITES:
        return kani.kani_install.capture(kani.TEMP)
    if suite == 'native':
        return native_witness.compiler_identity()
    creusot.validate_source()
    return creusot.validate_binaries()


def verify_tools(suite, tools):
    if suite in KANI_SUITES:
        kani.kani_install.verify(tools, kani.TEMP)
    else:
        require(tools == tools_identity(suite), 'tool identity changed')


def producer_ticket(result):
    require(result['suite'] == 'range', 'wrong range producer')
    return {'output': result['output'], 'seal_sha256': result['seal_sha256']}


def verify_producer(ticket):
    require(isinstance(ticket, dict) and set(ticket) == {'output', 'seal_sha256'}, 'complete producer ticket required')
    audit(Path(ticket['output']), ticket['seal_sha256'], quiet=True)
    data = json.loads((Path(ticket['output']) / 'inputs.json').read_text())
    require(data['suite'] == 'range', 'a positive range correspondence is required')
    return {str(Path(ticket['output']) / checkpoint_seal.NAME): ticket['seal_sha256']}


def run(suite, producer=None):
    run_receipt.checkout(ROOT)
    before = snapshot()
    if suite in CREUSOT_SUITES:
        external = verify_producer(producer)
    else:
        require(producer is None, 'unexpected producer')
        external = {}
    output = directory(suite)
    staged = stage(output, suite)
    tool, invocation = tools_identity(suite), commands(output, suite)
    if suite in KANI_SUITES:
        key = register(suite)
        declared = manifest(suite)
        declared_inventory = kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=declared)
    env = environment(suite, output)
    env_id = environment_identity(env)
    metadata = {'sources': before, 'staged': staged, 'binaries': tool, 'scope': SCOPE, 'suite': suite,
                'commands': invocation, 'environment': env_id}
    if suite in KANI_SUITES:
        metadata['source_inventory'] = {name: [o.check() for o in rows] for name, rows in declared_inventory.items()}
    if suite in CREUSOT_SUITES:
        metadata.update(producer=producer, correspondence=CORRESPONDENCE)
    receipt = run_receipt.write(ROOT, output, metadata)

    def unchanged():
        receipt.verify()
        require(snapshot() == before, 'source closure changed')
        verify_stage(output, suite)
        require(environment_identity(env) == env_id == environment_identity(environment(suite, output)), 'invocation environment changed')
        verify_tools(suite, tool)
        if suite in CREUSOT_SUITES:
            require(verify_producer(producer) == external, 'range producer changed')

    print('Engine copy', suite, output, flush=True)
    unchanged()
    code = process(output, 'run', invocation[0], env, 180)
    unchanged()
    if suite in KANI_SUITES:
        summary = kani.validate_run(output, key, code, manifest=declared)
    elif suite == 'native':
        require(code == 0 and run_receipt.regular(output / 'witness') and os.access(output / 'witness', os.X_OK), 'native compilation failed')
        code = process(output, 'native', invocation[1], env, 30)
        unchanged()
        summary = validate_native(output, code)
    elif suite == 'erasure':
        creusot.require_erasure_rejection((output / 'run.log').read_text(), code, 'proof::checked')
        summary = {'status': 'EXPECTED_STRICT_ERASURE_REJECTION'}
    else:
        creusot.require_no_fatal_diagnostics((output / 'run.log').read_text(), ())
        require(code == 0, 'copy translation failed')
        obligations = inventory(output)
        unchanged()
        code = process(output, 'prove', invocation[1], env, 240)
        unchanged()
        obligations.verify()
        summary = validate_creusot(output, suite, code, obligations)
    unchanged()
    seal = checkpoint_seal.capture(output, kind='engine-copy',
        qualification={'suite': suite, 'actual_exit': code, 'summary': summary}, external=external)
    result = {'suite': suite, 'output': str(output), 'seal_sha256': seal, 'summary': summary}
    print(json.dumps(result), flush=True)
    return result


def validate_native(output, code):
    require(code == 0 and (output / 'native.stdout').read_bytes() == b'ENGINE_COPY_NATIVE_OK\n'
            and not (output / 'native.stderr').read_bytes(), 'native image witness failed')
    return {'status': 'NATIVE_COMPLETE_IMAGE_AND_FAILURE_WITNESSES_PASS', 'successful_copy_cases': 113,
            'workspace_prefix_counts': 4081}


def body_control():
    run_receipt.checkout(ROOT)
    before = snapshot()
    output = directory('body-binding')
    staged = stage(output, 'bytes')
    path = output / 'src/lib.rs'
    original = path.read_text()
    require(original.count('pointer.write_bytes(0, count)') == 1, 'body-binding anchor changed')
    path.write_text(original.replace('pointer.write_bytes(0, count)', 'pointer.write_bytes(1, count)'))
    staged['src/lib.rs'] = kani.sha(path)
    tool = tools_identity('bytes')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': tool,
        'scope': SCOPE, 'suite': 'body-binding'})
    try:
        verify_stage(output, 'bytes')
    except RuntimeError as error:
        require(str(error) == 'Engine copy: canonical stage changed', 'unrelated canonical rejection')
    else:
        raise RuntimeError('Changed raw-prefix body admitted')
    receipt.verify()
    require(snapshot() == before, 'body-control source changed')
    seal = checkpoint_seal.capture(output, kind='engine-copy',
        qualification={'suite': 'body-binding', 'status': 'EXPECTED_CANONICAL_RAW_BODY_REJECTION'})
    result = {'suite': 'body-binding', 'output': str(output), 'seal_sha256': seal}
    print(json.dumps(result), flush=True)
    return result


def audited_process(output, label, argv, timeout):
    data = json.loads((output / (label + '-process.json')).read_text())
    require(set(data) == {'command', 'returncode', 'capped', 'timeout_seconds'} and data['command'] == argv
            and type(data['returncode']) is int and data['capped'] is False and data['timeout_seconds'] == timeout,
            'actual command/exit/cap record changed')
    require((output / (label + '.log')).read_bytes() ==
            (output / (label + '.stdout')).read_bytes() + (output / (label + '.stderr')).read_bytes(), 'actual output record changed')
    return data['returncode']


def audit(output, seal, *, quiet=False):
    output = Path(output)
    data = json.loads((output / 'inputs.json').read_text())
    suite, identity = data['suite'], run_receipt.checkout(ROOT)
    require(data['factory'] == identity['factory'] and data['sdk'] == identity['sdk'] and data['sources'] == snapshot(),
            'audit source identity changed')
    require(data['scope'] == SCOPE, 'audit scope changed')
    record = checkpoint_seal.verify(output, seal, factory=identity['factory'], sdk=identity['sdk'], tools=data['binaries'])
    require(record['kind'] == 'engine-copy', 'wrong checkpoint kind')
    if suite == 'body-binding':
        expected = sources('bytes')
        expected['src/lib.rs'] = expected['src/lib.rs'].replace(b'pointer.write_bytes(0, count)', b'pointer.write_bytes(1, count)')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == body
                    for name, body in expected.items()), 'body control changed')
        require(record['qualification'] == {'suite': suite, 'status': 'EXPECTED_CANONICAL_RAW_BODY_REJECTION'}
                and not record['external'], 'wrong body-control seal')
        verify_tools('bytes', data['binaries'])
    else:
        verify_stage(output, suite)
        verify_tools(suite, data['binaries'])
        invocation = commands(output, suite)
        require(data['commands'] == invocation and data['environment'] == environment_identity(environment(suite, output)),
                'audited invocation identity changed')
        code = audited_process(output, 'run', invocation[0], 180)
        if suite in KANI_SUITES:
            key = register(suite)
            declared = kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest(suite))
            require(data['source_inventory'] == {name: [o.check() for o in rows] for name, rows in declared.items()},
                    'source obligation inventory changed')
            summary = kani.validate_run(output, key, code, manifest=manifest(suite))
            require(not record['external'], 'unexpected Kani external input')
        elif suite == 'native':
            require(code == 0 and run_receipt.regular(output / 'witness') and os.access(output / 'witness', os.X_OK),
                    'native compile record changed')
            code = audited_process(output, 'native', invocation[1], 30)
            summary = validate_native(output, code)
            require(not record['external'], 'unexpected native external input')
        else:
            require(data['correspondence'] == CORRESPONDENCE and record['external'] == verify_producer(data['producer']),
                    'range correspondence producer changed')
            if suite == 'erasure':
                creusot.require_erasure_rejection((output / 'run.log').read_text(), code, 'proof::checked')
                summary = {'status': 'EXPECTED_STRICT_ERASURE_REJECTION'}
            else:
                require(code == 0, 'translation exit changed')
                creusot.require_no_fatal_diagnostics((output / 'run.log').read_text(), ())
                code = audited_process(output, 'prove', invocation[1], 240)
                with tempfile.TemporaryDirectory(dir=kani.TEMP) as scratch:
                    obligations = inventory(output, scratch=Path(scratch))
                    summary = validate_creusot(output, suite, code, obligations)
                    obligations.verify()
        require(record['qualification'] == {'suite': suite, 'actual_exit': code, 'summary': summary}, 'qualification seal differs')
    require(data['sources'] == snapshot() and identity == run_receipt.checkout(ROOT), 'audit inputs changed')
    checkpoint_seal.verify(output, seal, factory=identity['factory'], sdk=identity['sdk'], tools=data['binaries'])
    if not quiet:
        print('ENGINE_COPY_AUDIT_PASS', suite, output, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all', 'audit', 'native', 'body-binding', *KANI_SUITES, *CREUSOT_SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    parser.add_argument('--producer-output', type=Path)
    parser.add_argument('--producer-seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.engine-copy.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.action == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'original output/seal required')
            audit(args.output, args.seal_sha256)
        elif args.action == 'all':
            results = [run(suite) for suite in KANI_SUITES]
            producer = producer_ticket(results[0])
            results.extend(run(suite, producer) for suite in CREUSOT_SUITES)
            results.extend((run('native'), body_control()))
            print('ENGINE_COPY_COHORT', json.dumps(results), flush=True)
        elif args.action == 'body-binding':
            body_control()
        else:
            producer = None
            if args.action in CREUSOT_SUITES:
                require(args.producer_output is not None and args.producer_seal_sha256 is not None, 'qualified range producer required')
                producer = {'output': str(args.producer_output), 'seal_sha256': args.producer_seal_sha256}
            run(args.action, producer)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, ValueError, KeyError, OSError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Engine copy refused:', error, file=sys.stderr)
        sys.exit(1)
