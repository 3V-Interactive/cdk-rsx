#!/usr/bin/env python3
"""Install isolated pinned Kani or run source-linked allocator proof suites."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import tomllib
import urllib.request
import uuid
import buddy_fragments
import kani_obligations
import kani_install

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / 'verification'
TEMP = VERIFY / 'tmp'
PIN = tomllib.loads(Path(__file__).with_suffix('.toml').read_text())
PLATFORM = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src'
LAUNCHER = TEMP / 'kani-launcher/bin'
KANI = TEMP / 'kani-home' / ('kani-' + PIN['version'])
SUITES = {
    'geometry': ('geometry.rs', 4),
    'pointer-fit': ('pointer_fit.rs', 1),
    'negative': ('negative.rs', 1),
    'contracts': ('contracts.rs', 2),
    'equality': ('equality.rs', 2),
    'equality-negative': ('equality_negative.rs', 1),
    'option-equality': ('option_equality.rs', 1),
    'buddy': ('buddy.rs', 4),
    'buddy-ceil64': ('buddy_ceil64.rs', 1),
    'buddy-minimum': ('buddy_minimum.rs', 1),
    'buddy-minimum-negative': ('buddy_minimum_negative.rs', 1),
    'buddy-ceil64-negative': ('buddy_ceil64_negative.rs', 1),
    'buddy-step': ('buddy_step.rs', 1),
    'buddy-split': ('buddy_split.rs', 2),
    'buddy-split-negative': ('buddy_split_negative.rs', 1),
    'buddy-coalesce-research': ('buddy_coalesce.rs', 2),
    'buddy-coalesce-witness': ('buddy_coalesce_witness.rs', 1),
    'buddy-coalesce-negative': ('buddy_coalesce_negative.rs', 1),
    'buddy-negative': ('buddy_negative.rs', 1),
    'buddy-bins': ('buddy_bins.rs', 6),
    'buddy-bins-negative': ('buddy_bins_negative.rs', 1),
    'buddy-bins-heap-negative': ('buddy_bins_heap_negative.rs', 1),
    'slab-links': ('slab_links.rs', 6),
    'slab-links-negative': ('slab_links_negative.rs', 1),
    'slab-slots': ('slab_slots.rs', 2),
    'slab-slots-negative': ('slab_slots_negative.rs', 1),
    'slab-hinted-slots-research': ('slab_hinted_slots_research.rs', 2),
    'buddy-acquire-research': ('buddy_acquire_probe.rs', 1),
    'buddy-spans-research': ('buddy_spans.rs', 6),
    'count-ones': ('count_ones.rs', 1),
    'count-ones-negative': ('count_ones_negative.rs', 1),
    'ceil32': ('ceil32.rs', 1),
    'ceil32-negative': ('ceil32_negative.rs', 1),
}

NEGATIVE_CONTROLS = {
    'buddy-ceil64-negative': 'NEGATIVE_CONTROL_BUDDY_CEIL64_TRUNCATES',
    'buddy-minimum-negative': 'NEGATIVE_CONTROL_BUDDY_MINIMUM_LARGER',
    'negative': 'NEGATIVE_CONTROL_EXACT_STRIDE',
    'equality-negative': 'NEGATIVE_CONTROL_RUN_COUNT',
    'buddy-negative': 'NEGATIVE_CONTROL_BUDDY_SHARED_WORD',
    'buddy-bins-negative': 'NEGATIVE_CONTROL_BIN_PREDECESSOR',
    'buddy-bins-heap-negative': 'NEGATIVE_CONTROL_BIN_PREDECESSOR',
    'buddy-split-negative': 'NEGATIVE_CONTROL_ACQUIRED_CELL_FREE',
    'slab-links-negative': 'NEGATIVE_CONTROL_SLAB_PREDECESSOR',
    'buddy-coalesce-negative': 'NEGATIVE_CONTROL_COALESCED_LEAF_FREE',
    'slab-slots-negative': 'NEGATIVE_CONTROL_SLAB_NEXT_SLOT',
    'count-ones-negative': 'NEGATIVE_CONTROL_COUNT_ONES',
    'ceil32-negative': 'NEGATIVE_CONTROL_CEIL32',
}


EXPECTED_HARNESSES = {
    'buddy-ceil64': {'transient::proofs::ceil64_matches_wide_rounding'},
    'buddy-minimum': {'transient::proofs::minimum_matches_branch'},
    'buddy-minimum-negative': {'transient::proofs::negative_minimum_uses_larger_operand'},
    'buddy-ceil64-negative': {'transient::proofs::negative_ceil64_truncates_partial_word'},
    'geometry': {
        'transient::proofs::small_layout_geometry',
        'transient::proofs::classifier_covers_valid_layouts',
        'transient::proofs::direct_run_geometry',
        'transient::proofs::priority_band_roundtrip',
    },
    'pointer-fit': {'transient::proofs::real_arena_header_recovery'},
    'buddy-step': {'transient::proofs::exhausted_source_keeps_empty_heap'},
    'buddy-split': {'transient::proofs::acquire_metadata_exact',
                    'transient::proofs::acquire_pointwise_free_conservation'},
    'buddy-split-negative': {'transient::proofs::negative_acquired_cell_stays_free'},
    'buddy-coalesce-research': {'transient::proofs::release_metadata_exact',
                                'transient::proofs::release_pointwise_free_conservation'},
    'buddy-coalesce-witness': {'transient::proofs::upper_half_seven_level_coalesce_witness'},
    'buddy-coalesce-negative': {'transient::proofs::negative_coalesced_leaf_stays_free'},
    'buddy': {
        'transient::proofs::buddy_geometry',
        'transient::proofs::buddy_set_exact',
        'transient::proofs::buddy_clear_exact',
        'transient::proofs::buddy_roundtrip',
    },
    'buddy-negative': {'transient::proofs::negative_clearing_one_order_empties_shared_word'},
    'buddy-bins': {
        'transient::proofs::page_link_exact_local_contract',
        'transient::proofs::page_link_heap',
        'transient::proofs::page_unlink_heap',
        'transient::proofs::page_rebin_heap',
        'transient::proofs::page_unlink_exact_local_contract',
        'transient::proofs::page_rebin_exact_local_contract',
    },
    'buddy-bins-negative': {'transient::proofs::negative_link_preserves_old_head_predecessor'},
    'buddy-bins-heap-negative': {'transient::proofs::negative_heap_link_preserves_old_head_predecessor'},
    'slab-links': {
        'transient::proofs::slab_link_heap', 'transient::proofs::slab_link_hinted',
        'transient::proofs::slab_unlink_heap', 'transient::proofs::slab_unlink_hinted',
        'transient::proofs::slab_roundtrip_heap', 'transient::proofs::slab_roundtrip_hinted',
    },
    'slab-links-negative': {'transient::proofs::negative_link_preserves_old_slab_predecessor'},
    'slab-slots': {
        'transient::proofs::slab_bump_heap', 'transient::proofs::slab_reuse_heap',
    },
    'slab-slots-negative': {'transient::proofs::negative_bump_returns_following_slot'},
    'slab-hinted-slots-research': {
        'transient::proofs::slab_bump_hinted', 'transient::proofs::slab_reuse_hinted',
    },
    'buddy-acquire-research': {'transient::proofs::fresh_minimum_exact_header'},
    'buddy-spans-research': {
        'transient::proofs::two_minimum_spans',
        'transient::proofs::minimum_then_maximum',
        'transient::proofs::maximum_then_minimum',
        'transient::proofs::split_next_order',
        'transient::proofs::second_maximum_fails',
        'transient::proofs::full_depth_split_and_coalesce',
    },
    'negative': {'transient::proofs::negative_exact_size_class'},
    'contracts': {
        'transient::proofs::prove_span_contract',
        'transient::proofs::span_contract_composes_into_placement',
    },
    'equality': {
        'page_pool::proofs::owner_eq_ne_contract',
        'page_pool::proofs::run_eq_ne_contract',
    },
    'equality-negative': {'page_pool::proofs::negative_run_identity_drops_count'},
    'option-equality': {'page_pool::proofs::option_run_eq_ne_contract'},
    'count-ones': {'page_pool::proofs::count_ones_matches_bit_count'},
    'count-ones-negative': {'page_pool::proofs::negative_count_ones_drops_low_bit'},
    'ceil32': {'page_pool::proofs::ceil32_matches_wide_arithmetic'},
    'ceil32-negative': {'page_pool::proofs::negative_ceil32_rounds_down'},
    'page-pool': {
        'proofs::bounded_claim_release_history_preserves_partition',
        'proofs::word_boundaries_preserve_exact_runs_and_protected_pages',
        'proofs::growth_failure_preserves_control_and_distinguished_live_run',
        'proofs::rejected_claims_and_releases_do_not_change_control',
        'proofs::recycled_store_zero_request_is_exactly_the_previously_committed_prefix',
        'proofs::corrupt_header_recovery_rejects_before_any_write',
    },
}


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(argv, **kwargs):
    return subprocess.run([str(x) for x in argv], check=True, **kwargs)


def git(repo, *args):
    return subprocess.check_output(['git', '-C', str(repo), *args], text=True).strip()


def environment(*, provision=False):
    home = TEMP / 'rustup'
    require(not home.is_symlink(), 'Kani needs a private proof Rustup home')
    if not provision:
        require((home / 'toolchains' / PIN['rust_toolchain'] / 'bin/rustc').is_file(),
                'Required existing Kani toolchain is absent; implicit installation forbidden')
    env = dict(os.environ)
    # Proof tools never select or modify the SDK's retention compiler.
    for key in ('RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'CARGO_ENCODED_RUSTFLAGS',
                'RUSTFLAGS', 'RUSTUP_TOOLCHAIN', 'RUSTC', 'CARGO_BUILD_TARGET',
                'CARGO', 'LD_LIBRARY_PATH', 'LD_PRELOAD', 'LD_AUDIT'):
        env.pop(key, None)
    env.update(KANI_HOME=str(TEMP / 'kani-home'), RUSTUP_HOME=str(TEMP / 'rustup'),
               RUSTC=str(KANI / 'toolchain/bin/rustc'), CARGO=str(KANI / 'toolchain/bin/cargo'),
               RUSTUP_TOOLCHAIN=PIN['rust_toolchain'],
               PATH=str(KANI / 'toolchain/bin') + ':' + env['PATH'],
               PYTHONDONTWRITEBYTECODE='1')
    return env


def setup():
    require(sys.platform == 'linux' and platform.machine() == 'x86_64',
            'This tool pin covers x86_64 Linux only')
    if not (LAUNCHER / 'kani').exists():
        env = dict(os.environ, CARGO_TARGET_DIR=str(TEMP / 'install-target'))
        command(['rustup', 'run', PIN['bootstrap_toolchain'], 'cargo', 'install',
                 '--locked', '--version', PIN['version'], '--root',
                 TEMP / 'kani-launcher', 'kani-verifier'], env=env)
    # Always authenticate a downloaded bundle before handing it to the installer.
    bundle = TEMP / ('kani-' + PIN['version'] + '.tar.gz')
    if not bundle.exists():
        urllib.request.urlretrieve(PIN['bundle_url'], bundle)
    require(sha(bundle) == PIN['bundle_sha256'], 'Kani release bundle hash mismatch')
    command([LAUNCHER / 'cargo-kani', 'setup', '--use-local-bundle', bundle],
            env=environment(provision=True))
    require((KANI / 'rust-toolchain-version').read_text().strip() == PIN['rust_toolchain'],
            'Unexpected verifier toolchain')
    print('Installed pinned Kani in verification/tmp; production toolchain untouched')


def validate_diagnostics(text):
    # This backend warning admits an altered call with an invented argument.
    # Other ordinary compiler warnings are not a qualification failure.
    require('not enough arguments, inserting non-deterministic value'
            not in ' '.join(text.split()), 'Unqualified backend argument warning')
    plain = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', text)
    fatal = re.compile(r'^[ \t]*(?:'
        r'(?:[A-Za-z0-9_./-]+:[ \t]+)?(?:error(?:\[[^]]+\])?|fatal(?: runtime error| error| exception)?|(?:rustc-)?llvm error|cbmc error):'
        r'|thread\b.*\bpanicked at\b|panicked at\b|internal compiler error\b'
        r'|terminate called\b|segmentation fault\b|bus error\b|aborted(?:\s|$)|killed(?:\s|$)'
        r'|process didn.t exit successfully:.*(?:\bSIG[A-Z0-9]+\b|\(signal:\s*\d+)'
        r'|thread\b.*\bhas overflowed its stack\b'
        r'|\[(?:ERROR|FATAL)(?:\s|\]))', re.I)
    for line in plain.splitlines():
        if line.lstrip().lower().startswith('warning:'):
            continue
        require(not fatal.search(line), 'Fatal verifier diagnostic: ' + line.strip())
        if line.lstrip().startswith('{'):
            try:
                message = json.loads(line)
            except (ValueError, TypeError):
                continue
            if isinstance(message, dict) and message.get('reason') == 'compiler-message':
                message = message.get('message')
            level = message.get('level') if isinstance(message, dict) else None
            require(not isinstance(level, str) or not (level.startswith('error') or level in ('fatal', 'ice')),
                    'Fatal JSON compiler diagnostic')


def result_status(suite):
    if (suite.endswith(('-research', '-experimental'))
            or suite in ('contracts', 'page-pool', 'stable-bad-producer', 'stable-bad-consumer')):
        return 'EXPERIMENTAL_UNQUALIFIED'
    return 'EXPECTED_COUNTEREXAMPLE' if suite in NEGATIVE_CONTROLS else 'PASS'


def validate_run(output, suite, exit_code, *, expected_report_sha256=None, expected_log_sha256=None,
                 manifest=None):
    """Consume a complete report together with its backend diagnostics."""
    output = Path(output)
    result, log = output / 'result.json', output / 'run.log'
    require(all(path.is_file() and not path.is_symlink() for path in (result, log)),
            'Missing or symlinked verifier report/diagnostic log')
    if expected_report_sha256 is not None:
        require(sha(result) == expected_report_sha256, 'Changed producer report')
    if expected_log_sha256 is not None:
        require(sha(log) == expected_log_sha256, 'Changed producer diagnostic log')
    validate_diagnostics(log.read_text())
    return validate_report(json.loads(result.read_text()), suite, exit_code, manifest=manifest)


def validate_report(report, suite, exit_code, *, manifest=None):
    require(report['tools']['kani'] == PIN['version'], 'Unexpected Kani result version')
    require(report['metadata']['target'] == PIN['target'], 'Unexpected proof target')
    require(report['tools']['rustc'] == PIN['rustc_version'], 'Unexpected proof rustc')
    require(report['tools']['cbmc'].startswith(PIN['cbmc_version'] + ' '), 'Unexpected CBMC')
    summary = report['verification_results']['summary']
    expected = EXPECTED_HARNESSES[suite]
    obligations = kani_obligations.required(suite, expected, manifest=manifest)
    count = len(expected)
    require(summary['status'] == 'completed' and summary['executed'] == count
            and summary['total_harnesses'] == count, 'Incomplete or unexpected harness set')
    results = report['verification_results']['results']
    require(isinstance(results, list) and len(results) == count,
            'Missing or unexpected per-harness results')
    require(all(isinstance(result, dict) for result in results), 'Invalid harness result')
    require({result['harness_id'] for result in results} == expected,
            'Missing, duplicate or unexpected harness identity')
    is_negative = suite in NEGATIVE_CONTROLS
    expected_status = 'Failure' if is_negative else 'Success'
    for result in results:
        require(result['status'] == expected_status,
                'Unexpected harness result status: ' + str(result['status']))
        checks = result['checks']
        require(isinstance(checks, list) and len(checks) > 0,
                'Harness has no property checks: ' + result['harness_id'])
        require(all(isinstance(check, dict) for check in checks), 'Invalid property check')
        kani_obligations.validate(checks, obligations[result['harness_id']], result['harness_id'],
                                 negative=is_negative)
        for check in checks:
            if check['category'] == 'cover':
                # An unreachable cover does not establish its nonvacuity claim.
                require(check['status'] == 'Satisfied', 'Mandatory cover was not satisfied')
            else:
                allowed = ('Success', 'Unreachable', 'Failure') if is_negative else (
                    'Success', 'Unreachable')
                require(check['status'] in allowed,
                        'Failed, unsupported or undetermined property check')
        if not is_negative:
            require(any(check['category'] == 'assertion' and check['status'] == 'Success'
                        for check in checks),
                    'Harness has no reachable successful assertion: ' + result['harness_id'])
    checks = [check for result in results for check in result['checks']]
    if is_negative:
        failures = [check for check in checks if check['status'] == 'Failure']
        require(exit_code == 1 and summary['successful'] == 0 and summary['failed'] == count
                and len(failures) == 1 and failures[0]['category'] == 'assertion'
                and failures[0]['description'].strip('"') == NEGATIVE_CONTROLS[suite],
                'Negative control must fail only its designated false assertion')
    else:
        require(exit_code == 0 and summary['failed'] == 0
                and summary['successful'] == count, 'Verification did not pass')
    return summary


def run(suite, timeout):
    kani_obligations.required(suite, EXPECTED_HARNESSES[suite])
    require(not git(ROOT, 'status', '--porcelain'), 'Commit factory source before qualification')
    require((LAUNCHER / 'kani').is_file() and (KANI / 'toolchain/bin/rustc').is_file(),
            'Run python3 verification/tools/kani.py setup first')
    tool_identity = kani_install.capture(TEMP)
    suffix = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = TEMP / 'runs' / (suffix + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True, exist_ok=False)
    env = environment()
    result_path = output / 'result.json'
    args = ['-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', str(result_path)]
    if suite == 'page-pool':
        sources = [PLATFORM / 'memory/page_pool.rs',
                   VERIFY / 'proofs/page-pool/kani/src/lib.rs',
                   VERIFY / 'proofs/page-pool/kani/Cargo.toml']
        env['CARGO_TARGET_DIR'] = str(output / 'target')
        argv = [LAUNCHER / 'cargo-kani', '--manifest-path', sources[-1], *args]
    elif suite in ('equality', 'equality-negative', 'option-equality', 'count-ones', 'count-ones-negative', 'ceil32', 'ceil32-negative'):
        proof = VERIFY / 'proofs/page-pool/kani' / SUITES[suite][0]
        sources = [PLATFORM / 'memory/page_pool.rs', proof]
        if suite in ('count-ones', 'count-ones-negative', 'ceil32', 'ceil32-negative'):
            sources.append(VERIFY / 'proofs/page-pool/shared/count_model.rs')
        production_source = sources[0]
        original = production_source.read_bytes()
        tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
        staged = output / 'page_pool.rs'
        staged.write_bytes(original + tail)
        require(staged.read_bytes() == original + tail, 'Source staging differs')
        main = output / 'main.rs'
        main.write_text('extern crate core;\nmod page_pool;\nfn main() {}\n')
        env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
        argv = [LAUNCHER / 'kani', main, '--target-dir', output / 'target', *args]
    else:
        proof = VERIFY / 'proofs/allocator/kani' / SUITES[suite][0]
        sources = [PLATFORM / 'allocation.rs', PLATFORM / 'transient.rs', proof]
        if suite in ('buddy', 'buddy-step', 'buddy-split', 'buddy-split-negative',
                     'buddy-coalesce-research', 'buddy-coalesce-witness', 'buddy-coalesce-negative',
                     'buddy-negative', 'buddy-bins', 'buddy-bins-negative', 'buddy-bins-heap-negative',
                     'buddy-acquire-research', 'buddy-spans-research'):
            sources.append(VERIFY / 'proofs/allocator/kani/buddy_support.rs')
        if suite in ('buddy-acquire-research', 'buddy-spans-research'):
            sources.append(VERIFY / 'proofs/allocator/kani/buddy_span_support.rs')
        if suite in ('buddy-bins-negative', 'buddy-bins-heap-negative'):
            sources.append(VERIFY / 'proofs/allocator/kani/buddy_bins_negative_support.rs')
        if suite in ('slab-links', 'slab-links-negative'):
            sources.append(VERIFY / 'proofs/allocator/kani/slab_support.rs')
        if suite in ('buddy-ceil64', 'buddy-ceil64-negative'):
            sources.append(VERIFY / 'proofs/allocator/shared/ceil64.rs')
        if suite in ('slab-slots', 'slab-slots-negative', 'slab-hinted-slots-research'):
            sources.append(VERIFY / 'proofs/allocator/kani/slab_slot_support.rs')
        production_source = sources[1]
        original = sources[1].read_bytes()
        tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
        fragments = None
        if suite in ('buddy-split', 'buddy-split-negative', 'buddy-coalesce-research',
                     'buddy-coalesce-witness', 'buddy-coalesce-negative'):
            sources.append(VERIFY / 'tools/buddy_fragments.py')
            wrapper, fragments = buddy_fragments.stage(original,
                'coalesce' if suite.startswith('buddy-coalesce') else 'split')
            tail = wrapper + tail
        staged = output / 'transient.rs'
        staged.write_bytes(original + tail)
        require(staged.read_bytes() == original + tail, 'Source staging differs')
        # Append a child module to access private helpers; do not edit SDK source.
        main = output / 'main.rs'
        main.write_text('extern crate core;\n#[path=' + json.dumps(str(sources[0]))
                        + '] mod allocation;\nmod transient;\nfn main() {}\n')
        env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
        argv = [LAUNCHER / 'kani', main, '--target-dir', output / 'target', *args]
        if suite == 'contracts':
            argv += ['-Z', 'function-contracts', '-Z', 'stubbing']
    sources += [Path(__file__), Path(__file__).with_suffix('.toml'), *kani_obligations.INPUTS, *kani_install.INPUTS]
    before = {str(p.relative_to(ROOT)): sha(p) for p in sources}
    if suite != 'page-pool':
        require(hashlib.sha256(original).hexdigest() == before[str(production_source.relative_to(ROOT))],
                'Production source changed during staging')
    identities = {'factory': git(ROOT, 'rev-parse', 'HEAD'),
                  'sdk': git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
                  'sdkStatus': git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                  'sources': before, 'toolIdentity': tool_identity}
    require(not git(ROOT, 'status', '--porcelain') and not identities['sdkStatus'],
            'Factory and SDK must be clean')
    staged_hashes = {}
    if suite != 'page-pool':
        staged_hashes = {path.name: sha(path) for path in (main, staged)}
        identities['staged'] = staged_hashes
        identities['exactProductionPrefixBytes'] = len(original)
        if suite in ('buddy-split', 'buddy-split-negative', 'buddy-coalesce-research',
                     'buddy-coalesce-witness', 'buddy-coalesce-negative'):
            identities['sourceFragments'] = fragments
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    metadata_sha = sha(output / 'inputs.json')
    print('Running ' + suite + '; local output: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                              stdout=log, stderr=subprocess.STDOUT)
    require(before == {str(p.relative_to(ROOT)): sha(p) for p in sources},
            'Source changed while verification was running')
    require(all((output / name).is_file() and not (output / name).is_symlink()
                for name in ('inputs.json', *staged_hashes)),
            'Missing or symlinked producer metadata/staged file')
    require(sha(output / 'inputs.json') == metadata_sha, 'Producer metadata changed during verification')
    require(staged_hashes == {name: sha(output / name) for name in staged_hashes},
            'Staged compilation files changed during verification')
    if suite != 'page-pool':
        require(staged.read_bytes() == original + tail, 'Staged source changed during verification')
    require(identities['factory'] == git(ROOT, 'rev-parse', 'HEAD')
            and identities['sdk'] == git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
            and not git(ROOT, 'status', '--porcelain')
            and not git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
            'Producer checkout identity changed during verification')
    require(result_path.is_file(), 'Verifier produced no result; inspect run.log')
    kani_install.verify(tool_identity, TEMP)
    summary = validate_run(output, suite, proc.returncode)
    print(json.dumps({'suite': suite, 'status': result_status(suite),
                      'summary': summary, 'output': str(output)}, indent=2))
    return {'output': str(output), 'exit_code': proc.returncode,
            'result_sha256': sha(result_path), 'log_sha256': sha(output / 'run.log'),
            'inputs_sha256': metadata_sha, 'staged_sha256': staged_hashes}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='action', required=True)
    sub.add_parser('setup')
    sub.add_parser('tool-help', help='Show Kani options using the isolated installation')
    p = sub.add_parser('run')
    p.add_argument('suite', choices=[*SUITES, 'page-pool'])
    p.add_argument('--timeout', type=int, default=180)
    options = parser.parse_args()
    TEMP.mkdir(exist_ok=True)
    with (TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if options.action == 'setup':
            setup()
        elif options.action == 'tool-help':
            require((LAUNCHER / 'kani').is_file() and (KANI / 'toolchain/bin/rustc').is_file(),
                    'Install the pinned isolated tools before inspecting Kani options')
            kani_install.capture(TEMP)
            command([LAUNCHER / 'kani', '--help'], env=environment())
        else:
            run(options.suite, options.timeout)
            if options.suite == 'equality':
                run('equality-negative', options.timeout)
            elif options.suite == 'count-ones':
                run('count-ones-negative', options.timeout)
            elif options.suite == 'ceil32':
                run('ceil32-negative', options.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
