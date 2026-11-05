#!/usr/bin/env python3
"""Qualify the pinned Creusot frontend patches with positive/negative fixtures."""
from pathlib import Path
import datetime
import fcntl
import hashlib
import json
import re
import shutil
import subprocess
import sys
import uuid

import creusot
import creusot_report
from creusot_report import parse_report, validate_report, report_goals, proof_counts

ROOT = creusot.ROOT
FIXTURE = ROOT / 'verification/proofs/toolchain/creusot/enum_casts.rs'
CONTINUE_FIXTURE = FIXTURE.with_name('continue.rs')
TAIL_FIXTURE = FIXTURE.with_name('tail_loops.rs')
LITERAL_FIXTURE = FIXTURE.with_name('enum_literals.rs')
FOR_FIXTURE = FIXTURE.with_name('for_loops.rs')
CACHE = creusot.TEMP / 'creusot-frontend-owner'
FUNCTIONS = ('checked_byte', 'checked_byte_bv', 'checked_wide', 'checked_wide_bv',
             'checked_native', 'checked_native_bv', 'logical_byte', 'logical_wide',
             'logical_native', 'logic_context', 'logic_context_bv',
             'ghost_program_context', 'ghost_program_context_bv')
CONTINUE_FUNCTIONS = ('checked_simple', 'checked_nested')
TAIL_FUNCTIONS = ('checked_tail', 'checked_nested')
LITERAL_FUNCTIONS = ('checked_literal_control', 'checked_literal_is_control', 'checked_literal_after_control')
FOR_FUNCTIONS = ('checked_count', 'checked_named_effectful')
FOR_TRANSLATION_MODULES = ('translation',)
TRANSLATION_DISABLED = '#[cfg(any())] // translation-only fixture\n'
TRANSLATION_ENABLED = '#[cfg(all())] // translation-only fixture\n'


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def unsupported_source(representation, variants, target='u64'):
    return ('use creusot_std::prelude::*;\n#[derive(DeepModel)]\n'
            '#[repr(' + representation + ')]\nenum Tag { ' + variants + ' }\n'
            'mod proof {\nuse super::*;\n#[logic(open(self))]\n'
            'fn cast(tag: Tag) -> ' + target + ' { tag as ' + target + ' }\n'
            '#[check(ghost)]\nfn use_cast(tag: Tag) { proof_assert!(cast(tag) == 0' + target + '); }\n}\n')


def stage(output, source):
    (output / 'src').mkdir(parents=True)
    (output / 'src/lib.rs').write_text('#![allow(dead_code)]\n' + source)
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        shutil.copyfile(creusot.PROOF.parent / name, output / name)


def fixture_role(source, modules, selected):
    """Enable only a declared translation-only module; proof source stays exact."""
    require(len(modules) == len(set(modules)) and 'proof' not in modules
            and all(re.fullmatch(r'[a-z][a-z0-9_]*', name) for name in modules),
            'Invalid translation-only fixture module list')
    require(source.count(TRANSLATION_DISABLED) == len(modules) and TRANSLATION_ENABLED not in source,
            'Unexpected translation-only fixture marker count')
    for name in modules:
        require(source.count(TRANSLATION_DISABLED + 'mod ' + name + ' {') == 1,
                'Missing or changed translation-only fixture module: ' + name)
    require(selected == 'proof' or selected in modules, 'Unknown fixture role: ' + selected)
    if selected == 'proof':
        return source
    old = TRANSLATION_DISABLED + 'mod ' + selected + ' {'
    return source.replace(old, TRANSLATION_ENABLED + 'mod ' + selected + ' {', 1)


def expected_reports(functions):
    return {name + '/proof.json': 'vc_' + name for name in functions}


def crate_reports(functions, *, clone_tag=False):
    expected = {'proof/' + name: goal for name, goal in expected_reports(functions).items()}
    if clone_tag:
        expected['impl_Clone_for_Tag/clone/proof.json'] = 'vc_clone_Tag'
    return expected


def check_reports(output, inventory, negative=False, functions=FUNCTIONS, *, clone_tag=False):
    proof_root = output / 'verif/page_pool_creusot_rlib'
    expected = crate_reports(functions, clone_tag=clone_tag)
    inventory.verify()
    require(set(inventory.goals) == set(expected), 'Missing or unexpected frontend source inventories')
    found = {p.relative_to(proof_root).as_posix(): p for p in proof_root.rglob('proof.json')}
    require(set(found) == set(expected), 'Missing or unexpected toolchain proof files: ' + str(sorted(found)))
    leaves = 0
    for name, path in found.items():
        require(not path.is_symlink(), 'Frontend proof-report symlink refused')
        report = parse_report(path.read_text())
        main = expected[name]
        if negative and name == 'proof/checked_byte/proof.json':
            goals = report_goals(report, main)
            require(set(goals) == inventory.goals[name] == {main}, 'Unexpected wrong-tag control goals')
            proved, open_goals = proof_counts(goals[main], allow_open=True)
            require(open_goals == 1, 'Wrong-tag control must have exactly one open goal')
            leaves += proved
        else:
            leaves += validate_report(report, main, inventory.goals[name])['prover_leaves']
    return {'files': len(found), 'prover_leaves': leaves}


