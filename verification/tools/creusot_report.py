"""Reject incomplete Why3find reports for the checked page-control scope."""
from pathlib import Path
from dataclasses import dataclass, field
from concurrent.futures import ThreadPoolExecutor
import hashlib
import inspect
import json
import math
import re
import subprocess


BASE_METHODS = (
    'word', 'set', 'header', 'committed_pages', 'installed', 'install_store',
    'owner', 'bit', 'boundary', 'free_summary', 'owners',
)
METHODS = BASE_METHODS + ('contains', 'first_occupied', 'mark', 'next_free', 'adjacent_boundary', 'containing', 'release', 'initialize', 'validate', 'recover_runtime', 'attach', 'into_backing', 'allocated_pages', 'claim')
EXPECTED = {
    f'impl_Pool_B/{name}_proof/proof.json': f'vc_{name}_proof_B'
    for name in BASE_METHODS
} | {
    'initialize/initialization_prefix_write/proof.json': 'vc_initialization_prefix_write',
    'initialize/header_format_written/proof.json': 'vc_header_format_written',
    'initialize/header_format_preserved/proof.json': 'vc_header_format_preserved',
    **{f'claim/{name}/proof.json': f'vc_{name}' for name in (
        'rounded_alignment', 'candidate_arithmetic', 'padded_result', 'subtracted_result',
        'unbase_candidate', 'search_progress', 'payload_geometry', 'claim_owner',
        'header_advance', 'marked_valid', 'free_interval_frame', 'claim_effects',
        'prefix_choice', 'claim_positive_witness', 'chain_alignment_one', 'chain_singleton_run',
        'payload_result', 'cleared_prefix', 'minimum_normal_form', 'zero_trace_reflexive', 'old_payload_window',
    )},
    **{f'claim/search/{name}/proof.json': f'vc_{name}' for name in (
        'committed_admit', 'committed_request', 'committed_free_choice', 'aligned_ceiling_bound',
        'committed_rounding_safe', 'committed_rounding_keeps_candidate',
        'committed_cursor_bound', 'committed_skip_occupied',
    )},
    **{f'claim/completeness/{name}/proof.json': f'vc_{name}' for name in (
        'complete_unbase_candidate', 'complete_search_progress', 'complete_prefix_choice',
    )},
    'claim/completeness/impl_Pool_B/claim_committed_proof/proof.json': 'vc_claim_committed_proof_B',
    'claim/impl_Pool_B/claim_proof/proof.json': 'vc_claim_proof_B',
    'claim/claim_committed_without_growth/proof.json': 'vc_claim_committed_without_growth_B',
    'claim/claim_without_growth/proof.json': 'vc_claim_without_growth_B',
    'claim/claim_invalid_client/proof.json': 'vc_claim_invalid_client_B',
    'provider/borrow_control/proof.json': 'vc_borrow_control',
    'claim/store_claim_handoff/proof.json': 'vc_store_claim_handoff_B',
    'claim/fresh_store_admitted/proof.json': 'vc_fresh_store_admitted',
    'provider/handoff_payload/proof.json': 'vc_handoff_payload',
    'provider/initialized_bytes/proof.json': 'vc_initialized_bytes_B',
    'provider/initialized_byte/proof.json': 'vc_initialized_byte_B',
    'provider/metadata_frame/proof.json': 'vc_metadata_frame_B',
    'provider/forget_bound/proof.json': 'vc_forget_bound_B',
    'provider/borrowed_zero/impl_BorrowedBacking/cleared_payload/proof.json': 'vc_cleared_payload',
    'provider/handed_out_payload_is_dirty/proof.json': 'vc_handed_out_payload_is_dirty',
    'provider/impl_PhysicalState/control/proof.json': "vc_control'0",
    'provider/impl_PhysicalState/control_mut/proof.json': 'vc_control_mut',
    'initialize/impl_Pool_B/initialize_proof/proof.json': 'vc_initialize_proof_B',
    'initialize/blank_tables_valid/proof.json': 'vc_blank_tables_valid',
    'initialize/assemble_initialized/proof.json': 'vc_assemble_initialized',
    'initialize/initialize_without_growth/proof.json': 'vc_initialize_without_growth_B',
    'lifecycle/initialized_is_saved_valid/proof.json': 'vc_initialized_is_saved_valid',
    'owner_chunk/proof.json': 'vc_owner_chunk',
    'admitted_owner_update_exists/proof.json': 'vc_admitted_owner_update_exists',
    'install_client/proof.json': 'vc_install_client_B',
    'owner_step_geometry/proof.json': 'vc_owner_step_geometry',
    'owner_word_effect/proof.json': 'vc_owner_word_effect',
    'owner_region_frame/proof.json': 'vc_owner_region_frame',
    'table_write_frame/proof.json': 'vc_table_write_frame',
    'summary_bit_update/proof.json': 'vc_summary_bit_update',
    'free_summary_step/proof.json': 'vc_free_summary_step',
    'free_summary_invariant_reachable/proof.json': 'vc_free_summary_invariant_reachable',
    'queries/impl_Pool_B/contains_proof/proof.json': 'vc_contains_proof_B',
    'queries/impl_Pool_B/first_occupied_proof/proof.json': 'vc_first_occupied_proof_B',
    'queries/query_geometry/proof.json': 'vc_query_geometry',
    'queries/range_match_correspondence/proof.json': 'vc_range_match_correspondence',
    'queries/occupied_chunk_correspondence/proof.json': 'vc_occupied_chunk_correspondence',
    'queries/query_cases/proof.json': 'vc_query_cases',
    'queries/contains_client/proof.json': 'vc_contains_client_B',
    'bit_queries/chunk_matches/proof.json': 'vc_chunk_matches',
    'bit_queries/first_set_bit/proof.json': 'vc_first_set_bit',
    'bit_queries/chunk_first_occupied/proof.json': 'vc_chunk_first_occupied',
    'updates/owner_code_range/proof.json': 'vc_owner_code_range',
    'updates/owner_update_keeps_boundaries/proof.json': 'vc_owner_update_keeps_boundaries',
    'updates/boundary_update_effect/proof.json': 'vc_boundary_update_effect',
    'updates/boundary_summary_bits/proof.json': 'vc_boundary_summary_bits',
    'updates/mark_table_frame/proof.json': 'vc_mark_table_frame',
    'updates/boundary_summaries_reachable/proof.json': 'vc_boundary_summaries_reachable',
    'updates/impl_Pool_B/mark_proof/proof.json': 'vc_mark_proof_B',
    'partition/mark_keeps_partition/proof.json': 'vc_mark_keeps_partition',
    'partition/mark_preserves_partition/proof.json': 'vc_mark_preserves_partition_B',
    'partition/empty_partition_reachable/proof.json': 'vc_empty_partition_reachable',
    'partition/partition_examples/proof.json': 'vc_partition_examples',
    'free_bits/free_pair_facts/proof.json': 'vc_free_pair_facts',
    'free_bits/first_set_in_suffix/proof.json': 'vc_first_set_in_suffix',
    'free_bits/first_free_in_word/proof.json': 'vc_first_free_in_word',
    'free_queries/free_word_correspondence/proof.json': 'vc_free_word_correspondence',
    'free_queries/summary_geometry/proof.json': 'vc_summary_geometry',
    'free_queries/summary_choice_correspondence/proof.json': 'vc_summary_choice_correspondence',
    'free_queries/summary_prefix_full/proof.json': 'vc_summary_prefix_full',
    'free_queries/free_query_cases/proof.json': 'vc_free_query_cases',
    'free_queries/impl_Pool_B/next_free_proof/proof.json': 'vc_next_free_proof_B',
    'free_queries/next_free_limit_client/proof.json': 'vc_next_free_limit_client_B',
    'boundary_bits/last_set_bit/proof.json': 'vc_last_set_bit',
    'boundary_bits/boundary_in_word/proof.json': 'vc_boundary_in_word',
    'boundary_bits/boundary_bit_cases/proof.json': 'vc_boundary_bit_cases',
    'lookup/boundary_geometry/proof.json': 'vc_boundary_geometry',
    'lookup/boundary_word_correspondence/proof.json': 'vc_boundary_word_correspondence',
    'lookup/boundary_summary_geometry/proof.json': 'vc_boundary_summary_geometry',
    'lookup/boundary_summary_correspondence/proof.json': 'vc_boundary_summary_correspondence',
    'lookup/clear_words_pages/proof.json': 'vc_clear_words_pages',
    'lookup/boundary_candidate/proof.json': 'vc_boundary_candidate',
    'lookup/live_head/proof.json': 'vc_live_head',
    'lookup/live_end/proof.json': 'vc_live_end',
    'lookup/nearest_unique/proof.json': 'vc_nearest_unique',
    'lookup/lookup_full_cases/proof.json': 'vc_lookup_full_cases',
    'lookup/lookup_adjacent_cases/proof.json': 'vc_lookup_adjacent_cases',
    'lookup/impl_Pool_B/adjacent_boundary_proof/proof.json': 'vc_adjacent_boundary_proof_B',
    'lookup/impl_Pool_B/containing_proof/proof.json': 'vc_containing_proof_B',
    **{f'equality/{name}/proof.json': f'vc_{name}' for name in (
        'owner_model_matches_oracle', 'run_model_matches_oracle',
        'owner_eq_client', 'owner_ne_client', 'run_eq_client', 'run_ne_client',
    )},
    'validation_helpers/scanned_owner_range/proof.json': 'vc_scanned_owner_range',
    'validation_helpers/scan_step/proof.json': 'vc_scan_step',
    'validation_helpers/scan_complete/proof.json': 'vc_scan_complete',
    'validation_helpers/scan_examples/proof.json': 'vc_scan_examples',
    'validation_helpers/partition_scan_accepts/proof.json': 'vc_partition_scan_accepts',
    'validation_helpers/partition_scan_closed/proof.json': 'vc_partition_scan_closed',
    'validation_helpers/saved_image_witness/proof.json': 'vc_saved_image_witness',
    **{f'option_equality/{name}/proof.json': f'vc_{name}' for name in (
        'option_model_matches_oracle', 'option_run_eq_client', 'option_run_ne_client',
    )},
    'release/exact_run_candidates_unique/proof.json': 'vc_exact_run_candidates_unique',
    'release/release_exact_client/proof.json': 'vc_release_exact_client_B',
    'validation_helpers/coverage_step/proof.json': 'vc_coverage_step',
    'validation_helpers/control_guard/proof.json': 'vc_control_guard',
    'validation_helpers/free_scan_step/proof.json': 'vc_free_scan_step',
    'validation_helpers/boundary_scan_step/proof.json': 'vc_boundary_scan_step',
    'validation/impl_Pool_B/validate_proof/proof.json': 'vc_validate_proof_B',
    'release/release_table_frame/proof.json': 'vc_release_table_frame',
    'release/release_keeps_partition/proof.json': 'vc_release_keeps_partition',
    'release/impl_Pool_B/release_proof/proof.json': 'vc_release_proof_B',
    **{f'recovery/{name}/proof.json': f'vc_{name}' for name in (
        'header_frame', 'prefix_start', 'prefix_no_runtime', 'skip_non_runtime',
        'run_starts_at_cursor', 'prefix_after_release', 'valid_after_release',
        'retained_run_preserved', 'prefix_complete', 'all_retained_runs_preserved',
        'recovery_cases',
    )},
    **{f'recovery/impl_Pool_B/{name}_proof/proof.json': f'vc_{name}_proof_B'
       for name in ('recover_runtime', 'attach', 'into_backing')},
    **{f'counting/{name}/proof.json': f'vc_{name}' for name in (
        'bit_population', 'bit_count_checked', 'ceil32_model_checked',
        'pair_population', 'matching_pair', 'matching_population',
        'owner_population', 'word_slot', 'word_count_step', 'free_padding',
        'owner_cast', 'rounded_value', 'counting_cases', 'bit_population_anchor',
    )},
    'counting/impl_Pool_B/allocated_pages_proof/proof.json': 'vc_allocated_pages_proof_B',
    'counting/validated_count_client/proof.json': 'vc_validated_count_client_B',
    **{f'provider/resource_admission/impl_BorrowedBacking/{name}/proof.json': f'vc_{name}'
       for name in ('page_observation', 'base_observation', 'fixed_growth')},
    **{f'provider/resource_admission/{name}/proof.json': f'vc_{name}' for name in (
        'receiver_count_is_required', 'initialize_and_install_borrowed_image', 'installation_frame',
        'metadata_word', 'metadata_join', 'payload_join', 'decode_window', 'decoded_low_byte', 'complement_low_byte',
        'actual_owner_witness', 'actual_store_owner_witness',
        'committed_claim_borrowed_image', 'actual_committed_owner_witness',
    )},
}
PROVERS = frozenset(('alt-ergo', 'z3', 'cvc4', 'cvc5'))
TACTICS = frozenset(('compute_specified', 'split_vc'))
# Reviewed structural branch/move/fallback/identity operations in the current
# checked translation. Full names only; another helper requires source review.
OWNED_PROGRAM_HELPERS = frozenset((
    'branch_Result_Pool_BorrowedBacking_PoolError',
    'branch_Result_Run_PoolError',
    'branch_Result_bool_PoolError',
    'branch_Result_unit_PoolError',
    'branch_Result_usize_PoolError',
    'from_PoolError',
    'from_residual_Option_Run',
    'from_residual_Result_Run_PoolError',
    'from_residual_Result_unit_PoolError',
    'is_some_Run',
    'ok_or_Run',
    'unwrap_or_Run',
))


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def parse_report(raw):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            require(key not in result, 'Duplicate result key: ' + key)
            result[key] = value
        return result

    def invalid(value):
        raise RuntimeError('Nonfinite JSON constant: ' + value)

    try:
        return json.loads(raw, object_pairs_hook=unique, parse_constant=invalid)
    except (TypeError, ValueError, RecursionError) as error:
        raise RuntimeError('Malformed Why3find report') from error


