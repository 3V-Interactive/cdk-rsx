#!/usr/bin/env python3
"""Trace the actual SDK benchmark root::create; no Wasm/DID build or timing claim."""
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SOURCE = ROOT / 'ver1/crates/cdk-rsx-store/src/storage.rs'
OUT = ROOT / 'rrt/tmp/descriptor-capacity-boot'
TARGET = ROOT / 'rrt/tmp/target-descriptor-capacity'


def instrument(original):
    module = '''#[cfg(descriptor_root_probe)]
pub mod descriptor_root_probe {
    std::thread_local! { static EVENTS: std::cell::RefCell<Vec<(&'static str, u64)>> = const { std::cell::RefCell::new(Vec::new()) }; }
    pub fn take() -> Vec<(&'static str, u64)> { EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut())) }
    pub(super) fn event(kind: &'static str, key: u64) { EVENTS.with(|events| events.borrow_mut().push((kind, key))); }
}

'''
    replacements = {
        'pub struct Store<M: Memory> {': module + 'pub struct Store<M: Memory> {',
        '    fn get(&self, key: &u64) -> Option<&Descriptor> {':
            '    fn get(&self, key: &u64) -> Option<&Descriptor> {\n        #[cfg(descriptor_root_probe)] descriptor_root_probe::event("get", *key);',
        '    fn insert(&mut self, key: u64, descriptor: Descriptor) {':
            '    fn insert(&mut self, key: u64, descriptor: Descriptor) {\n        #[cfg(descriptor_root_probe)] descriptor_root_probe::event("insert", key);',
        '        let descriptors = std::mem::take(&mut self.write_descriptors);':
            '        #[cfg(descriptor_root_probe)] descriptor_root_probe::event("begin", owner.0);\n        let descriptors = std::mem::take(&mut self.write_descriptors);',
        '        write.store.write_descriptors = write.descriptors.into_inner();':
            '        write.store.write_descriptors = write.descriptors.into_inner();\n        #[cfg(descriptor_root_probe)] descriptor_root_probe::event("end", owner.0);',
        '    fn descriptor_slot(&self, slot: u64) -> Result<Descriptor> {':
            '    fn descriptor_slot(&self, slot: u64) -> Result<Descriptor> {\n        #[cfg(descriptor_root_probe)] descriptor_root_probe::event("decode", slot);',
    }
    text = original.decode()
    for old, new in replacements.items():
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    return text.encode()


def main():
    expected = subprocess.check_output(['git', 'show', '5388e6d2:ver1/crates/cdk-rsx-store/src/storage.rs'], cwd=ROOT)
    assert SOURCE.read_bytes() == expected
    OUT.mkdir(parents=True, exist_ok=False)
    source = instrument(expected)
    (OUT / 'instrumented-storage.rs').write_bytes(source)
    records = []
    try:
        SOURCE.write_bytes(source)
        environment = (f'export CARGO_TARGET_DIR={shlex.quote(str(TARGET))}\n'
                       'source ver1/tools/env.sh\n'
                       'export RUSTFLAGS="--check-cfg=cfg(descriptor_root_probe) --cfg descriptor_root_probe"\n')
        manifest = shlex.quote(str(HERE / 'boot/Cargo.toml'))
        subprocess.run(['bash', '-c', environment + f'cargo generate-lockfile --manifest-path {manifest} --offline'], cwd=ROOT, check=True)
        for feature in ['heap', 'retained', 'stable']:
            command = environment + f'cargo build --manifest-path {manifest} --release --offline --locked --no-default-features --features {feature} -j4'
            start = time.monotonic()
            with (OUT / f'{feature}-build.log').open('wb') as log:
                subprocess.run(['bash', '-c', command], cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
            assert SOURCE.read_bytes() == source
            binary = TARGET / 'x86_64-unknown-linux-gnu/release/descriptor-root-boot'
            raw = subprocess.check_output([str(binary)], cwd=ROOT)
            (OUT / f'{feature}.json').write_bytes(raw)
            result = json.loads(raw)
            records.append(dict(feature=feature, command=command, build_seconds=time.monotonic() - start,
                                binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), result=result))
            print(feature, json.dumps({k: v for k, v in result.items() if k != 'events'}), flush=True)
    finally:
        SOURCE.write_bytes(expected)
    inputs = [p for folder in ['ver1/crates', 'bench/app-scenarios/rsx-canister/src', 'bench/app-scenarios/protocol/src']
              for p in (ROOT / folder).rglob('*.rs')]
    inputs += [p for p in HERE.rglob('*') if p.is_file() and p.suffix in ['.rs', '.toml', '.lock', '.py']]
    (OUT / 'receipt.json').write_text(json.dumps(dict(
        source='5388e6d2fa06e0b8d96e30b5f869261abbf8d427', source_restored=SOURCE.read_bytes() == expected,
        instrumented_storage_sha256=hashlib.sha256(source).hexdigest(), variants=records,
        source_inputs={str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(inputs))},
        scope='Native actual generated root::create plus binding; config-only tracing, no native DID extraction or Wasm. Trace allocation is not IC address evidence.'), indent=2) + '\n')


if __name__ == '__main__':
    main()
