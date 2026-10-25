from pathlib import Path
import hashlib, json, subprocess

R = Path('/srv/shared/code/icrustmem')
B = R / 'rrt/tmp/perf-round8/combined-candid-wire-admission'
T = B.parent / 'worktrees/combined-candid-wire-admission'
H = B.parent / 'worktrees/takt-wire-lifecycle-depth'
S = '5c5ca0b725e6d7a733cecfcb914f40a1fdd11a3f'
HS = '4545c53cd226bbceb42a3e96fdfef8fe7c91bb80'
sha = lambda b: hashlib.sha256(b).hexdigest()
def pin(p):
    p = Path(p); v = p.read_bytes()
    return dict(path=str(p), bytes=len(v), sha256=sha(v))
def sources(tree, commit, files):
    raw = subprocess.check_output(['git', 'cat-file', '--batch'], cwd=tree, input=''.join(commit+':'+p+'\n' for p in files).encode())
    pos = 0
    for p, h in files.items():
        e = raw.index(b'\n', pos); n = int(raw[pos:e].split()[2]); v = raw[e+1:e+1+n]; pos = e+n+2
        assert sha(v) == h and (tree/p).read_bytes() == v, p
    assert pos == len(raw)
    return len(files)

freeze = json.loads((B/'source-freeze.json').read_text())
assert freeze['source_head'] == S
assert sources(T, S, freeze['source_hashes']) == 1261
C = B/'codec-lifecycle'
cr = json.loads((C/'receipt.json').read_text()); cx = json.loads((C/'codec-report.json').read_text())
ci = json.loads((C/'inputs.json').read_text())
assert cr['source'] == S and cr['source_unchanged'] and cr['owner_frozen_unchanged']
assert sources(T, S, ci) == 537
assert pin(C/'codec-report.json')['sha256'] == cr['report_sha256']
assert pin(C/'codec-runner')['sha256'] == cr['runner_sha256']
artifactdir = C/'artifacts/ic-apps'
manifest = (artifactdir/'source-before-build.sha256').read_bytes()
assert manifest == (artifactdir/'source-after-build.sha256').read_bytes()
assert sha(manifest) == cx['source_manifest_sha256']
assert cx['provenance_checked_before_execution_and_report']
for line in manifest.decode().splitlines():
    h,p = line.split(); assert pin(T/'ver1'/p)['sha256'] == h
artifacts = []
for line in cx['artifact_sha256'].splitlines():
    h,p = line.split(); p = C/'artifacts'/p.removeprefix('target/')
    assert pin(p)['sha256'] == h; artifacts.append(pin(p))
cc = cx['codec_allocation']
assert cc['v1_sha256'] != cc['v2_sha256']
assert cc['decoded_argument_bytes'] == 4096 and cc['large_fallback_argument_bytes'] == 65536
assert all(v for k,v in cc.items() if isinstance(v,bool) and k != 'query_after_pressure_compact_origin')
assert cc['query_after_pressure_compact_origin'] is False
assert any(cc['escaped_pin_origins_compact']) and not all(cc['escaped_pin_origins_compact'])
for name,p in [('codec_probe.rs','ver1/tests/apps/src/codec_probe.rs'),('async_probe.rs','ver1/tests/apps/src/async_probe.rs'),('main.rs','ver1/tests/apps/src/main.rs')]:
    assert pin(T/p)['sha256'] == cx['harness_sha256'][name]

