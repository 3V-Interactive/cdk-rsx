from pathlib import Path
import ast
import hashlib
import json
import re

base = Path(__file__).resolve().parent
root = base / 'phase4-source'
patches = []

def save(path, text):
    target = root / path
    before = target.read_bytes() if target.exists() else b''
    target.write_text(text)
    patches.append({'path': path, 'before': hashlib.sha256(before).hexdigest(), 'after': hashlib.sha256(target.read_bytes()).hexdigest()})

def edit(path, change):
    before = (root / path).read_text()
    after = change(before)
    assert before != after, path
    save(path, after)

def replace(text, before, after, count=1):
    assert text.count(before) == count, (before, text.count(before), count)
    return text.replace(before, after)

# Reuse the already qualified stack, deferred mask and query suspension module
# verbatim. Only the chosen callsites differ from the historical detail build.
profile = base / 'source/ver1/crates/cdk-rsx-store/src/instruction_profile.rs'
save('ver1/crates/cdk-rsx-store/src/instruction_profile.rs', profile.read_text())
edit('ver1/crates/cdk-rsx-store/src/lib.rs', lambda s: s + '\n#[doc(hidden)]\npub mod instruction_profile;\n')
edit('ver1/crates/cdk-rsx-store/Cargo.toml', lambda s: replace(replace(s, '[dependencies]\n', '[dependencies]\ncdk-rsx-sys = { path = "../cdk-rsx-sys", optional = true }\n'), '[features]\n', '[features]\ninstruction-profile = ["dep:cdk-rsx-sys"]\n'))

# Reuse the historical selector implementation, not a new probe/accounting engine.
tree = ast.parse((base / 'takt-store/apply.py').read_text())
nodes = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name in {'guard', 'functions'}]
scope = {'re': re}
exec(compile(ast.Module(body=nodes, type_ignores=[]), '<qualified-profile-selectors>', 'exec'), scope)
functions = scope['functions']
selectors = []
def hooks(path, rows, prefix='crate'):
    def apply(text):
        for name, phase, expected, maximum in rows:
            text = functions(text, name, phase, expected=expected, maximum=maximum, prefix=prefix)
            selectors.append({'path':path,'function':name,'phase':phase,'expected':expected,'maximum':maximum})
        return text
    edit(path, apply)

store = 'ver1/crates/cdk-rsx-store/src/'
hooks(store+'binding.rs', [('get','ModuleGet',1,None),('project','ModuleProjection',1,None),('project_layout','ModuleProjection',1,None)])
hooks(store+'retained/cell.rs', [(n,p,1,1) for n,p in [('new','NativeCellNew'),('get','NativeCellGet'),('set','NativeCellSet')]])
hooks(store+'retained.rs', [(n,'ReferenceCollect',1,None) for n in ['replace','add','remove']] + [('apply','ReferenceApply',1,None)])
hooks(store+'storage.rs', [(n,p,c,None) for n,p,c in [('create_resource','ResourceCreate',1),('meta','MetadataRead',2),('descriptor_field','MetadataRead',2),('update_meta','MetadataWrite',1),('allocate_initialized','Allocation',1),('alloc_raw','Allocation',1),('reclaim_units','Reclamation',1),('finalize_disposals','DisposalFinalize',1),('retain','OwnershipRetain',1),('release','OwnershipRelease',1)]])
hooks(store+'storage/pool.rs', [('allocate_private','Allocation',1,None)])
hooks(store+'storage/placement.rs', [('allocate_in','Allocation',1,None)])
for filename, readphase, writephase in [('map.rs','NativeMapRead','NativeMapWrite'),('deque.rs','NativeQueueRead','NativeQueueWrite'),('vec.rs','NativeVectorRead','NativeVectorWrite')]:
    hooks('ver1/crates/cdk-rsx-collections/src/retained/'+filename, [('with_reader',readphase,1,1),('with_writer',writephase,1,1)], prefix='cdk_rsx_store')

