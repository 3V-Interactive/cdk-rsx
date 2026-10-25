#!/usr/bin/env python3
"""Compare qualified core/sketch gates, proving the selected expanded API work.

This adds a narrowly checked fixture projection to compare-matched.py. It does
not qualify unknown fixture changes, run canisters, or claim whole-fixture byte
identity when the supplemental operations API changed.
"""
import argparse
import base64
import gzip
import importlib.util
import json
import re
from pathlib import Path

BASE = Path(__file__).with_name('compare-matched.py')
SPEC = importlib.util.spec_from_file_location('matched', BASE)
m = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(m)
ORIGINAL_ARTIFACT = m.artifact
ARTIFACTS = {}
ARCHIVES = {}
HOST_ROOTS = {}
HOST_PROOFS = {}
RUN = '0623a34392e96cf0477aa581160af8cc7988075c051979abfe83dcee097ab5dc'
OLD_RUN = 'bdb056ddef71d38e740cef6da6dcceea7514e66f3def585d3ddf3529c2543323'
SKETCHES = 'ff553e93eb2ed17dabc82546a07559847709ee515da546e6648ed952ae7ba5cb'
COUNTER_PREFIX = '4b2c1814a58ff8eaf7444207521e287e9dcd0c9041c1063d60c95693aeeb9d61'
OPERATIONS_FILES = {
    '59be05a92602d42fa1f770a3a3389108ceecf886e3c1f3f87493c52781059b25',
    '45ab2758ccd62c453033a4b9b24c26fe159620548457933e886527c702feb5c5',
}
GROUPED_ARMS = '8eebec29634785eeb610ece8efbb9a49011f54c2d30ac671c4ff57336f762b46'
LIB_API_APPEND = '06eab0d94b3a07d7700ed719115cbf77764c4ada20e38c81e9c35ca457ffb222'
REPORT_APPEND = '8dca117b0f85748195527eea1c700b550b9872574c11736ac43822ef3920c28f'
METHODS = {
    'bloom_lookup', 'freeze', 'freeze_sketches', 'frequency_reset',
    'hll_estimate', 'hll_observe', 'hll_reset', 'layout', 'lookup', 'modify',
    'noop', 'replace', 'reuse_slot', 'scan', 'seed', 'seed_sketches',
    'sketch_edges', 'sketch_lookup', 'sketch_members', 'sketch_mutate',
    'sketch_status', 'snapshot',
}


def beneath(path, root):
    return path.startswith(root + '/')


def source_map(manifest, root):
    # An app root can itself contain the shared compiler/Cargo cache. Those are
    # independently pinned build inputs, not project files.
    external = [old for old, new in manifest['canonicalBuild']['debug']['path_remappings']
                if new != '/icrustmem']
    result = {}
    for entry in manifest['sources']:
        path = entry['path']
        assert Path(path).name != 'game_of_compute_and_memory.md'
        if beneath(path, root) and not any(path == prefix or beneath(path, prefix) for prefix in external):
            key = path[len(root) + 1:]
            assert key not in result or result[key] == entry['sha256']
            result[key] = entry['sha256']
    return result


def artifact(receipt, manifest_path=None):
    path = manifest_path or receipt['manifestPath']
    if path in ARTIFACTS:
        saved = ARTIFACTS[path]
        assert saved['manifestPin']['sha256'] == receipt['manifestSha256']
        assert saved['wasmPin']['sha256'] == receipt['wasmSha256']
        assert saved['interfacePin']['sha256'] == receipt['interfaceSha256']
        assert saved['features'] == receipt['features'] and saved['commit'] == receipt['commit']
        for key, pin in [('wasmPath', 'wasmPin'), ('interfacePath', 'interfacePin')]:
            if key in receipt:
                assert str(Path(receipt[key]).absolute()) == saved[pin]['path']
        return saved
    result = dict(ORIGINAL_ARTIFACT(receipt, manifest_path))
    manifest = m.load(path)
    app_root = str(Path(manifest['canonicalBuild']['manifest_path']).parent.parent.parent)
    tool_root = m.project_root(manifest)
    result.update(recordedRoot=app_root, projectInputHashes=source_map(manifest, app_root),
                  debugRemapProjectRoot=tool_root,
                  buildToolProjectInputHashes=source_map(manifest, tool_root) if tool_root != app_root else {})
    ARTIFACTS[path] = result
    return result