D = B/'lifecycle-host-depth3'
dr = json.loads((D/'receipt.json').read_text()); dx = json.loads((D/'results.json').read_text())
before = json.loads((D/'source-before.json').read_text()); after = json.loads((D/'source-after.json').read_text())
assert before == after and len(before) == 1051 and dr['source_unchanged']
sources(H, HS, before)
assert dr['host_source'] == HS and dr['canister_source'] == S and dr['status'] == 'pass'
assert all(c['returncode'] == 0 for c in dr['commands'])
assert pin(D/'rrt-takt-ic')['sha256'] == dr['runner_sha256'] == dx['runner_sha256']
assert pin(D/'results.json')['sha256'] == dr['results_sha256']
assert pin(H/'rrt/tests/takt-ic/src/main.rs')['sha256'] == dr['host_fixture_sha256']
assert dx['server_sha256'] == '69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
assert dx['source_sha256'] == pin(B/'source-freeze.json')['sha256']
changed = subprocess.check_output(['git','diff','--name-only',S,HS],cwd=H,text=True).splitlines()
assert changed == ['rrt/tests/takt-ic/src/main.rs']
build = json.loads((B/'lifecycle/takt/build-receipt.json').read_text())
assert build['source'] == S and build['source_unchanged_during_build'] and build['canonical_marker_files_verified'] == 24
assert build['artifacts'] == dr['artifacts']
assert pin(B/'lifecycle/takt/build-receipt.json')['sha256'] == dx['build_receipt_sha256']
for a in build['artifacts']:
    p=Path(a['path'])
    assert pin(p)['sha256'] == a['sha256'] and p.stat().st_size == a['bytes']
    assert pin(p.with_suffix('.did'))['sha256'] == a['did_sha256']
checks={k:v for k,v in dx.items() if isinstance(v,bool)}
assert len(checks) == 16 and all(checks.values())
assert 'SchemaMismatch' in dx['contract_error'] and 'unresolved external effect pins definition' in dx['pin_error']

result = dict(status='PASS independent current combined runtime codec and Takt actual IC proof',reviewer='perf_ic',runtime=S,
    audit=pin(Path(__file__)),ownerFrozenSourceCount=1261,ownerFrozenCurrentAndGitMatch=True,
    codec=dict(receipt=pin(C/'receipt.json'),report=pin(C/'codec-report.json'),inputs=pin(C/'inputs.json'),sources537CurrentGitMatch=True,canonicalSourceManifestBeforeAfterCount=479,runner=pin(C/'codec-runner'),artifacts=artifacts,v1=cc['v1_sha256'],v2=cc['v2_sha256'],checks=cc),
    takt=dict(receipt=pin(D/'receipt.json'),report=pin(D/'results.json'),host=HS,hostCurrentGitBeforeAfterCount=1051,onlyHostChange='Expected u64 encoder allowance depth2 to depth3 plus comment; unchanged actual canister bounds/artifacts.',runner=pin(D/'rrt-takt-ic'),buildReceipt=pin(B/'lifecycle/takt/build-receipt.json'),artifacts=dr['artifacts'],checks=checks,canonicalMarkerCount=24),
    scope=['No new execution by independent reviewer. Frozen5c5 canister bytes unchanged; initial Takt host failure while encoding expected u64 with impossible depth2 was preserved; corrected host4545 only adjusts fixture allowance to upstream minimum3.',
    'Actual Takt16 checks cover native data width migration/history/namespace/typed-root KEEP, absolute wait/recovery, same-version definition graph rejection, failed schema upgrade leaving old program operable, unresolved address pinning, exact request/address across ReadOnly timeout+KEEP and late settle, early handler reply retains physical slot, sibling callback trap and no-reply result.',
    'Actual codec proof covers generated4KiB decoded argument held across await while interleaved queries, active-codec trap,12escaped pins/compact exhaustion,late trap and64KiB general fallback execute; resizing/drop preserve bytes. KEEP occurs after the suspended operation completes, resets transient allocator/pins and preserves retained root, then verifies a new post-KEEP async call. No active Rust future persisted across code upgrade claim.',
    'Focused lifecycle proof, not a complete SDK/API matrix. It establishes no region-format lifecycle or heap-only HRRT KEEP persistence. Combined heavy16 performance selection remains separate from correctness proof.'])
p = B/'lifecycle-independent-review.json'
p.write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(dict(status=result['status'],frozen=1261,codecSources=len(ci),hostSources=len(before),taktChecks=len(checks),receipt=pin(p)),indent=2))
