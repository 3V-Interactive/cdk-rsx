"""Cross-check the application-facing IC inventory against two independent sources."""
import json
from pathlib import Path
import re

from async_delivery import digest, require

# These are projections of individual methods. An entry does not imply
# complete method semantics, let alone implementation correspondence.
PROJECTED = {
    'ProvisionDesk': ('create_canister', 'update_settings', 'delete_canister'),
    'ChunkDesk': ('upload_chunk', 'clear_chunk_store', 'stored_chunks', 'install_chunked_code'),
    'UpgradeDesk': ('install_code',),
    'ResourceDesk': ('uninstall_code',),
    'ManagementDesk': ('canister_status', 'start_canister', 'stop_canister', 'deposit_cycles'),
    'DrawDesk': ('raw_rand',),
    'OutcallDesk': ('http_request',),
    'FlexibleDesk': ('flexible_http_request',),
    'VisibilityDesk': ('canister_info', 'canister_metadata', 'fetch_canister_logs'),
    'KeyDesk': ('ecdsa_public_key', 'sign_with_ecdsa', 'schnorr_public_key', 'sign_with_schnorr',
                'vetkd_public_key', 'vetkd_derive_key'),
    'SnapshotDesk': ('take_canister_snapshot', 'load_canister_snapshot',
                     'list_canister_snapshots', 'delete_canister_snapshot'),
}
OPEN = {
    'observability': ('canister_metrics', 'node_metrics_history', 'subnet_metrics', 'subnet_info',
                      'list_canisters'),
    'snapshotBytes': ('read_canister_snapshot_metadata', 'read_canister_snapshot_data',
                      'upload_canister_snapshot_metadata', 'upload_canister_snapshot_data'),
    'bitcoin': ('bitcoin_get_utxos', 'bitcoin_get_balance', 'bitcoin_send_transaction',
                'bitcoin_get_current_fee_percentiles', 'bitcoin_get_block_headers'),
    'provisional': ('provisional_create_canister_with_cycles', 'provisional_top_up_canister'),
}
MODES = set('I G U RQ NRQ TQ CQ Ry Rt CRy CRt C CC F T s'.split())
CELLS = 76 * len(MODES) * 2
VALIDATION = Path('rs/embedders/src/wasm_utils/validation.rs')
SERVICE = Path('rs/types/management_canister_types/tests/ic.did')


def methods():
    names = [name for group in (PROJECTED, OPEN) for entries in group.values() for name in entries]
    require(len(names) == len(set(names)) == 45, 'Incomplete or duplicated IC management inventory')
    return set(names)


def signatures(root):
    """Read the actual Rust validator's two import maps and the management DID."""
    code = (root / VALIDATION).read_text()
    groups = []
    for kind in ('common', '32_only'):
        start = 'fn get_valid_system_apis_' + kind + '('
        require(code.count(start) == 1, 'Expected one validator import map per width')
        block = code.split(start)[1].split('\n    ];')[0]
        names = re.findall(r'^\s+"(\w+)",\n\s+vec!\[\(', block, re.M)
        require(len(names) == len(set(names)) == block.count('API_VERSION_IC0'),
                'Unrecognized validator import map')
        groups.append(set(names))
    common, legacy = groups
    require(len(legacy) == 9 and len(common) == 68 and 'mint_cycles128' in common
            and common.isdisjoint(legacy), 'Unexpected replica-only import or width')
    did = (root / SERVICE).read_text().partition('service ic : {')[2]
    # The Bitcoin service is specified separately. The local replica adds
    # rename_canister, which is not an ordinary public management method.
    listed = re.findall(r'^\s+(\w+)\s*:\s*\(', did, re.M)
    require(set(listed) == (methods() - set(OPEN['bitcoin'])) | {'rename_canister'}
            and len(listed) == len(set(listed)), 'Management DID differs from inventory')
    return common - {'mint_cycles128'}, legacy


def table(root):
    """Expand the public import table independently of TLA+ or Rust."""
    base = root / 'ic-interface-spec'
    names = re.findall(r'^### IC method \x60(\w+)\x60', (base / 'management-canister.md').read_text(), re.M)
    require(set(names) == methods() and len(names) == len(set(names)), 'Management spec differs from inventory')
    text = (base / 'canister-interface.md').read_text()
    sections = text.partition('### Overview of imports')[2].partition('The comment after each')[0].split(
        'The following System API functions are only available if')
    require(len(sections) == 2, 'Expected a separate Wasm32 import table')
    rows = []
    seen = set()
    for legacy, section in enumerate(sections):
        for block in re.split(r'^    ic0\.', section, flags=re.M)[1:]:
            name = block.split(':')[0].strip()
            modes = set(block.partition('//')[2].partition('\n')[0].split())
            require(name not in seen and modes and modes <= MODES | {'*', 'Q'} and
                    ('Q' in modes) == (name == 'msg_deadline'), 'Unknown System API context or import')
            seen.add(name)
            if '*' in modes:
                modes |= MODES - {'s'}
            for mode in MODES:
                for width in (32, 64):
                    if width == 64 and legacy:
                        result = 'absent'
                    elif 'Q' in modes and mode in ('RQ', 'NRQ', 'TQ'):
                        result = 'ambiguous'
                    else:
                        result = 'listed' if mode in modes else 'trap'
                    rows.append((name, mode, width, result))
    return rows


def check_rows(rows, pins):
    require(len(rows) == len({row[:3] for row in rows}) == CELLS, 'Missing or duplicate System API cell')
    require(digest(json.dumps(sorted(rows)).encode()) == pins['matrix'], 'System API matrix changed')
    return {name for name, _, _, classification in rows if classification == 'absent'}, {r[0] for r in rows}


def matrix(log, pins):
    rows = []
    for line in log.splitlines():
        if line.startswith('<<"IMPORT"'):
            match = re.fullmatch(r'<<"IMPORT", "(\w+)", "(\w+)", (32|64), "(\w+)">>', line)
            require(match, 'Malformed System API projection')
            rows.append((match[1], match[2], int(match[3]), match[4]))
    check_rows(rows, pins)
    return dict(cells=len(rows), sha256=pins['matrix'])


def review(roots, pins):
    if roots.get('spec'):
        legacy, names = check_rows(table(roots['spec']), pins)
        require(width_digest(names - legacy, legacy) == pins['widths'], 'Spec import widths changed')
    if roots.get('replica'):
        require(width_digest(*signatures(roots['replica'])) == pins['widths'], 'Replica import widths changed')


def width_digest(common, legacy):
    return digest(json.dumps([sorted(common), sorted(legacy)]).encode())