def fixture_bytes(artifact):
    path = artifact['manifestPin']['path']
    if path not in ARCHIVES:
        manifest = m.load(path)
        archive = json.loads(gzip.decompress(m.read(artifact['sourceArchivePin']['path'])))
        assert archive['format'] == 'cdk-rsx-exact-source-v1'
        wanted = artifact['recordedRoot'] + '/'
        files = {}
        for entry in archive['files']:
            assert Path(entry['path']).name != 'game_of_compute_and_memory.md'
            recorded_path = str(Path(archive['recorded_build_root']) / entry['path'])
            relative = recorded_path[len(wanted):] if recorded_path.startswith(wanted) else None
            if relative in artifact['projectInputHashes']:
                data = base64.b64decode(entry['contents_base64'], validate=True)
                assert len(data) == entry['bytes']
                assert m.hashlib.sha256(data).hexdigest() == entry['sha256']
                assert artifact['projectInputHashes'][relative] == entry['sha256']
                files[relative] = data
        assert 'bench/minima/src/tables/mod.rs' in files
        ARCHIVES[path] = files
    return ARCHIVES[path]


def qualified_run(data):
    sha = m.hashlib.sha256(data).hexdigest()
    assert sha in {RUN, OLD_RUN}, 'Unknown core host protocol'
    if sha == OLD_RUN:
        # Only the two approved host result fields differ. No calls, preparation,
        # assertions or timings change. This is an offline proof, not a runtime
        # compatibility path or a modification to a qualified input.
        for indent in (b'    ', b'        '):
            anchor = b'\n' + indent + b'bodyCounter0: stats(replies.map(item => item.body_instructions)),\n'
            assert data.count(anchor) == 1
            data = data.replace(anchor, anchor + indent + b'replies,\n', 1)
    assert m.hashlib.sha256(data).hexdigest() == RUN
    return data


def host_sources(provenance, artifact_root):
    records = [(record.get('path', name), record) for name, record in provenance.items()]
    roots = {path.removesuffix('/bench/minima/run.mjs') for path, _ in records
             if path.endswith('/bench/minima/run.mjs')}
    assert len(roots) == 1
    root, = roots
    raw, normalized, recorder, locations = {}, {}, [], []
    for path, record in records:
        assert beneath(path, root), path
        relative = path[len(root) + 1:]
        data = None
        for candidate in ARTIFACTS.values():
            archived = fixture_bytes(candidate).get(relative)
            if archived is not None and m.hashlib.sha256(archived).hexdigest() == record['sha256']:
                data = archived
                locations.append({'path': path, 'sha256': record['sha256'],
                                  'sourceArchiveSha256': candidate['sourceArchivePin']['sha256'],
                                  'sourceArchiveRecordedRoot': candidate['recordedRoot']})
                break
        if data is None:
            data = m.read(path)
            locations.append({'path': path, 'sha256': record['sha256'],
                              'exactCurrentFilePin': m.PINS[str(Path(path).absolute())]})
        assert len(data) == record['bytes'] and m.hashlib.sha256(data).hexdigest() == record['sha256']
        raw[relative] = normalized[relative] = record['sha256']
        if relative == 'bench/minima/run.mjs':
            qualified_run(data)
            normalized[relative] = RUN
            recorder.append({'rawSha256': record['sha256'], 'qualifiedRecordedReplySha256': RUN,
                             'mode': 'exact' if record['sha256'] == RUN else 'exact two-field saved-reply addition proved offline'})
        if relative == 'bench/minima/sketches.mjs':
            assert record['sha256'] == SKETCHES
    HOST_ROOTS[id(normalized)] = root
    HOST_PROOFS[(root, tuple(sorted(raw.items())))] = {
        'actualHostSourceRoot': root, 'compiledArtifactAppSourceRoot': artifact_root,
        'rawSourceHashes': raw, 'recorderProof': recorder, 'sourceLocations': locations,
        'scope': 'Host sourceReceipt can describe another frozen checkout. Installed app/library inputs are only those in the artifact manifests and source archives.'}
    return normalized


def expanded(value, types, visiting=()):
    if isinstance(value, list):
        return [expanded(item, types, visiting) for item in value]
    if not isinstance(value, dict):
        return value
    if value.get('k') == 'ref':
        name = value['name']
        assert name not in visiting, 'Unexpected recursive public schema'
        return expanded(types[name], types, (*visiting, name))
    return {key: expanded(item, types, visiting) for key, item in value.items()}