def proof_counts(node, depth=0, allow_open=False):
    require(depth <= 64, 'Unexpected proof-tree depth')
    if node is None and allow_open:
        return 0, 1
    require(isinstance(node, dict), 'Unproved or malformed proof node')
    if set(node) == {'prover', 'time'}:
        require(isinstance(node['prover'], str) and node['prover'] in PROVERS,
                'Unexpected prover')
        elapsed = node['time']
        require(type(elapsed) in (int, float) and math.isfinite(elapsed) and elapsed >= 0,
                'Invalid prover time')
        return 1, 0
    require(set(node) == {'tactic', 'children'}, 'Unknown proof outcome')
    require(isinstance(node['tactic'], str) and node['tactic'] in TACTICS,
            'Unexpected proof tactic')
    children = node['children']
    require(isinstance(children, list) and len(children) > 0, 'Empty proof decomposition')
    counts = [proof_counts(child, depth + 1, allow_open) for child in children]
    return sum(count[0] for count in counts), sum(count[1] for count in counts)


def proved_leaves(node, depth=0):
    return proof_counts(node, depth)[0]


def report_goals(report, main_goal):
    require(isinstance(report, dict) and set(report) == {'profile', 'proofs'},
            'Unexpected Why3find report format')
    require(report['profile'] == [], 'Unexpected prover profile format')
    proofs = report['proofs']
    require(isinstance(proofs, dict) and set(proofs) == {'Coma'},
            'Missing or unexpected verification module')
    goals = proofs['Coma']
    require(isinstance(goals, dict) and main_goal in goals, 'Missing required main goal')
    require(all(isinstance(name, str) and name.startswith('vc_') for name in goals),
            'Unexpected verification goal')
    return goals