def require_rejection(log, fragment):
    log = creusot.diagnostic_text(log)
    headers = re.findall(r'^error(?:\[[^\]]+\])?: .+$', log, re.MULTILINE)
    primary = [line for line in headers if not creusot.one_error_compiler_summary(line)
               and line != 'error: aborting due to 1 previous error']
    require(len(primary) == 1 and fragment in primary[0],
            'Fixture failed for an unexpected reason: ' + str(primary))
    creusot.require_no_fatal_diagnostics(log, [*headers, 'Error: Compilation failed'])


def require_compile_rejection(log, exit_code, fragment):
    require(type(exit_code) is int and exit_code == 1, 'Compiler control requires exit code one')
    require_rejection(log, fragment)


def require_wrong_tag_rejection(log, exit_code):
    log = creusot.diagnostic_text(log)
    errors = re.findall(r'^(?:Error:|error:|error\[[^]]+\]:).*$', log, re.MULTILINE)
    require(type(exit_code) is int and exit_code == 1
            and re.findall(r'^Goal Coma\.([^:\s]+):', log, re.MULTILINE) == ['vc_checked_byte']
            and errors == ['Error: 1 unproved file', "Error: 'why3find prove' failed"],
            'Wrong-tag control failed for an unexpected reason')
    creusot.require_no_fatal_diagnostics(log, errors)