def selected_schema(artifact):
    interface = m.load(artifact['interfacePin']['path'])
    names = {method['name'] for method in interface['methods']}
    assert METHODS <= names
    selected = {'format': interface['format'], 'encoding': interface['encoding'],
                'constructor': expanded(interface['constructor'], interface['types']),
                'methods': sorted((expanded(method, interface['types']) for method in interface['methods']
                                   if method['name'] in METHODS), key=lambda method: method['name'])}
    return selected, len(names)


def erase_uncalled_grouped_arms(data):
    start = data.find(b'            (1, true) => {\n')
    if start == -1:
        return data, None
    end = data.index(b'            (2, true) => {\n', start)
    addition = data[start:end]
    assert m.hashlib.sha256(addition).hexdigest() == GROUPED_ARMS, 'Unreviewed excluded grouped-arm bytes'
    assert addition.count(b'=> {') == 2 and b'            (9, true) => {\n' in addition
    assert b'ids.sort_unstable();' in addition and b'prefix.prefix_many(' in addition
    return data[:start] + data[end:], m.hashlib.sha256(addition).hexdigest()


def historical_projection(files):
    result = dict(files)
    for name in ['bench/minima/src/tables/operations.rs', 'bench/minima/src/root/operations_tests.rs']:
        result.pop(name, None)
    name = 'bench/minima/src/tables/mod.rs'
    value, _ = erase_uncalled_grouped_arms(result[name])
    value = value.replace(b'mod operations;\n', b'')
    value = value.replace(b'operations::counter0()', b'cdk_rsx::api::performance_counter(0)')
    result[name] = value
    name = 'bench/minima/src/lib.rs'
    marker = b'\n#[cdk_rsx::update]\nfn seed_operations('
    if marker in result[name]:
        assert m.hashlib.sha256(result[name][result[name].index(marker):]).hexdigest() == LIB_API_APPEND
        result[name] = result[name].split(marker)[0]
    name = 'bench/minima/src/api.rs'
    marker = b'\n#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]\n#[serde(crate = "cdk_rsx::serde")]\npub struct OperationReport {'
    if marker in result[name]:
        assert m.hashlib.sha256(result[name][result[name].index(marker):]).hexdigest() == REPORT_APPEND
        result[name] = result[name].split(marker)[0]
    name = 'bench/minima/src/root/mod.rs'
    trailer = b'\n#[cfg(test)]\n#[path = "operations_tests.rs"]\nmod operations_tests;\n'
    if result[name].endswith(trailer):
        result[name] = result[name][:-len(trailer)]
    name = 'bench/minima/src/tables/memory/v1.rs'
    for line in [b'    MinimaHll::<u64,8>::CONTRACT,\n',
                 b'    cdk_rsx_collections_minima::CountMinSketch::<u64>::CONTRACT,\n',
                 b'    cdk_rsx_collections_minima::CuckooFilter::<u64>::CONTRACT,\n']:
        result[name] = result[name].replace(line, b'')
    return result


def compiled_inputs(files):
    return {name: data for name, data in files.items()
            if name.startswith('bench/minima/') and name.endswith(('.rs', '.toml', '.lock'))}