# Queries suspend BEFORE generated argument decoding. This is the previously
# qualified context hook; no span or callback frame is allowed across await.
edit('ver1/crates/cdk-rsx-executor/Cargo.toml', lambda s: s+'\n[dependencies.cdk-rsx-store]\npath="../cdk-rsx-store"\n')
query_anchor = '    let _query_guard = QueryExecutionGuard(QUERY_EXECUTION.replace(QUERY_EXECUTION.get() || query));'
edit('ver1/crates/cdk-rsx-executor/src/machinery.rs', lambda s: replace(s, query_anchor, query_anchor+'\n    let _instruction_profile_query = QUERY_EXECUTION.get().then(cdk_rsx_store::instruction_profile::suspend);'))
edit('rrt/crates/cdk-rsx-reactor/Cargo.toml', lambda s: replace(s, 'instruction-profile = []', 'instruction-profile = ["cdk-rsx-store/instruction-profile"]'))

def reactor_profile(s):
    s=replace(s,'    pub phases: Vec<(Phase, Counter)>,','    pub phases: Vec<(Phase, Counter)>,\n    pub detail: DetailSnapshot,')
    historical=(base/'source/rrt/crates/cdk-rsx-reactor/src/profile.rs').read_text()
    start=historical.index('#[derive(Clone, Debug, CandidType, serde::Deserialize)]\npub struct DetailCounter')
    end=historical.index('#[cfg(feature = "instruction-profile")]\nmod enabled',start)
    declarations=historical[start:end]
    s=replace(s,'#[cfg(feature = "instruction-profile")]\nmod enabled',declarations+'#[cfg(feature = "instruction-profile")]\nmod enabled')
    s=replace(s,'            enabled: true,\n            operations:','            enabled: true,\n            detail: detail_snapshot(),\n            operations:')
    s=replace(s,'            enabled: false,\n            operations:','            enabled: false,\n            detail: detail_snapshot(),\n            operations:')
    s=replace(s,'        {\n            let entered = enabled::clock();','        {\n            if !cdk_rsx_store::instruction_profile::collecting() { return f(); }\n            let entered = enabled::clock();')
    s=replace(s,'    {\n        let mut scope = Scope {','    {\n        if !cdk_rsx_store::instruction_profile::collecting() {\n            return f(&mut Scope { operation, last: 0 });\n        }\n        let mut scope = Scope {')
    return s
edit('rrt/crates/cdk-rsx-reactor/src/profile.rs', reactor_profile)
edit('rrt/bench/fourcans/src/lib.rs', lambda s:s+'''
#[cfg(feature="instruction-profile")]
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn instruction_profile_set_mask(mask:u64) { cdk_rsx_store::instruction_profile::set_mask(mask); }
#[cfg(feature="instruction-profile")]
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn instruction_profile_calibrate(iterations:u32) {
 assert!(iterations<=10000);
 for _ in 0..iterations { let _probe=cdk_rsx_store::instruction_profile::span(cdk_rsx_store::instruction_profile::Phase::EmptyProbe); }
}
''')
receipt={'baselineRevision':'e44b8efd0db109258149be613454cd68f2e127ad','scope':'Diagnostic-only source changes; coarse selected synchronous probes using byte-identical qualified profiler/mask/query suspension machinery. Fresh canonical diagnostic DID required. No runtime candidate optimizations.','reusedProfilerSha256':hashlib.sha256(profile.read_bytes()).hexdigest(),'selectors':selectors,'patches':patches,'profileCategoryNote':'MetadataRead includes descriptor_field and public meta; ReferenceCollect includes replace/add/remove with nesting; units omitted in this coarse pass. No disabled callsite hooks for SDK wire/Takt internals.'}
(base/'phase4-patch-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps({'patchFiles':len(patches),'selectors':len(selectors),'profilerSha256':receipt['reusedProfilerSha256']},indent=2))
