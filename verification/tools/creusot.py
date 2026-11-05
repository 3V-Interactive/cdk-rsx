#!/usr/bin/env python3
"""Build isolated pinned Creusot and verify erasure-linked page-pool operations."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
import uuid
import creusot_report
import equality_bridge
import standard_contracts

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / 'verification'
TEMP = VERIFY / 'tmp'
INSTALL = TEMP / 'creusot-install'
SOURCE = INSTALL / 'source'
TOOL = INSTALL / 'nix-result'
PIN = tomllib.loads(Path(__file__).with_suffix('.toml').read_text())
FRONTEND_PATCHES = tuple(Path(__file__).parent / entry['path'] for entry in PIN['frontend_patches'])
NIX_EXPRESSION = Path(__file__).with_suffix('.nix')
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs'
PROOF = VERIFY / 'proofs/page-pool/creusot/control.rs'
PROOF_DIR = PROOF.parent
PROOF_FILES = tuple(PROOF_DIR / name for name in (
    'control.rs', 'queries.rs', 'bit_queries.rs', 'updates.rs',
    'partition.rs', 'free_bits.rs', 'free_queries.rs', 'provider.rs',
    'boundary_bits.rs', 'lookup.rs', 'equality.rs',
    'validation_helpers.rs', 'validation.rs', 'option_equality.rs', 'release.rs', 'initialize.rs',
    'lifecycle.rs', 'recovery.rs', 'counting.rs', 'claim.rs', 'resource_admission.rs', 'borrowed_zero.rs',
)) + (ROOT / 'verification/proofs/provider/creusot/copy_fill.rs',)
ERASURE_TARGETS = tuple(PROOF_DIR / n for n in ('equality_targets.rs', 'option_equality_targets.rs')) + (PROOF_DIR.parent / 'shared/count_model.rs', ROOT / 'verification/proofs/provider/creusot/borrowed_backing.rs')
MODEL_CONTROLS = {
    'payload-bound-model': ('provider.rs',
        '\n        && (run.start@ + run.count@ - 1) * PAGE_BYTES@ <= backing_payload(backing).len()',
        '', 'provider/initialized_byte'),
    'dirty-handoff': ('provider.rs',
        'proof_assert!(!initialized_run(**state, run));',
        'proof_assert!(initialized_run(**state, run));', 'provider/handed_out_payload_is_dirty'),
    'count-model': ('counting.rs', 'if bits <= 0 || 64 < bits { 0 }',
                    'if bits <= 0 || 64 < bits { 1 }', 'counting/bit_population_anchor'),
    'ceil-model': ('counting.rs',
        '#[erasure(super::super::count_model::ceil32_model)]\n#[ensures(result@ == (value@ + 31) / 32)]',
        '#[erasure(super::super::count_model::ceil32_model)]\n#[ensures(result@ == value@ / 32)]',
        'counting/ceil32_model_checked'),
    'equality-model': ('equality.rs', 'left.count == right.count',
                       'left.count != right.count', 'equality/run_model_matches_oracle'),
    'option-equality-model': ('option_equality.rs', '(None, None) => true',
                              '(None, None) => false', 'option_equality/option_model_matches_oracle'),
}


ERASURE_CONTROLS = {
    'claim-zero-omission': (
        'claim.rs',
        '''unsafe {
                    zero_payload(&mut self.backing, p * PAGE_BYTES..end.min(committed) * PAGE_BYTES,
                        ghost!(&mut **state));
                }''',
        '{}',
        'page_pool::proof::claim::<impl page_pool::Pool<B>>::claim_proof',
    ),
    'claim-zero-erasure': (
        'claim.rs', 'p * PAGE_BYTES..end.min(committed) * PAGE_BYTES',
        'p * PAGE_BYTES..p * PAGE_BYTES',
        'page_pool::proof::claim::<impl page_pool::Pool<B>>::claim_proof',
    ),
    'erasure': (
        'control.rs',
        '((self.word_proof(OWNER_OFFSET, page / 32, words) >> ((page % 32) * 2)) & 3) as u8',
        '((self.word_proof(OWNER_OFFSET, page / 32, words) >> ((page % 32) * 2)) & 1) as u8',
        'page_pool::proof::<impl page_pool::Pool<B>>::owner_proof',
    ),
    'claim-erasure': (
        'claim.rs', 'let run = Run { start: p, count };',
        'let run = Run { start: p, count: count + 1 };',
        'page_pool::proof::claim::<impl page_pool::Pool<B>>::claim_proof',
    ),
}


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def one_error_compiler_summary(line):
    return re.fullmatch(r'error: could not compile .+ due to 1 previous error'
                        r'(?:; [1-9][0-9]* warnings? emitted)?', line) is not None


def command(argv, **kwargs):
    return subprocess.run([str(x) for x in argv], check=True, **kwargs)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(repo, *args):
    return subprocess.check_output(['git', '-C', str(repo), *args], text=True).strip()


def validate_source():
    require(git(SOURCE, 'rev-parse', '--show-toplevel') == str(SOURCE), 'Wrong tool source root')
    require(git(SOURCE, 'rev-parse', 'HEAD') == PIN['revision'], 'Unexpected Creusot source')
    require(not git(SOURCE, 'status', '--porcelain'), 'Creusot source checkout has changes')
    require(sha(SOURCE / 'flake.lock') == PIN['flake_lock_sha256'], 'Unexpected Nix lock')
    require(sha(SOURCE / 'Cargo.lock') == PIN['cargo_lock_sha256'], 'Unexpected Cargo lock')
    require(len(FRONTEND_PATCHES) == len(set(FRONTEND_PATCHES)), 'Duplicate verifier frontend patch')
    for patch, entry in zip(FRONTEND_PATCHES, PIN['frontend_patches']):
        require(set(entry) == {'path', 'sha256'} and sha(patch) == entry['sha256'],
                'Unexpected verifier frontend patch: ' + str(patch))


def validate_binaries():
    binaries = {name: TOOL / 'bin' / name for name in PIN['binary_sha256']
                if not name.endswith('-payload')}
    compiler_dir = (TOOL / 'bin/creusot-rustc').resolve().parent
    for name in ('cargo-creusot', 'creusot-rustc'):
        binaries[name + '-payload'] = compiler_dir / ('.' + name + '-wrapped')
    for name, expected in PIN['binary_sha256'].items():
        require(binaries[name].is_file() and sha(binaries[name]) == expected,
                'Unexpected pinned binary: ' + name)
    require((TOOL / 'creusot_why3.conf').read_bytes() ==
            (SOURCE / 'creusot-install/creusot_why3.conf').read_bytes(),
            'Unexpected prover command configuration')
    config = INSTALL / 'config/creusot/why3.conf'
    if config.exists():
        settings = tomllib.loads(config.read_text())
        require(set(settings) == {'main'} and set(settings['main']) <=
                {'magic', 'running_provers_max', 'memlimit', 'timelimit'},
                'Local Why3 configuration overrides the pinned prover setup')
    return {name: str(path.resolve()) for name, path in binaries.items()}


def setup():
    INSTALL.mkdir(parents=True, exist_ok=True)
    if not SOURCE.exists():
        command(['git', 'clone', '--depth', '1', '--branch', 'v' + PIN['version'],
                 PIN['source_url'], SOURCE])
    validate_source()
    command(['nix', '--extra-experimental-features', 'nix-command flakes',
             'build', '--impure', '--file', NIX_EXPRESSION, '--argstr', 'source', SOURCE,
             '--argstr', 'revision', PIN['revision'], '--argstr', 'patches_json',
             json.dumps([str(path) for path in FRONTEND_PATCHES]),
             '--out-link', TOOL], cwd=ROOT)
    validate_binaries()
    command([TOOL / 'bin/cargo-creusot', 'creusot', 'version'])
    print('Pinned Creusot installed; production compiler and sources unchanged')


def environment(output):
    env = dict(os.environ)
    for key in ('RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'CARGO_ENCODED_RUSTFLAGS',
                'RUSTFLAGS', 'RUSTUP_TOOLCHAIN', 'RUSTC', 'CARGO_BUILD_TARGET',
                'CREUSOT_DATA_HOME', 'LD_LIBRARY_PATH', 'WHY3CONFIG', 'WHY3_CONFIG',
                'WHY3FIND_CONFIG', 'WHY3LIB', 'WHY3DATA', 'WHY3LOADPATH'):
        env.pop(key, None)
    tool_identity = TOOL.resolve().name
    env.update(PATH=str(TOOL / 'bin') + ':' + env['PATH'],
               CARGO_HOME=str(INSTALL / 'cargo-home'),
               CARGO_TARGET_DIR=str(INSTALL / 'targets' / tool_identity),
               XDG_CACHE_HOME=str(INSTALL / 'cache' / tool_identity),
               XDG_CONFIG_HOME=str(INSTALL / 'config'))
    return env


def function_body(source, name):
    found = re.search(r'\bfn ' + re.escape(name) + r'\b', source)
    require(found is not None, 'Missing function: ' + name)
    start = source.index('{', found.end())
    cursor, depth = start + 1, 1
    while depth:
        require(cursor < len(source), 'Unclosed function: ' + name)
        depth += (source[cursor] == '{') - (source[cursor] == '}')
        cursor += 1
    return source[start:cursor]


def audit_oracle_calls(source):
    # Shared ordinary Rust oracles are erasure targets, never assumed callees.
    code = re.sub(r'//[^\n]*', '', source)
    require(not re.search(r'\b(?:bit_count|ceil32_model)\s*\(', code),
            'Call to an unchecked oracle erasure target')
    code = re.sub(r'#\[erasure\(super::super::count_model::(?:bit_count|ceil32_model)\)\]', '', code)
    require(not re.search(r'\bcount_model\b', code),
            'Unchecked oracle namespace/import/alias outside erasure attributes')


def audit_proof():
    source = '\n'.join(path.read_text() for path in PROOF_FILES)
    audit_oracle_calls(source)
    admission = (PROOF_DIR / 'resource_admission.rs').read_text()
    ordinary = re.sub(r'#\[erasure\([^\n]*\)\]\n', '', admission)
    require(not re.search(r'(?:\.\s*(?:pages|control_ptr|grow_to|zero)\s*\(|'
                          r'\bBacking\s*::\s*(?:pages|control_ptr|grow_to|zero)\b)', ordinary),
            'Original borrowed receiver primitive used as an assumed proof callee')
    require('Perm<*const [u64]>' not in source,
            'Control resources must use byte permissions, not an aligned u64 surrogate')
    names = set(re.findall(r'\bfn (\w+_proof)\b', source))
    require(names == {name + '_proof' for name in creusot_report.METHODS} |
            {'read_proof', 'write_proof'}, 'Unexpected checked-method set')
    trusted = [re.search(r'\bfn (\w+)\b', source[m.end():]).group(1)
               for m in re.finditer(r'#\[\s*(?:[A-Za-z_]\w*\s*::\s*)*trusted\s*\]', source)]
    require(trusted == ['read_proof', 'write_proof', 'observed_pages',
                        'grow_pages', 'observed_control_ptr', 'control_add', 'zero_metadata', 'zero_payload',
                        *equality_bridge.LEAVES, *equality_bridge.OPTION_LEAVES, *equality_bridge.COUNT_LEAVES],
            'Unexpected trusted proof function')
    equality_bridge.audit_wrappers((PROOF_DIR / 'equality.rs').read_text())
    equality_bridge.audit_option_wrappers((PROOF_DIR / 'option_equality.rs').read_text())
    equality_bridge.audit_count_wrapper((PROOF_DIR / 'counting.rs').read_text())
    require(source.count('extern_spec!') == 2, 'Unexpected external contract declaration')
    fill = ROOT / 'verification/proofs/provider/creusot/copy_fill.rs'
    standard_contracts.audit_copy_fill(fill.read_text())
    std_contract = function_body('fn std_tcb ' + source.split('extern_spec!', 1)[1], 'std_tcb')
    expected_std_contract = """{
        impl<T> Option<T> {
            #[requires(match self { None => true, Some(t) => f.precondition((t,)) })]
            #[ensures(match self {
                None => resolve(f) && result == true,
                Some(t) => f.postcondition_once((t,), result),
            })]
            fn is_none_or(self, f: impl FnOnce(T) -> bool + Destruct) -> bool;
        }
    }"""
    require(re.sub(r'\s+', '', std_contract) == re.sub(r'\s+', '', expected_std_contract),
            'Unreviewed standard-library primitive contract')
    require(not re.search(r'\b(?:assume|admit|conjure)\s*!?\s*\(', source),
            'Unchecked proof assumption')
    require(not re.search(r'#\[requires\(\s*false\s*\)\]', source),
            'Vacuous proof precondition')
    calls = set(re.findall(r'\b(?:self|pool)\.(\w+)\s*\(', source))
    require(calls <= names, 'Call to an unchecked original Pool method: ' + str(calls - names))
    static_calls = set(re.findall(r'\b(?:Pool(?:::[^\n]*?)?|Self)::(\w+)\s*\(', source))
    require(static_calls <= names, 'Unchecked static Pool call: ' + str(static_calls - names))
    require(source.count('.backing.') == 2 and source.count('ptr::') == 7,
            'Raw backing access outside the declared bridge')
    require(re.sub(r'\s+', '', function_body(source, 'observed_pages')) == '{backing.pages()}',
            'Page observer differs from the Backing primitive')
    primitives = {
        'grow_pages': '{backing.grow_to(pages)}',
        'observed_control_ptr': '{backing.control_ptr()}',
        'control_add': '{unsafe{pointer.add(offset)}}',
        'zero_metadata': '{unsafe{ptr::write_bytes(pointer,value,count)}}',
        'zero_payload': '{unsafe{backing.zero(bytes)}}',
    }
    for name, body in primitives.items():
        require(re.sub(r'\s+', '', function_body(source, name)) == body,
                'Physical primitive body differs: ' + name)
    for name in ('read', 'write'):
        actual = re.sub(r'\s+', '', function_body(PRODUCT.read_text(), name))
        checked = re.sub(r'\s+', '', function_body(source, name + '_proof'))
        require(actual == checked, 'Raw bridge body differs from production: ' + name)


def stage(output):
    # Original methods carry no specifications and are not used as proof callees.
    # Mark them unverified only to retain their full THIR as erasure targets.
    # Remove exactly these inserted attributes to recover byte-identical source.
    original = PRODUCT.read_text()
    marker = '#[creusot_std::prelude::trusted]'
    require(marker not in original, 'Unexpected proof annotation in production source')
    staged = re.sub(r'(?m)^([ \t]*)((?:pub(?:\([^)]*\))? )?(?:unsafe )?fn )',
                    lambda m: m[1] + marker + '\n' + m[1] + m[2], original)
    staged = re.sub(r'(?m)^([ \t]*)((?:pub )?const )',
                    lambda m: m[1] + marker + '\n' + m[1] + '#[creusot_std::prelude::constant(eval)]\n' + m[1] + m[2], staged)
    staged = staged.replace('#[derive(Clone, Copy, Debug, PartialEq, Eq)]',
                            '#[derive(creusot_std::prelude::DeepModel)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
    recovered = re.sub(r'(?m)^[ \t]*#\[(?:creusot_std::prelude::trusted|creusot_std::prelude::constant\(eval\)|derive\(creusot_std::prelude::DeepModel\))\]\n', '', staged)
    # Compare while retaining the original indentation of the fn line.
    require(recovered == original, 'Production-body staging changed source')
    (output / 'src').mkdir()
    (output / 'src/page_pool.rs').write_text(staged + '\n#[path="control.rs"] mod proof;\n')
    for path in PROOF_FILES:
        (output / 'src' / path.name).write_bytes(path.read_bytes())
    for path in ERASURE_TARGETS:
        (output / 'src' / path.name).write_bytes(path.read_bytes())
        staged_product = output / 'src/page_pool.rs'
        staged_product.write_text(staged_product.read_text() + f'\n#[path="{path.name}"] mod {path.stem};\n')
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((PROOF_DIR / name).read_bytes())
    (output / 'src/lib.rs').write_text('#![feature(const_destruct)]\n#![allow(dead_code, unexpected_cfgs)]\n#![recursion_limit="512"]\nmod page_pool;\n')
    return len(original.encode())


def proof_inputs(extra=()):
    return [PRODUCT, *PROOF_FILES, *ERASURE_TARGETS, *FRONTEND_PATCHES, NIX_EXPRESSION,
            Path(__file__), Path(__file__).with_suffix('.toml'),
            Path(creusot_report.__file__), Path(standard_contracts.__file__), *[PROOF_DIR / name for name in
               ('Cargo.toml', 'Cargo.lock', 'why3find.json')], *extra]


def run(translate_only, control=None, *, extra_inputs=(), scope='all'):
    require(scope in ('all', 'initialization', 'claim') and (control is None or scope == 'all'),
            'Invalid proof scope/control combination')
    validate_source()
    audit_proof()
    require((TOOL / 'bin/cargo-creusot').exists(), 'Run creusot.py setup first')
    binaries = validate_binaries()
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = TEMP / ('creusot-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True, exist_ok=False)
    paths = proof_inputs(extra_inputs)
    before = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    require(PIN['target'] == equality_bridge.TARGET, 'Equality consumer target mismatch')
    bridge, bridge_paths = equality_bridge.qualify(output, TOOL / 'bin/rustc', paths)
    stage(output)
    staged_proof = output / 'src/control.rs'
    if control in ERASURE_CONTROLS:
        filename, old, new, _ = ERASURE_CONTROLS[control]
        staged_proof = output / 'src' / filename
        source = staged_proof.read_text()
        require(source.count(old) == 1, 'Missing erasure-control mutation target')
        staged_proof.write_text(source.replace(old, new))
        translate_only = True
    elif control == 'semantic':
        source = staged_proof.read_text()
        require(source.count('fn owner_chunk(') == 1, 'Missing semantic-control mutation target')
        staged_proof.write_text(source.replace('fn owner_chunk(', '#[ensures(result == 0u64)]\nfn owner_chunk('))
    elif control in MODEL_CONTROLS:
        filename, old, new, _ = MODEL_CONTROLS[control]
        staged_proof = output / 'src' / filename
        source = staged_proof.read_text()
        require(source.count(old) == 1, 'Missing comparison-model control target')
        staged_proof.write_text(source.replace(old, new))
    staged_paths = sorted((output / 'src').rglob('*.rs')) + [output / name for name in
                         ('Cargo.toml', 'Cargo.lock', 'why3find.json')]
    staged_before = {str(path.relative_to(output)): sha(path) for path in staged_paths}
    (output / 'inputs.json').write_text(json.dumps({
        'factory': git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sdk_status': git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
        'sources': before, 'staged': staged_before, 'creusot_revision': PIN['revision'],
        'creusot_frontend_patches': PIN['frontend_patches'],
        'nix_store': str(TOOL.resolve()), 'binaries': binaries, 'negative_control': control, 'scope': scope,
    }, indent=2) + '\n')
    print('Creusot output: ' + str(output), flush=True)
    selected = (('page_pool/proof/owner_chunk',) if control == 'semantic' else
                ('page_pool/proof/' + MODEL_CONTROLS[control][3],) if control in MODEL_CONTROLS else
                ('page_pool/proof/claim', 'page_pool/proof/provider') if scope == 'initialization'
                else ('page_pool/proof/claim/impl_Pool_B/claim_proof',) if scope == 'claim'
                else ('page_pool/proof',))
    # Leave room for other isolated worktrees on the shared 64-core host.
    args = [TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error', '-j', '8', *selected,
            '--only=coma', '--', '--locked']
    equality_bridge.verify(bridge, output, bridge_paths)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(a) for a in args], cwd=output, env=environment(output),
                                stdout=log, stderr=subprocess.STDOUT)
    require(before == {str(p.relative_to(ROOT)): sha(p) for p in paths}, 'Proof inputs changed during run')
    require(staged_before == {str(path.relative_to(output)): sha(path) for path in staged_paths},
            'Staged proof changed during translation')
    equality_bridge.verify(bridge, output, bridge_paths)
    if control in ERASURE_CONTROLS:
        log = (output / 'run.log').read_text()
        designated = 'error: failed #[erasure] check for ' + ERASURE_CONTROLS[control][3]
        require(result.returncode != 0 and designated in log,
                'Altered executable body was not rejected by erasure checking')
        require(log.count('error: failed #[erasure] check') == 1,
                'Unexpected erasure-control failure')
        for line in log.splitlines():
            if line.startswith(('error:', 'error[')):
                require(line == designated
                        or line == 'error: aborting due to 1 previous error'
                        or one_error_compiler_summary(line),
                        'Unrelated erasure-control compiler failure: ' + line)
            elif line.startswith('Error:'):
                require(line == 'Error: Compilation failed',
                        'Unrelated erasure-control tool failure: ' + line)
        print('EXPECTED_' + control.upper().replace('-', '_') + '_REJECTION: ' + str(output))
        return
    require(result.returncode == 0, 'Creusot translation failed; see ' + str(output / 'run.log'))
    proof_root = output / 'verif/page_pool_creusot_rlib/page_pool/proof'
    inventory = creusot_report.goal_inventory(
        proof_root, creusot_report.EXPECTED, TOOL / 'bin/why3',
        load_paths=[TOOL / 'share/why3find/packages/creusot'],
        config=TOOL / 'creusot_why3.conf', cwd=output, env=environment(output),
        output_dir=output / 'goal-inventory')
    if translate_only:
        print('TRANSLATED (not proved): ' + str(output))
        return
    # Prove exactly the already-enumerated translation. Recompiling here would
    # sever the link between the independent goal inventory and proof.json.
    args = [TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '8', *selected,
            '--', '--locked']
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(a) for a in args], cwd=output, env=environment(output),
                                stdout=log, stderr=subprocess.STDOUT)
    require(before == {str(p.relative_to(ROOT)): sha(p) for p in paths}, 'Proof inputs changed during run')
    require(staged_before == {str(path.relative_to(output)): sha(path) for path in staged_paths},
            'Staged proof changed during verification')
    require(validate_binaries() == binaries, 'Pinned verifier identity changed during run')
    inventory.verify()
    equality_bridge.verify(bridge, output, bridge_paths)
    if control == 'semantic':
        report_path = output / 'verif/page_pool_creusot_rlib/page_pool/proof/owner_chunk/proof.json'
        require(result.returncode != 0 and report_path.is_file(),
                'False semantic postcondition did not produce a failed proof')
        report = creusot_report.parse_report(report_path.read_text())
        creusot_report.validate_expected_rejection(report, 'vc_owner_chunk',
                                                 inventory.goals['owner_chunk/proof.json'])
        log = (output / 'run.log').read_text()
        require('Goal Coma.vc_owner_chunk:' in log and 'Error: 1 unproved file' in log,
                'Unexpected semantic-control failure')
        print('EXPECTED_SEMANTIC_REJECTION: ' + str(output))
        return
    if control in MODEL_CONTROLS:
        name = MODEL_CONTROLS[control][3]
        goal = creusot_report.EXPECTED[name + '/proof.json']
        report_path = output / 'verif/page_pool_creusot_rlib/page_pool/proof' / name / 'proof.json'
        require(result.returncode != 0 and report_path.is_file(),
                'False equality-model mapping did not produce a failed proof')
        report = creusot_report.parse_report(report_path.read_text())
        creusot_report.validate_expected_rejection(report, goal, inventory.goals[name + '/proof.json'])
        log = (output / 'run.log').read_text()
        require('Goal Coma.' + goal + ':' in log and 'Error: 1 unproved file' in log,
                'Unexpected equality-model control failure')
        print('EXPECTED_' + control.upper().replace('-', '_') + '_REJECTION: ' + str(output))
        return
    require(result.returncode == 0, 'Creusot failed; see ' + str(output / 'run.log'))
    if scope != 'all':
        expected = ({'claim/impl_Pool_B/claim_proof/proof.json':
                     creusot_report.EXPECTED['claim/impl_Pool_B/claim_proof/proof.json']}
                    if scope == 'claim' else
                    {name: main for name, main in creusot_report.EXPECTED.items()
                     if name.startswith(('claim/', 'provider/'))})
        require(expected, 'Missing selected proof scope')
        summary = creusot_report.validate_directory(proof_root,
            {name: inventory.goals[name] for name in expected}, expected=expected)
    else:
        summary = creusot_report.validate_directory(proof_root, inventory)
    print(json.dumps({'status': 'PASS', 'scope': scope, 'summary': summary, 'output': str(output)}, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['setup', 'run', 'controls'])
    parser.add_argument('--translate-only', action='store_true')
    parser.add_argument('--scope', choices=('all', 'initialization', 'claim'), default='all')
    parser.add_argument('--control', choices=(*ERASURE_CONTROLS, 'semantic', *MODEL_CONTROLS))
    args = parser.parse_args()
    require(not args.control or args.action == 'run' and not args.translate_only and args.scope == 'all',
            '--control requires run without --translate-only')
    TEMP.mkdir(exist_ok=True)
    with (TEMP / '.creusot-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.action == 'setup':
            setup()
        elif args.control:
            run(False, args.control)
        elif args.action == 'controls':
            for control in (*ERASURE_CONTROLS, 'semantic'):
                run(False, control)
        else:
            run(args.translate_only, scope=args.scope)
            if not args.translate_only:
                for control in (*ERASURE_CONTROLS, 'semantic'):
                    run(False, control)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