def fixture_proof(before, after, config):
    x, y = before['artifacts']['normal'], after['artifacts']['normal']
    a, na = selected_schema(x)
    b, nb = selected_schema(y)
    assert a == b, 'Selected public request/response schema or admission limits changed'
    fa, fb = compiled_inputs(fixture_bytes(x)), compiled_inputs(fixture_bytes(y))
    changes = m.source_changes({name: m.hashlib.sha256(data).hexdigest() for name, data in fa.items()},
                               {name: m.hashlib.sha256(data).hexdigest() for name, data in fb.items()})
    primary = config['fixtureClass'] == 'expanded-ops-control'
    if primary:
        pa, pb = dict(fa), dict(fb)
        pa.pop('bench/minima/src/tables/operations.rs', None)
        pb.pop('bench/minima/src/tables/operations.rs', None)
        for files in [pa, pb]:
            name = 'bench/minima/src/tables/mod.rs'
            files[name], _ = erase_uncalled_grouped_arms(files[name])
        assert pa == pb, 'Unknown change to selected expanded-control fixture'
        assert x['interfacePin']['sha256'] == y['interfacePin']['sha256']
    else:
        assert config['fixtureClass'] == 'historical-selected-endpoints'
        assert historical_projection(fa) == historical_projection(fb), 'Unknown historical fixture change'
    for side in [before, after]:
        for row in side['result']['rows']:
            if row['method'] == 'lookup' and row['grouped']:
                assert row['kind'] in [0, 2], 'A new grouped branch is part of this work'
        files = fixture_bytes(side['artifacts']['normal'])
        run = qualified_run(files['bench/minima/run.mjs'])
        sketches = files['bench/minima/sketches.mjs']
        assert m.hashlib.sha256(sketches).hexdigest() == SKETCHES
        assert set(re.findall(rb'\bactor\.(\w+)\s*\(', run + sketches)) == {name.encode() for name in METHODS}
        if 'bench/minima/src/tables/operations.rs' in files:
            operations = files['bench/minima/src/tables/operations.rs']
            assert m.hashlib.sha256(operations).hexdigest() in OPERATIONS_FILES, 'Unreviewed supplemental operations source'
            counter = operations.split(b'impl View', 1)[0]
            assert m.hashlib.sha256(counter).hexdigest() == COUNTER_PREFIX, 'Measured counter prefix changed'
    return {'mode': 'exact selected endpoint schemas, pinned identical host work, and checked fixture projection',
            'comparisonClass': config['fixtureClass'], 'wholeCompiledFixtureBytesEqual': not changes,
            'selectedMethods': sorted(METHODS), 'selectedSchemaSha256': m.digest(a),
            'completeOperationsCounterPrefixSha256': COUNTER_PREFIX,
            'reviewedSupplementalOperationsSourceHashes': sorted(OPERATIONS_FILES),
            'excludedGroupedArmBytesSha256': GROUPED_ARMS,
            'wholeInterfaceBytesEqual': x['interfacePin']['sha256'] == y['interfacePin']['sha256'],
            'actorMethodCounts': {'before': na, 'after': nb}, 'compiledFixtureChanges': changes,
            'excludedNewGroupedLookupKinds': [1, 9], 'measuredGroupedLookupKinds': [0, 2],
            'normalization': 'Only uncalled grouped SlotArena/Prefix branches and supplemental operations owner/API/tests/contracts are projected away; native-only Counter0 support is the direct IC counter under Wasm. Exact changes and full artifacts remain pinned.',
            'scope': 'Existing core/sketch methods, population, data, counts, preparation, starts, oracle assertions and saved business replies. Supplemental APIs and their sorting/preparation require separate equivalent-work lanes. Historical fixture expansion is explicit; no whole-fixture or library-only attribution claim.'}


def shared_sdk_proof(x, y):
    shared = lambda name: name.startswith('ver1/crates/') and not name.startswith((
        'ver1/crates/cdk-rsx-engine-minima/', 'ver1/crates/cdk-rsx-collections-minima/')) and name.endswith(('.rs', '.toml', '.lock'))
    catalogs = []
    for artifact in [x, y]:
        catalog = {}
        for sources in [artifact['buildToolProjectInputHashes'], artifact['projectInputHashes']]:
            for name, sha in sources.items():
                if shared(name):
                    assert name not in catalog or catalog[name] == sha, 'Tool/app shared SDK conflict: ' + name
                    catalog[name] = sha
        catalogs.append(catalog)
    assert catalogs[0] == catalogs[1], 'Shared SDK Rust/Cargo inputs changed'
    return {'sharedSdkRustCargoUnchanged': True, 'sourceCount': len(catalogs[0]),
            'sharedSdkSourceHashesSha256': m.digest(catalogs[0])}