def validate_report(report, main_goal, expected_goals):
    goals = report_goals(report, main_goal)
    require(main_goal in expected_goals and set(goals) == set(expected_goals),
            'Missing or unexpected verification goals: missing='
            + str(sorted(set(expected_goals) - set(goals))) + ', unexpected='
            + str(sorted(set(goals) - set(expected_goals))))
    leaves = sum(proved_leaves(node) for node in goals.values())
    require(leaves > 0, 'No prover result')
    return {'goal_count': len(goals), 'prover_leaves': leaves}


def validate_expected_rejection(report, main_goal, expected_goals):
    goals = report_goals(report, main_goal)
    require(main_goal in expected_goals and set(goals) == set(expected_goals),
            'Unexpected negative-control goals')
    leaves, open_goals = proof_counts(goals[main_goal], allow_open=True)
    leaves += sum(proved_leaves(node) for name, node in goals.items() if name != main_goal)
    require(leaves > 0 and open_goals == 1,
            'Negative control must leave exactly its designated subgoal unproved')
    return {'prover_leaves': leaves, 'open_goals': open_goals}


def validate_directory(proof_root, inventory, expected=EXPECTED):
    proof_root = Path(proof_root)
    require(proof_root.is_dir(), 'Missing proof directory')
    if isinstance(inventory, GoalInventory):
        inventory.verify()
        inventory = inventory.goals
    require(set(inventory) == set(expected), 'Missing or unexpected source goal inventories')
    found = {path.relative_to(proof_root).as_posix(): path
             for path in proof_root.rglob('proof.json')}
    require(set(found) == set(expected),
            'Missing or unexpected proof files: missing=' + str(sorted(set(expected) - set(found)))
            + ', unexpected=' + str(sorted(set(found) - set(expected))))
    summary = {'files': len(found), 'goal_count': 0, 'prover_leaves': 0}
    for name, main_goal in expected.items():
        path = found[name]
        require(not path.is_symlink(), 'Proof-report symlink refused')
        result = validate_report(parse_report(path.read_text()), main_goal, inventory[name])
        summary['goal_count'] += result['goal_count']
        summary['prover_leaves'] += result['prover_leaves']
    return summary


