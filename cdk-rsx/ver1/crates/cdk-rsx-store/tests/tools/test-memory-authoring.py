#!/usr/bin/env python3
"""Compile real independent clients; require each rejection's intended reason.

Run after sourcing tools/env.sh with the lane's exclusive CARGO_TARGET_DIR.
This does not infer safety from a generic compile failure or suppress unknowns.
"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

CRATE = Path(__file__).resolve().parents[2]
SDK = CRATE.parents[1]
FACTORY = SDK.parents[1]
STORE = SDK / 'crates/cdk-rsx-store'

OWNER = '''mod owner {
    #[cdk_rsx_store::memory(owner = crate::owner, data = u64)]
    pub struct Memory;
}
'''
GENERIC = '''mod owner {
    pub trait Meaning: cdk_rsx_store::NyxusData { const CONTRACT: [u8; 32]; }
    impl Meaning for u64 { const CONTRACT: [u8; 32] = [8; 32]; }
    #[cdk_rsx_store::memory(owner = crate::owner, data = T, dependencies = [T::CONTRACT])]
    pub struct Memory<T> where T: Meaning;
}
'''
MANUAL = '''mod child {
    pub struct Memory;
    unsafe impl cdk_rsx_store::ModuleMemory for Memory {
        type Data = u64;
        type Children = ();
        const CONTRACT: [u8; 32] = [1; 32];
        fn physical_contract() -> [u8; 32] { [2; 32] }
    }
}
'''
CASES = {
    'valid-generic': (GENERIC + '''const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<owner::Memory<u64>>();
fn main() { assert_eq!(CATALOG.module_count(), 1); }
''', None),
    'private-generic-key': (GENERIC + 'fn main() { let _ = &owner::Memory::<u64>::KEY; }', 'associated constant `KEY` is private'),
    'opaque-generic-marker': (GENERIC + 'fn main() { let _ = owner::Memory::<u64>; }', 'tuple struct constructor `Memory` is private'),
    'wrong-generic-key': ('''mod owner {
    pub trait Meaning: cdk_rsx_store::NyxusData { const CONTRACT: [u8; 32]; }
    impl Meaning for u32 { const CONTRACT: [u8; 32] = [4; 32]; }
    #[cdk_rsx_store::memory(owner = crate::owner, data = T, dependencies = [T::CONTRACT])]
    pub struct Memory<T: Meaning>;
    fn wrong(scope: &cdk_rsx_store::Scope<'_>) { let _ = scope.create(&Memory::<u32>::KEY, 7u64); }
}
fn main() {}
''', 'mismatched types'),
    'generic-named-module-key': ('''mod owner {
    #[cdk_rsx_store::memory(owner = crate::owner, data = T, key = WRONG)]
    pub struct Memory<T: cdk_rsx_store::NyxusData>;
}
fn main() {}
''', 'generic memory uses an owner-private associated KEY'),
    'borrowed-generic-marker': ('''mod owner {
    #[cdk_rsx_store::memory(owner = crate::owner, data = u64)]
    pub struct Memory<'a>;
}
fn main() {}
''', 'memory markers are static'),
    'missing-generic-semantics': ('''mod owner {
    #[cdk_rsx_store::memory(owner = crate::owner, data = T)]
    pub struct Memory<T: cdk_rsx_store::NyxusData>;
}
fn main() {}
''', 'generic memory requires explicit semantic dependencies'),
    'valid': (OWNER + '''const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<owner::Memory>();
fn main() { assert_eq!(CATALOG.module_count(), 1); }
''', None),
    'private-key': (OWNER + 'fn main() { let _ = &owner::KEY; }', 'constant `KEY` is private'),
    'opaque-marker': (OWNER + 'fn main() { let _ = owner::Memory; }', 'tuple struct constructor `Memory` is private'),
    'private-data': ('''mod owner {
    pub struct Data { secret: u64 }
    unsafe impl cdk_rsx_store::NyxusData for Data {}
    #[cdk_rsx_store::memory(owner = crate::owner)]
    pub struct Memory;
}
fn steal(data: &owner::Data) -> u64 { data.secret }
fn main() {}
''', 'field `secret` of struct `owner::Data` is private'),
    'missing-child-certificate': (MANUAL + '''mod root {
    cdk_rsx_store::module_children! { pub struct Children {
        child: cdk_rsx_store::ChildSlot<crate::child::Memory>,
    } }
    #[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
    pub struct Memory;
}
const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::Memory>();
fn main() { let _ = CATALOG.module_count(); }
''', 'owned child is missing a memory declaration certificate'),
    'uncertified-child-group': ('''mod root {
    #[derive(Default)] pub struct Children;
    unsafe impl cdk_rsx_store::ModuleChildren for Children {
        unsafe fn bind_owner(&self, _: cdk_rsx_store::Identity) -> cdk_rsx_store::Result<()> { Ok(()) }
    }
    #[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
    pub struct Memory;
}
const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::Memory>();
fn main() { let _ = CATALOG.module_count(); }
''', 'Children requires a certified module_children group or child container'),
    'unsupported-native-layout': ('''mod owner {
    #[cdk_rsx_store::memory(owner = crate::owner, data = Option<u64>)]
    pub struct Memory;
}
const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<owner::Memory>();
fn main() { let _ = CATALOG.module_count(); }
''', 'native enum requires an explicit tagged representation'),
}


def main():
    with tempfile.TemporaryDirectory(prefix='memory-authoring-', dir=os.environ.get('TMPDIR')) as temporary:
        project = Path(temporary)
        (project / 'src').mkdir()
        (project / 'Cargo.toml').write_text('''[package]
name = "memory-authoring-client"
version = "0.0.0"
edition = "2024"
[workspace]
[dependencies]
cdk-rsx-store = { path = ''' + json.dumps(str(STORE)) + ' }\n')
        for name, (source, expected) in CASES.items():
            (project / 'src/main.rs').write_text(source)
            result = subprocess.run(['cargo', 'check', '--offline', '--manifest-path', str(project / 'Cargo.toml')],
                                    cwd=SDK, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            if expected is None:
                assert result.returncode == 0, f'{name}:\n{result.stdout}'
            else:
                assert result.returncode != 0, f'{name}: unexpectedly accepted'
                assert expected in result.stdout, f'{name}: wrong rejection reason:\n{result.stdout}'
            print(f'{name}: passed')


if __name__ == '__main__':
    main()