def compare_lane(config):
    adapter = config['adapter']
    assert adapter in {'core', 'sketches'}
    before, after = (m.load_side(config[side], adapter) for side in ['before', 'after'])
    assert before['session'] == after['session'], 'PIC/runtime limits changed'
    for feature in ['normal', 'reject']:
        assert before['artifacts'][feature]['canonicalSignature'] == after['artifacts'][feature]['canonicalSignature'], 'Compiler/build flags changed'
    x, y = before['artifacts']['normal'], after['artifacts']['normal']
    proof = fixture_proof(before, after, config)
    proof.update(shared_sdk_proof(x, y))
    protocols = [dict(side['protocol']) for side in [before, after]]
    hosts = [protocol.pop('hostSources') for protocol in protocols]
    assert protocols[0] == protocols[1], 'Host inputs/work/setup changed'
    host_changes = m.source_changes(*hosts)
    assert all(not item['path'].endswith(('.mjs', '.json')) for item in host_changes), 'Host executable protocol changed'
    for side, host in zip([before, after], hosts):
        raw_provenance = side['result']['provenance']
        root = HOST_ROOTS[id(host)]
        raw = {record.get('path', name)[len(root) + 1:]: record['sha256'] for name, record in raw_provenance.items()}
        side['hostProvenanceProof'] = HOST_PROOFS[(root, tuple(sorted(raw.items())))]
    left = {row['label']: row for row in before['result']['rows']}
    right = {row['label']: row for row in after['result']['rows']}
    assert len(left) == len(before['result']['rows']) == len(right) == len(after['result']['rows'])
    assert set(left) == set(right)
    pins = {'population': protocols[0]['population'], 'protocolSha256': m.digest(protocols[0]),
            'fixtureProofSha256': m.digest(proof)}
    for label, side in [('before', before), ('after', after)]:
        art = side['artifacts']['normal']
        pins[label] = {'resultSha256': side['resultPin']['sha256'], 'wasmSha256': art['wasmPin']['sha256'],
                       'manifestSha256': art['manifestPin']['sha256'], 'sourceArchiveSha256': art['sourceArchivePin']['sha256'],
                       'projectInputsSha256': m.digest(art['projectInputHashes'])}
    rows = []
    for label, a in left.items():
        b = right[label]
        semantic = m.business_row(adapter, a)
        assert semantic == m.business_row(adapter, b), 'Business/work/reply mismatch: ' + label
        rows.append({'lane': config['name'], 'adapter': adapter, 'label': label, 'family': m.family(adapter, a),
                     'pins': pins, 'match': 'same-function-same-work',
                     'work': {key: value for key, value in semantic.items() if key not in {'replies', 'firstReply'}},
                     'businessRepliesEqual': True, 'savedReplyCount': len(a.get('replies', [])),
                     'businessReplySha256': m.digest(semantic.get('replies', [])),
                     'metrics': {name: m.delta(m.metric(a, name), m.metric(b, name)) for name in m.METRICS},
                     'beforeTracePath': a['tracePath'], 'afterTracePath': b['tracePath']})
    strip = lambda side: {key: value for key, value in side.items() if key != 'result'}
    return {'name': config['name'], 'adapter': adapter, 'status': 'PASS',
            'before': strip(before), 'after': strip(after), 'fixtureProof': proof,
            'projectSourceChanges': m.source_changes(x['projectInputHashes'], y['projectInputHashes']),
            'hostSourceChanges': host_changes, 'excludedReplyFields': sorted(m.BODY_FIELDS[adapter]),
            'rows': rows, 'missingBefore': [], 'missingAfter': []}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    m.artifact, m.host_sources = artifact, host_sources
    config = m.load(args.config)
    m.pinned(Path(__file__).absolute())
    m.pinned(BASE.absolute())
    for lane in config['lanes']:
        for side in ['before', 'after']:
            # An unchanged control Wasm may be operated by a different frozen
            # checkout containing the qualified host recorder. Preserve that
            # checkout's archive as a host source, never as the compiled app.
            if lane[side].get('hostArtifactReceipts'):
                saved = m.load(lane[side]['hostArtifactReceipts'])
                for receipt in saved.values():
                    artifact(receipt)
    report = {'format': 'minima-matched-selected-endpoints-v2', 'status': 'PASS',
              'scope': config['scope'], 'lanes': [compare_lane(lane) for lane in config['lanes']],
              'limitations': ['Only13 core/sketch collection families and saved functions are measured in these lanes; the other13 families use separately qualified paper evidence.',
                              'Supplemental operations, builders and new bulk APIs are separate equivalent-work lanes, including preparation/sorting.',
                              'Selected public schemas and logical work match exactly. Historical whole actor interfaces/fixture bytes differ as explicitly proved and pinned.',
                              'Full endpoint costs include charged pages. Counter0 remains diagnostic; no no-op subtraction or cross-population averaging.',
                              'Independent raw/reply auditors validate every saved execution. Lifecycle assertions ran in their pinned runners; only retained snapshots replay offline.']}
    m.publish(report, args.out.absolute())
    proof = {'status': 'PASS', 'comparisonSha256': m.pinned(args.out / 'comparison.json')['sha256'],
             'lanes': [{key: lane[key] for key in ['name', 'fixtureProof', 'hostSourceChanges', 'projectSourceChanges']}
                       for lane in report['lanes']]}
    (args.out / 'matching-proof.json').write_text(json.dumps(proof, indent=2) + '\n')
    print(json.dumps({'status': 'PASS', 'output': str(args.out.absolute()), **report['summary']}))


if __name__ == '__main__':
    main()