def validate_negative_directory(proof_root, inventory, expected, negative_file):
    """Require every scoped goal, allowing one open main leaf in one file."""
    proof_root = Path(proof_root)
    if isinstance(inventory, GoalInventory):
        inventory.verify()
        inventory = inventory.goals
    require(negative_file in expected and set(expected) <= set(inventory),
            'Missing designated negative goal inventory')
    found = {p.relative_to(proof_root).as_posix(): p for p in proof_root.rglob('proof.json')}
    require(set(found) == set(expected), 'Missing or unexpected negative proof files')
    result = {'files': len(found), 'goal_count': 0, 'prover_leaves': 0, 'open_goals': 0}
    for relative, path in found.items():
        require(not path.is_symlink(), 'Proof-report symlink refused')
        goals = report_goals(parse_report(path.read_text()), expected[relative])
        require(set(goals) == set(inventory[relative]), 'Missing or unexpected negative verification goals')
        result['goal_count'] += len(goals)
        for name, node in goals.items():
            designated = relative == negative_file and name == expected[relative]
            leaves, opened = proof_counts(node, allow_open=designated)
            require(not designated or opened == 1, 'Designated negative must leave exactly one open leaf')
            result['prover_leaves'] += leaves
            result['open_goals'] += opened
    require(result['prover_leaves'] > 0 and result['open_goals'] == 1,
            'Unexpected negative proof outcome')
    return result