def run():
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    CACHE.mkdir(parents=True, exist_ok=True)
    with (CACHE / 'lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        home = CACHE / 'cargo-home'
        if not home.exists():
            shutil.copytree(creusot.INSTALL / 'cargo-home', home)
        paths = [FIXTURE, CONTINUE_FIXTURE, TAIL_FIXTURE, LITERAL_FIXTURE, FOR_FIXTURE,
                 Path(__file__), Path(creusot.__file__),
                 Path(creusot.__file__).with_suffix('.toml'),
                 Path(creusot.__file__).with_suffix('.nix'),
                 ROOT / 'verification/tools/creusot_report.py',
                 *creusot.FRONTEND_PATCHES,
                 *[creusot.PROOF.parent / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
        before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
        output = creusot.TEMP / ('creusot-frontend-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
        output.mkdir()
        (output / 'inputs.json').write_text(json.dumps({
            'factory': creusot.git(ROOT, 'rev-parse', 'HEAD'),
            'sdk': creusot.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
            'sources': before, 'tool': str(creusot.TOOL.resolve()),
        }, indent=2) + '\n')
        print('Frontend qualification: ' + str(output), flush=True)
        env = creusot.environment(output)
        identity = hashlib.sha256(str(creusot.TOOL.resolve()).encode()).hexdigest()[:12]
        env.update(CARGO_HOME=str(home), CARGO_TARGET_DIR=str(CACHE / ('target-' + identity)),
                   XDG_CACHE_HOME=str(CACHE / ('cache-' + identity)), CARGO_TERM_COLOR='never')
        original = FIXTURE.read_text()
        wrong_anchor = '#[erasure(super::byte)]\n    #[ensures(result == expected_byte(tag))]\n    fn checked_byte('
        require(original.count(wrong_anchor) == 1, 'Wrong-tag mutation anchor changed')
        wrong = original.replace(wrong_anchor, wrong_anchor.replace('expected_byte(tag)',
            'match tag { Tag::Zero => 0u8, Tag::Middle => 18u8, Tag::Last => 255u8, Tag::AfterMiddle => 18u8 }'))
        body_anchor = 'fn checked_byte(tag: Tag) -> u8 { tag as u8 }'
        require(original.count(body_anchor) == 1, 'Erasure mutation anchor changed')
        erasure = original.replace(body_anchor, body_anchor.replace('tag as u8', '(tag as u8) & 1u8'))
        cases = [('positive', original), ('wrong-tag', wrong), ('erasure', erasure),
                 ('repr-u16', unsupported_source('u16', 'A = 0, B = 256')),
                 ('repr-i8', unsupported_source('i8', 'A = -1, B = 17')),
                 ('logical-target-u16', unsupported_source('u8', 'A = 0, B = 255', 'u16')),
                 ('payload', unsupported_source('u8', 'A(u8), B'))]
        continued = CONTINUE_FIXTURE.read_text()
        anchor = "if j == 1 { continue 'attempts; }"
        require(continued.count(anchor) == 1, 'Continue-control mutation anchor changed')
        cases += [('continue-positive', continued),
                  ('continue-break', continued.replace(anchor, "if j == 1 { break 'attempts; }")),
                  ('continue-target', continued.replace(anchor, "if j == 1 { continue 'rounds; }"))]
        tails = TAIL_FIXTURE.read_text()
        anchor = "if m == 1 { continue 'attempts; }"
        body_anchor = 'fn checked_tail(mut n: usize) -> usize {'
        require(tails.count(anchor) == 1 and tails.count(body_anchor) == 1,
                'Tail-loop control anchors changed')
        prefix, checked = tails.split(body_anchor)
        require(checked.count('n -= 1;') == 2, 'Tail-loop body mutation anchor changed')
        cases += [('tail-positive', tails),
                  ('tail-break', tails.replace(anchor, "if m == 1 { break 'attempts; }")),
                  ('tail-target', tails.replace(anchor, "if m == 1 { continue 'rounds; }")),
                  ('tail-body', prefix + body_anchor + checked.replace('n -= 1;', 'n -= 2;', 1))]
        literals = LITERAL_FIXTURE.read_text()
        variant_anchor = 'fn checked_literal_control() -> u8 { Tag::Control as u8 }'
        offset_anchor = 'fn checked_literal_after_control() -> u8 { Tag::AfterControl as u8 }'
        require(literals.count(variant_anchor) == 1, 'Literal variant mutation anchor changed')
        require(literals.count(offset_anchor) == 1, 'Literal scalar mutation anchor changed')
        cases += [('literal-positive', literals),
                  ('literal-variant', literals.replace(variant_anchor,
                      variant_anchor.replace('Tag::Control', 'Tag::Runtime'))),
                  ('literal-offset', literals.replace(offset_anchor,
                      offset_anchor.replace('Tag::AfterControl', 'Tag::Control')))]
        for_source = FOR_FIXTURE.read_text()
        require(for_source.count('mod proof {') == 1, 'For fixture proof-module anchor changed')
        for_prefix, for_checked = for_source.split('mod proof {', 1)
        body_anchor = 'for _ in 0..n { total += 1; }'
        iterator_anchor = 'for _ in { *calls += 1; steps } { total += 1; }'
        require(for_checked.count(body_anchor) == 1, 'For body-control anchor changed')
        require(for_checked.count(iterator_anchor) == 1, 'For iterator-control anchor changed')
        cases += [('for-positive', for_source), ('for-translation-positive', for_source),
                  ('for-body', for_prefix + 'mod proof {' + for_checked.replace(body_anchor,
                      body_anchor.replace('total += 1;', 'total += 2;'))),
                  ('for-iterator', for_prefix + 'mod proof {' + for_checked.replace(iterator_anchor,
                      iterator_anchor.replace('steps }', '(0..n / 2) }')))]
        tuple_prefix, tuple_checked = for_source.split('mod translation {', 1)
        tuple_anchor = 'for n in 0..4usize { consume_tuple(table, summary, n); }'
        require(tuple_checked.count(tuple_anchor) == 1, 'Tuple field-use mutation anchor changed')
        cases += [('for-tuple-field', tuple_prefix + 'mod translation {' + tuple_checked.replace(
            tuple_anchor, tuple_anchor.replace('consume_tuple(table, summary, n)',
                                                'consume_tuple(summary, table, n)')))]
        shadow_anchor = 'consume_tuple(produced, other, 0)'
        require(tuple_checked.count(shadow_anchor) == 1, 'Shadowed-pattern mutation anchor changed')
        cases += [('for-shadowed-field', tuple_prefix + 'mod translation {' + tuple_checked.replace(
            shadow_anchor, 'consume_tuple(other, produced, 0)'))]
        logical_cases = {
            'positive': FUNCTIONS, 'wrong-tag': FUNCTIONS,
            'continue-positive': CONTINUE_FUNCTIONS, 'tail-positive': TAIL_FUNCTIONS,
            'literal-positive': LITERAL_FUNCTIONS, 'for-positive': FOR_FUNCTIONS,
        }
        try:
            for label, source in cases:
                directory = output / label
                selected = 'translation' if label in ('for-translation-positive', 'for-tuple-field', 'for-shadowed-field') else 'proof'
                source = fixture_role(source, FOR_TRANSLATION_MODULES if label.startswith('for-') else (), selected)
                stage(directory, source)
                staged_paths = [directory / 'src/lib.rs', *[directory / name for name in
                                ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
                staged_before = {str(path): creusot.sha(path) for path in staged_paths}
                args = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
                        selected, '--only=coma', '--', '--locked', '--offline']
                with (directory / 'run.log').open('w') as log:
                    case_env = dict(env)
                    if label == 'tail-target':
                        # Exercise expression-label diagnostics as well as rejection.
                        case_env['RUST_LOG'] = 'creusot::validate::erasure=debug'
                    process = subprocess.run(args, cwd=directory, env=case_env,
                                             stdout=log, stderr=subprocess.STDOUT, timeout=240)
                if label in logical_cases:
                    require(process.returncode == 0, 'Frontend translation failed before proof: ' + str(directory))
                    inventory = creusot_report.goal_inventory(
                        directory / 'verif/page_pool_creusot_rlib',
                        crate_reports(logical_cases[label], clone_tag=label in ('positive', 'wrong-tag')),
                        creusot.TOOL / 'bin/why3',
                        translation_root=directory / 'verif/page_pool_creusot_rlib',
                        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
                        config=creusot.TOOL / 'creusot_why3.conf', cwd=directory, env=case_env,
                        output_dir=directory / 'goal-inventory')
                    with (directory / 'run.log').open('a') as log:
                        process = subprocess.run([
                            str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove',
                            '-j', '4', '--', '--locked', '--offline',
                        ], cwd=directory, env=case_env, stdout=log, stderr=subprocess.STDOUT, timeout=240)
                    inventory.verify()
                require(staged_before == {str(path): creusot.sha(path) for path in staged_paths},
                        'Frontend staged input changed: ' + label)
                require(creusot.validate_binaries() == binaries, 'Frontend tool identity changed: ' + label)
                log = (directory / 'run.log').read_text()
                if label == 'for-translation-positive':
                    require(process.returncode == 0, 'Positive for-erasure translation failed: ' + str(directory))
                    print('PASS for-translation-positive: strict erasure translated (not logically proved)', flush=True)
                elif label in ('positive', 'continue-positive', 'tail-positive', 'literal-positive', 'for-positive'):
                    require(process.returncode == 0, 'Positive frontend fixture failed: ' + str(directory))
                    print('PASS ' + label + ': ' + str(check_reports(
                        directory, inventory, functions=logical_cases[label], clone_tag=label == 'positive')), flush=True)
                elif label == 'wrong-tag':
                    require_wrong_tag_rejection(log, process.returncode)
                    print('EXPECTED_REJECTION ' + label + ': ' + str(check_reports(directory, inventory, True, clone_tag=True)), flush=True)
                else:
                    if label == 'erasure' or label.startswith('continue-'):
                        name = 'checked_byte' if label == 'erasure' else 'checked_nested'
                        require_compile_rejection(log, process.returncode, 'failed #[erasure] check for proof::' + name)
                    elif label.startswith('tail-'):
                        name = 'checked_tail' if label == 'tail-body' else 'checked_nested'
                        require_compile_rejection(log, process.returncode, 'failed #[erasure] check for proof::' + name)
                        require('panicked at' not in log and 'internal compiler error' not in log,
                                'Tail-loop diagnostics crashed the compiler')
                    elif label in ('literal-variant', 'literal-offset'):
                        name = 'checked_literal_control' if label == 'literal-variant' else 'checked_literal_after_control'
                        require_compile_rejection(log, process.returncode, 'failed #[erasure] check for proof::' + name)
                    elif label in ('for-body', 'for-iterator'):
                        name = 'checked_count' if label == 'for-body' else 'checked_named_effectful'
                        require_compile_rejection(log, process.returncode, 'failed #[erasure] check for proof::' + name)
                    elif label == 'for-shadowed-field':
                        require_compile_rejection(log, process.returncode, 'failed #[erasure] check for translation::checked_shadowed')
                    elif label == 'for-tuple-field':
                        require_compile_rejection(log, process.returncode, 'failed #[erasure] check for translation::checked_tuple_array_nested')
                    elif label == 'payload':
                        require_compile_rejection(log, process.returncode, 'non-primitive cast')
                    else:
                        require_compile_rejection(log, process.returncode, 'unsupported cast from Tag to ')
                    print('EXPECTED_REJECTION ' + label, flush=True)
        finally:
            require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths},
                    'Toolchain qualification inputs changed')


if __name__ == '__main__':
    try:
        run()
    except (RuntimeError, OSError, subprocess.SubprocessError) as error:
        print('Frontend qualification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
