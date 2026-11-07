#!/usr/bin/env python3
"""Whole-byte owning Minima publication seam, with explicit source specialization."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, re, subprocess, sys, tomllib, uuid
import creusot, creusot_report, kani_obligations, minima_publication, provider_resource, run_receipt, stable_authority

ROOT = creusot.ROOT
PROOFS = ROOT / 'verification/proofs/minima-bytes'
MANIFEST = Path(__file__).with_suffix('.toml')
PRODUCT = minima_publication.minima_owner.PRODUCT
LIB = minima_publication.minima_owner.LIB
EXPECTED = {
    'checked/impl_Image/write_checked/proof.json': 'vc_write_checked',
    'checked/impl_Shared_Image/clear_checked/proof.json': 'vc_clear_checked',
    'publication/impl_Shared_Image/reused_linear_checked/proof.json': 'vc_reused_linear_checked',
    **{f'publication/{name}/proof.json': 'vc_' + name for name in (
        'dirty_owner_rejoin', 'rejected_write_rejoins_unchanged', 'nonuniform_copy_origin')},
    'zero/zero_node/proof.json': 'vc_zero_node',
}
ORIGINALS = {
    'impl_Clone_for_Slot/clone.coma': frozenset(('vc_clone_Slot',)),
    'impl_Clone_for_Page/clone.coma': frozenset(('vc_clone_Page',)),
    'impl_Memory_for_Image/write.coma': frozenset(('vc_copy_from_slice_u8', 'vc_index_mut_slice_u8', 'vc_len_u8', 'vc_write_Image')),
    'impl_Shared_Image/clear.coma': frozenset(('vc_clear', 'vc_elim_Some', 'vc_into_iter_Range_u64', 'vc_next_Range_u64', 'vc_unwrap_unit', 'vc_write_Image', 'vc_zero_node')),
    'impl_Shared_Image/reused_linear_source.coma': frozenset(('vc_clear', 'vc_index_mut_Vec_Slot_Global', 'vc_push_Page', 'vc_reused_linear_source')),
}
CONTROLS = {
    'neighbor': ('publication.rs', 'assert!(bytes[index] == 0xa5u8);',
                 'assert!(bytes[index] == 0u8);', 'publication/dirty_owner_rejoin/proof.json'),
    'origin': ('publication.rs', 'assert!(bytes[4] == 71u8);',
               'assert!(bytes[4] == 13u8);', 'publication/nonuniform_copy_origin/proof.json'),
    'erasure': ('checked.rs', 'self.bytes[start..start + input.len()].copy_from_slice(input);',
                'self.bytes[start..start + input.len() - 1].copy_from_slice(input);', None),
}
SCOPE = ('native64 little-endian; one exclusive initialized full byte slice; checked lawful Image::write '
         'uses the pinned standard copy_from_slice law; full production 4096-byte nodes/65536-byte pages; '
         'source-specialized clear replaces local static ZERO by a proved zero_node constructor, '
         'specializes M to Image and success-proven aborting unwrap_or_else to unwrap; '
         'same owner through all16 writes and a single source-selected reused-page linear publication; '
         'actual full-width Slot/Page metadata and actual Vec destination push; supplied two-row/free1/one-neighbor state; '
         'Nyxus allocator parameter represented by Global; no whole generic claim_pages, retained Rc/RefCell/Nyxus '
         'origin, stable-System-API, arbitrary histories or IC rollback theorem; '
         'fresh actual generic protocol checks and complete-SDK native witnesses are separate complements')


def normalized(source): return kani_obligations.normalized(source)


def stripped_body(source, name):
    body = creusot.function_body(source, name)
    body = body.replace('        let before = snapshot!(memory.bytes);\n', '')
    items = kani_obligations.tokens(body); output = []; index = 0
    while index < len(items):
        if items[index].text == '#' and index + 1 < len(items) and items[index + 1].text == '[':
            index = kani_obligations.closing(items, index + 1) + 1
        else:
            output.append(items[index].text); index += 1
    return tuple(output)


def source_parts():
    source, library = PRODUCT.read_text(), LIB.read_text()
    shared = provider_resource.complete_item(source, 'impl<M: Memory> Shared<M>')
    clear = provider_resource.complete_item(shared, 'fn clear(')
    claim = provider_resource.complete_item(shared, 'fn claim_pages(')
    anchor = 'let page = if *free_head != 0 {'
    creusot.require(claim.count(anchor) == 1, 'Reused branch anchor changed')
    opening = claim.index('{', claim.index(anchor)); depth = 1; end = opening + 1
    while depth:
        depth += (claim[end] == '{') - (claim[end] == '}'); end += 1
    reused = claim[opening + 1:end - 1]
    creusot.require(claim[end:end + 7] == ' else {', 'Reused branch boundary changed')
    push = provider_resource.complete_item(provider_resource.complete_item(source, 'impl PageSink for RetainedVec<Page>'), 'fn push_page(')
    creusot.require(normalized(creusot.function_body(push, 'push_page')) == normalized('{ self.push(page); }'), 'Linear destination body changed')
    constants = []
    for text, names in ((source, ('LIVE',)), (library, ('NODE_BYTES', 'BLOCK_BYTES', 'NODES_PER_BLOCK'))):
        for name in names:
            lines = [line for line in text.splitlines() if line.startswith(('const ' + name + ':', 'pub const ' + name + ':'))]
            creusot.require(len(lines) == 1, 'Minima byte geometry constant changed: ' + name)
            constants.append(lines[0])
    static = 'static ZERO: [u8; NODE_BYTES] = [0; NODE_BYTES];'
    unwrap = '.unwrap_or_else(|error| memory.abort(error))'
    creusot.require(clear.count(static) == clear.count(unwrap) == 1, 'Clear specialization anchors changed')
    lowered = clear.replace('memory: &mut M', "memory: &mut Image<'_>")
    lowered = lowered.replace(static, 'let ZERO: [u8; NODE_BYTES] = proofs::zero::zero_node();').replace(unwrap, '.unwrap()')
    seam = ("fn reused_linear_source(slots: &mut RetainedVec<Slot>, free_head: &mut u64, "
            "memory: &mut Image<'_>, destination: &mut RetainedVec<Page>) {\n"
            'let page = {\n' + reused + '\n};\ndestination.push(page);\n}')
    declarations = [minima_publication.minima_owner.declaration(source, name) for name in ('struct Slot {', 'struct Page {')]
    fragments = {'clear': clear, 'claim_pages': claim, 'reused': reused, 'linear_push': push,
                 'lowered_clear': lowered, 'linear_seam': seam, **{f'constant{n}': v for n, v in enumerate(constants)}}
    return constants, declarations, lowered, seam, fragments


def audit_source(manifest=None):
    manifest = tomllib.loads(MANIFEST.read_text()) if manifest is None else manifest
    _, _, lowered, seam, fragments = source_parts()
    for relative, digest in manifest['files'].items():
        path = PROOFS / relative
        creusot.require(run_receipt.regular(path) and creusot.sha(path) == digest, 'Minima byte authored input changed: ' + relative)
    for path in sorted((PROOFS / 'creusot').glob('*.rs')):
        text = path.read_text()
        creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|assume|ignore|external_body)\b|\b(?:assume|admit|conjure|extern_spec)\s*!?\s*\(', text), 'Minima byte proof introduces an unchecked assumption')
    memory = (PROOFS / 'creusot/memory.rs').read_text(); checked = (PROOFS / 'creusot/checked.rs').read_text()
    publication = (PROOFS / 'creusot/publication.rs').read_text()
    creusot.require(creusot.function_body(memory, 'write') == creusot.function_body(checked, 'write_checked'), 'Owning write shadow changed')
    body = stripped_body(checked, 'clear_checked')
    body = tuple('write' if token == 'write_checked' else token for token in body)
    lower_body = creusot.function_body(lowered, 'clear').replace('proofs::zero::zero_node()', 'zero_node()')
    creusot.require(body == normalized(lower_body), 'Clear source specialization changed')
    body = stripped_body(publication, 'reused_linear_checked')
    body = tuple('clear' if token == 'clear_checked' else token for token in body)
    creusot.require(body == normalized(creusot.function_body(seam, 'reused_linear_source')), 'Reused publication source seam changed')
    creusot.require(normalized(creusot.function_body((PROOFS / 'creusot/zero.rs').read_text(), 'zero_node')) == normalized('{ [0; NODE_BYTES] }'), 'Zero constructor changed')
    # Original-derived methods supply erasure targets only. No checked client may call them.
    for path in (PROOFS / 'creusot').glob('*.rs'):
        if path.name == 'memory.rs': continue
        ordinary = re.sub(r'#\[erasure\([^\n]*\)\]', '', path.read_text())
        creusot.require(not ({'write', 'clear', 'reused_linear_source'} & set(normalized(ordinary))), 'Unchecked original source used as proof callee')
    declared = {path.name + '::' + match for path in (PROOFS / 'creusot').glob('*.rs') if path.name != 'memory.rs'
                for match in re.findall(r'\bfn\s+(\w+)\s*\(', path.read_text())}
    creusot.require(set(manifest['authored']) == declared, 'Incomplete authored function inventory')
    for name, expected in manifest['authored'].items():
        relative, function = name.split('::')
        found = kani_obligations.source_obligations(PROOFS / 'creusot' / relative, function)
        creusot.require([item.description for item in found] == [normalized('assertion failed: ' + text) for text in expected], 'Authored assertion inventory changed: ' + name)
    creusot.require(manifest['proofs'] == EXPECTED and {k: frozenset(v) for k, v in manifest['originals'].items()} == ORIGINALS, 'Independent complete Coma scope changed')
    return fragments


def sources(control=None):
    audit_source()
    constants, declarations, clear, seam, fragments = source_parts()
    prefix = ('#![feature(allocator_api)]\n#![allow(dead_code,non_snake_case,unused_imports)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\ncompile_error!("Minima byte suite requires native64 little-endian");\n'
        'use creusot_std::prelude::*;\nuse core::clone::Clone;\nuse std::alloc::Global as Nyxus;\n'
        'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;\n')
    prefix += '\n'.join('#[trusted] #[constant(eval)]\n' + text for text in constants)
    prefix += '\nunsafe trait Memory { fn write(&mut self, offset: u64, input: &[u8]) -> Result<(), ()>; }\n'
    prefix += 'struct Shared<M>(core::marker::PhantomData<M>);\n' + '\n'.join(declarations)
    prefix += "\nimpl Shared<Image<'_>> {\n" + clear + '\n' + seam + '\n}\n'
    prefix += 'include!("memory.rs");\nmod proofs;\n'
    files = {'src/lib.rs': prefix.encode(), 'src/memory.rs': (PROOFS / 'creusot/memory.rs').read_bytes(),
             'src/proofs.rs': b'use super::*;\nmod checked;\nmod publication;\npub(crate) mod zero;\nuse zero::zero_node;\n'}
    for name in ('checked.rs', 'publication.rs', 'zero.rs'):
        text = (PROOFS / 'creusot' / name).read_text()
        if control in CONTROLS and name == CONTROLS[control][0]:
            _, old, new, _ = CONTROLS[control]
            creusot.require(text.count(old) == 1, 'Minima byte control anchor changed'); text = text.replace(old, new)
        files['src/proofs/' + name] = text.encode()
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'): files[name] = (PROOFS / 'creusot' / name).read_bytes()
    return files, fragments


def stage(output, control=None):
    files, fragments = sources(control)
    for name, data in files.items():
        path = output / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(data)
    return {name: creusot.sha(output / name) for name in files}, fragments


def verify_stage(output, control=None):
    files, _ = sources(control)
    creusot.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data for name, data in files.items()), 'Minima byte exact staged source changed')


def inputs():
    return list(dict.fromkeys([PRODUCT, LIB, Path(__file__), MANIFEST, Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'),
        Path(creusot.__file__).with_suffix('.nix'), Path(creusot_report.__file__), Path(kani_obligations.__file__),
        Path(provider_resource.__file__), Path(minima_publication.__file__), Path(minima_publication.minima_owner.__file__),
        Path(run_receipt.__file__), Path(stable_authority.__file__), Path(__file__).with_name('test_minima_bytes.py'),
        ROOT / 'verification/docs/workstreams/minima-bytes-batch10.md', *minima_publication.inputs(), *creusot.FRONTEND_PATCHES,
        *[path for path in PROOFS.rglob('*') if path.is_file()]]))


def output_dir(label):
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = creusot.TEMP / ('minima-bytes-' + stamp + '-' + label + '-' + uuid.uuid4().hex[:8]); output.mkdir(); return output


def library_identity(manifest):
    path = creusot.TOOL / 'share/creusot-std/src/std/slice.rs'
    creusot.require(path.is_file() and creusot.sha(path) == manifest['library']['slice_sha256'], 'Pinned standard byte-copy contract changed')
    declaration = ('#[check(ghost)]\n        #[requires(self@.len() == src@.len())]\n'
        '        #[ensures((^self)@ == src@)]\n        fn copy_from_slice(&mut self, src: &[T]) where T: Copy;')
    creusot.require(path.read_text().count(declaration) == 1, 'Unreviewed standard byte-copy declaration')
    return {'path': str(path.resolve()), 'sha256': creusot.sha(path), 'declaration_sha256': hashlib.sha256(declaration.encode()).hexdigest()}


def validate_reports(root, inventory, control, code, log):
    negative = CONTROLS[control][3] if control in ('neighbor', 'origin') else None
    if negative:
        creusot.require_logical_rejection(log, code, EXPECTED[negative])
        return creusot_report.validate_negative_directory(root, inventory, EXPECTED, negative)
    provider_resource.validate_diagnostics(log, code, None)
    return creusot_report.validate_directory(root, inventory, expected=EXPECTED)


def run(control=None):
    manifest = tomllib.loads(MANIFEST.read_text()); audit_source(manifest)
    run_receipt.checkout(ROOT); creusot.validate_source(); binaries = creusot.validate_binaries(); library = library_identity(manifest)
    paths = inputs(); before = stable_authority.snapshot(paths); output = output_dir(control or 'positive'); staged, fragments = stage(output, control)
    env = creusot.environment(output); env['RUSTUP_AUTO_INSTALL'] = '0'; env['CARGO_NET_OFFLINE'] = 'true'
    first = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error', '--only=coma', '-j', '4', 'proofs', '--', '--locked', '--offline']
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries,
        'standardLibrary': library, 'scope': SCOPE, 'control': control, 'target': 'x86_64-unknown-linux-gnu',
        'sourceFragments': {name: hashlib.sha256(text.encode()).hexdigest() for name, text in fragments.items()},
        'command': list(map(str, first)), 'expectedProofs': EXPECTED, 'originalSourceGoals': {k: sorted(v) for k, v in ORIGINALS.items()},
        'environment': {name: env[name] for name in ('CARGO_HOME','CARGO_TARGET_DIR','XDG_CACHE_HOME','XDG_CONFIG_HOME','RUSTUP_AUTO_INSTALL','CARGO_NET_OFFLINE')}})
    events = []
    def execute(command, label):
        with (output / (label + '.log')).open('w') as log:
            result = subprocess.run(list(map(str, command)), cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
        events.append({'phase': label, 'command': list(map(str, command)), 'exit': result.returncode, 'logSha256': creusot.sha(output / (label + '.log'))})
        receipt.verify(); verify_stage(output, control)
        creusot.require(stable_authority.snapshot(paths) == before and creusot.validate_binaries() == binaries and library_identity(manifest) == library, 'Minima byte source/tool/library changed')
        (output / 'processes.json').write_text(json.dumps(events, indent=2) + '\n')
        return result.returncode, (output / (label + '.log')).read_text()
    print('Minima bytes', control or 'positive', output, flush=True)
    code, log = execute(first, 'translate')
    if control == 'erasure':
        creusot.require_erasure_rejection(log, code, "proofs::checked::<impl Image<'_>>::write_checked")
        summary = {'status': 'EXPECTED_MINIMA_BYTE_ERASURE_REJECTION'}
    else:
        provider_resource.validate_diagnostics(log, code, None)
        translation_root = output / 'verif/minima_bytes_creusot_rlib'; proof_root = translation_root / 'proofs'
        for path in proof_root.rglob('*.coma'):
            code = path.read_text()
            creusot.require(not re.search(r'(?m)^let\s+(?:clear|write|reused_linear_source|clone_Slot|clone_Page)\s', code), 'Unchecked original callee in byte proof translation')
        inventory = creusot_report.goal_inventory(proof_root, EXPECTED, creusot.TOOL / 'bin/why3',
            translation_root=translation_root, original_source_goals=ORIGINALS,
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
            cwd=output, env=env, output_dir=output / 'goal-inventory')
        (output / 'goals.json').write_text(json.dumps({'proved': {k: sorted(v) for k,v in inventory.goals.items()}, 'unprovedOriginals': {k: sorted(v) for k,v in inventory.original_source_goals.items()}}, indent=2) + '\n')
        command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '4', 'proofs', '--', '--locked', '--offline']
        code, log = execute(command, 'prove')
        summary = validate_reports(proof_root, inventory, control, code, log)
    result = {'scope': SCOPE, 'control': control, 'summary': summary, 'inputsSha256': creusot.sha(output / 'inputs.json'),
              'processesSha256': creusot.sha(output / 'processes.json'), 'output': str(output)}
    (output / 'result.json').write_text(json.dumps(result, indent=2) + '\n'); print(json.dumps(result), flush=True); return output


def body_control():
    run_receipt.checkout(ROOT); audit_source(); output = output_dir('body-control'); before = stable_authority.snapshot(inputs())
    files, _ = stage(output); path = output / 'src/lib.rs'; source = path.read_text(); anchor = 'physical * BLOCK_BYTES + node * NODE_BYTES as u64'
    creusot.require(source.count(anchor) == 1, 'Byte body control anchor changed')
    path.write_text(source.replace(anchor, 'physical * BLOCK_BYTES + (node + 1) * NODE_BYTES as u64')); files['src/lib.rs'] = creusot.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'control': 'resealed altered clear destination'})
    try: verify_stage(output)
    except RuntimeError as error:
        creusot.require(str(error) == 'Minima byte exact staged source changed', 'Unrelated byte body refusal')
        receipt.verify(); creusot.require(stable_authority.snapshot(inputs()) == before, 'Byte body control inputs changed')
        (output / 'result.json').write_text(json.dumps({'status':'EXPECTED_MINIMA_BYTE_BODY_REJECTION','inputsSha256':creusot.sha(output / 'inputs.json')})+'\n')
        print('EXPECTED_MINIMA_BYTE_BODY_REJECTION', output, flush=True); return output
    raise RuntimeError('Altered clear destination admitted')


def native():
    return stable_authority.native(PROOFS / 'native', extra_inputs=inputs(), scope=SCOPE + '; finite complete actual SDK Collection/Hylix full-byte clients and injected write-failure quarantine, no rollback claim')


def main():
    parser = argparse.ArgumentParser(description=__doc__); parser.add_argument('suite', choices=('all','positive',*CONTROLS,'body-control','protocol','native'), nargs='?', default='all'); args = parser.parse_args()
    results = {}
    with (creusot.TEMP / '.minima-bytes.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all','native'): results['native'] = str(native())
        if args.suite in ('all','body-control'): results['body-control'] = str(body_control())
        if args.suite in ('all','protocol'):
            for suite in ('collection','linear','rejected','ordering'): results['protocol-' + suite] = str(minima_publication.run(suite))
        if args.suite in ('all','positive',*CONTROLS):
            for control in (None,*CONTROLS) if args.suite == 'all' else (None if args.suite == 'positive' else args.suite,): results[control or 'positive'] = str(run(control))
    print(json.dumps({'artifacts': results}, indent=2), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, OSError, ValueError, KeyError) as error:
        print('Minima byte verification refused:', error, file=sys.stderr); sys.exit(1)