def theory_goals(text, *, extra_names=()):
    """Read the pinned Why3 printer's *generated* Coma theory, not Coma syntax.

    Why3 has already resolved imports and generated their VCs. Only the current
    single-Coma-theory format is admitted. No hand parser tries to infer VCs from
    Rust contracts or Coma `let`s. A changed printer grammar requires review.
    """
    # Why3 comments nest. Keep newlines so declaration anchors stay meaningful.
    output, cursor, depth = [], 0, 0
    while cursor < len(text):
        if text.startswith('(*', cursor):
            depth += 1
            cursor += 2
        elif text.startswith('*)', cursor):
            require(depth > 0, 'Malformed Why3 printer comment')
            depth -= 1
            cursor += 2
        else:
            char = text[cursor]
            output.append(char if depth == 0 or char == '\n' else ' ')
            cursor += 1
    require(depth == 0, 'Unterminated Why3 printer comment')
    text = ''.join(output)
    require(re.findall(r'^\s*theory\s+(\S+)', text, re.M) == ['Coma']
            and text.rstrip().endswith('\nend'),
            'Unexpected Why3 theory set')
    require(not re.search(r'^\s*(?:module|lemma)\b', text, re.M),
            'Unreviewed Why3 proof declaration')
    names = re.findall(r"^\s*goal\s+([A-Za-z_][A-Za-z0-9_']*)\s*:", text, re.M)
    require(len(names) == len(re.findall(r'^\s*goal\b', text, re.M)),
            'Unrecognized generated goal identity')
    require(all(re.fullmatch(r"vc_[A-Za-z0-9_']+", name) or name in extra_names for name in names),
            'Unrecognized generated goal identity')
    require(len(names) == len(set(names)), 'Duplicate generated goal identity')
    return frozenset(names)


def audit_checked_coma(source, *, source_path=None):
    """Admit this finite reviewed translation's crate-local type program helpers.

    Source/stage and whole-crate hashes bind the exact helper manifest. Pinned
    helper naming can omit later generic arguments: this is not a general
    instantiation or call-graph proof. Logical DeepModel definitions are separate.
    The authenticated owner_eq/run_eq/option_run_eq wrappers have distinct names.
    """
    # VecBounds has an extra unproved query-crate Clone derive; none of its
    # derived program/trait helpers may enter a checked client.
    owned = re.compile(r"(?:^|_)(?:Config|Owner|PoolError|Run|VecBounds)(?:_|'|$)")
    programs = re.findall(r"^[ \t]*let[ \t]+([A-Za-z_][A-Za-z0-9_']*)", source, re.M)
    leaked = {name for name in programs if owned.search(name) and name not in OWNED_PROGRAM_HELPERS}
    constructors = re.findall(r"\bdyn_(?:Debug|PartialEq|Eq|Clone)_[A-Za-z0-9_']+", source)
    leaked.update(name for name in constructors if owned.search(name))
    location = '' if source_path is None else ' at ' + str(source_path)
    require(not leaked, 'Unchecked original-derived helper in checked Coma' + location + ': ' + str(sorted(leaked)))


def input_hashes(roots, files):
    paths = set(Path(path) for path in files)
    for root in roots:
        require(root.is_dir(), 'Missing translation/import directory: ' + str(root))
        paths.update(path for path in root.rglob('*')
                     if path.is_file() and path.suffix in ('.coma', '.why', '.mlw'))
    require(all(path.is_file() for path in paths), 'Missing inventory input')
    return {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(paths)}


@dataclass(frozen=True)
class GoalInventory:
    goals: dict
    roots: tuple
    files: tuple
    hashes: dict
    original_source_goals: dict = field(default_factory=dict)

    def verify(self):
        require(input_hashes(self.roots, self.files) == self.hashes,
                'Translation, imports or Why3 changed after goal enumeration')


_DEFAULT_CHECKED_AUDITOR = object()


def goal_inventory(proof_root, expected, why3_binary, *, load_paths, config, cwd, env, output_dir,
                   translation_root, original_source_goals=None, checked_auditor=_DEFAULT_CHECKED_AUDITOR):
    """Print every crate Coma before proof search; never learn scope from proof.json.

    Call after translation-only and before prove-only. `load_paths` must contain
    the same pinned package imports as Why3find. The caller authenticates the
    pinned Why3/Coma implementation; its default standard library remains part
    of that tool trust boundary. All explicitly supplied imports, translations,
    configuration and the Why3 executable are content-rechecked after proving.
    Outside the checked proof subtree, only the exact explicit original-source
    file/goal classification is admitted. Those goals remain unproved and may
    not supply unchecked derived helpers to the checked clients.
    """
    proof_root, output_dir = Path(proof_root), Path(output_dir)
    translation_root = Path(translation_root)
    original_source_goals = {} if original_source_goals is None else original_source_goals
    auditor_files = ()
    if checked_auditor is _DEFAULT_CHECKED_AUDITOR:
        checked_auditor = audit_checked_coma
    else:
        require(callable(checked_auditor), 'Checked translation auditor must be callable')
        try:
            auditor_source = inspect.getsourcefile(checked_auditor)
        except TypeError:
            auditor_source = None
        require(auditor_source is not None, 'Checked translation auditor lacks captured source')
        auditor_path = Path(auditor_source)
        require(auditor_path.is_file() and not auditor_path.is_symlink(), 'Invalid checked auditor source')
        auditor_files = (auditor_path.resolve(),)
    require(proof_root.is_dir(), 'Missing fresh Coma translation directory')
    require(proof_root.is_relative_to(translation_root) and translation_root.is_dir(),
            'Proof scope escapes crate translation root')
    require(not any(translation_root.rglob('proof.json')), 'Goal enumeration must precede proof reports')
    sources = sorted(translation_root.rglob('*.coma'))
    require(sources and all(not path.is_symlink() for path in sources),
            'Missing or symlinked Coma translation')
    roots = tuple(dict.fromkeys((translation_root, *(Path(path) for path in load_paths))))
    files = (Path(why3_binary), Path(config), *auditor_files)
    before = input_hashes(roots, files)
    output_dir.mkdir(parents=True, exist_ok=False)

    def enumerate_file(source):
        checked = source.is_relative_to(proof_root)
        relative = source.relative_to(translation_root)
        if checked:
            require(checked_auditor(source.read_text(), source_path=source) is None,
                    'Checked translation auditor returned an invalid result')
        printed = output_dir / relative.with_suffix('.why')
        printed.parent.mkdir(parents=True, exist_ok=True)
        args = [str(why3_binary), 'prove', '--print-theory', '--config=' + str(config),
                '--warn-off=unused_variable,axiom_abstract,clone_not_abstract']
        for path in load_paths:
            args += ['-L', str(path)]
        args.append(str(source))
        with printed.open('w') as out, printed.with_suffix('.log').open('w') as err:
            process = subprocess.run(args, cwd=cwd, env=env, stdout=out, stderr=err)
        require(process.returncode == 0, 'Why3 goal enumeration failed: ' + str(printed.with_suffix('.log')))
        goals = theory_goals(printed.read_text(), extra_names=() if checked else ('refines',))
        name = ((source.relative_to(proof_root).with_suffix('') / 'proof.json').as_posix()
                if checked else relative.as_posix())
        return checked, name, goals

    with ThreadPoolExecutor(max_workers=4) as workers:
        enumerated = list(workers.map(enumerate_file, sources))
    goals = {name: names for checked, name, names in enumerated if checked and names}
    originals = {name: names for checked, name, names in enumerated if not checked}
    require(set(originals) == set(original_source_goals),
            'Unregistered original-source Coma files: missing=' + str(sorted(set(original_source_goals) - set(originals)))
            + ', unexpected=' + str(sorted(set(originals) - set(original_source_goals))))
    require(all(originals[name] == frozenset(required) for name, required in original_source_goals.items()),
            'Original-source goal classification differs')
    require(set(goals) == set(expected),
            'Generated goal-file scope differs: missing=' + str(sorted(set(expected) - set(goals)))
            + ', unexpected=' + str(sorted(set(goals) - set(expected))))
    require(all(main in goals[name] for name, main in expected.items()),
            'Fresh translation lacks a required main goal')
    inventory = GoalInventory(goals, roots, files, before, originals)
    inventory.verify()
    return inventory
