#!/usr/bin/env python3
"""Compile invalid wasm64 authoring contracts using the qualified compiler."""
import os
from pathlib import Path
import subprocess
import tempfile
ROOT = Path(__file__).resolve().parents[1]
MEMORY = '''#[cdk_rsx::root] pub mod memory {
    pub mod v1 {
        #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)] pub struct Memory { pub count:u64 }
        pub fn new(_: &mut impl cdk_rsx_store::StoreWrite) -> cdk_rsx_store::Result<Memory> { Ok(Memory{count:1}) }
        cdk_rsx_store::actor_memory!(Memory);
    }
    pub use v1 as current;
}
'''
cases = {
    'read_cannot_write': (MEMORY + 'pub fn bad(){read(|root|root.edit(|m|{m.count+=1;Ok(())}));}', 'MutAccess'),
    'lease_cannot_cross_await': ('pub async fn bad(){let store=cdk_rsx::reopen();std::future::pending::<()>().await;drop(store);}', 'held across a suspend point'),
    'runtime_must_be_synchronous': (MEMORY.replace('#[cdk_rsx::root]', '#[cdk_rsx::root(runtime=async || {})]'), 'mismatched types'),
}
env = dict(os.environ)
env['RUSTFLAGS'] = '-Zcrate-attr=feature(must_not_suspend) -Dmust-not-suspend'
env['CARGO_TARGET_DIR'] = str(ROOT/'target/wasm-contracts')
with tempfile.TemporaryDirectory(prefix='wasm-contracts-',dir=ROOT/'tmp') as folder:
    folder=Path(folder)
    (folder/'src').mkdir()
    (folder/'Cargo.toml').write_text('[package]\nname="wasm-contract-fixture"\nversion="0.0.0"\nedition="2024"\n[lib]\ncrate-type=["rlib"]\n[workspace]\n[dependencies]\ncdk-rsx-store={path="'+str(ROOT/'crates/cdk-rsx-store')+'"}\ncdk-rsx={path="'+str(ROOT/'crates/cdk-rsx')+'"}\n')
    command=['cargo','check','--offline','--quiet','-Zbuild-std=std,panic_abort','--target','wasm64-unknown-unknown','--manifest-path',str(folder/'Cargo.toml')]
    for name,(program,expected) in cases.items():
        (folder/'src/lib.rs').write_text(program)
        run=subprocess.run(command,env=env,text=True,capture_output=True)
        assert run.returncode and expected in run.stderr, f'{name}: wrong result\n{run.stderr}'
        print(f'PASS: {name} rejected during wasm64 compilation')
    (folder/'src/lib.rs').write_text(MEMORY+'''use cdk_rsx_store::Result;
fn guard() -> std::result::Result<(),String> { Ok(()) }
#[cdk_rsx::query(guard=guard)] fn guarded() -> u64 { 7 }
pub fn application_alias() -> Result<()> { Ok(()) }
pub async fn good(){let value=read(|r|Ok(r.get()?.count));std::future::pending::<()>().await;std::hint::black_box(value);}
''')
    subprocess.run(command,env=env,check=True)
    print('PASS: scoped read releases Store before suspension')
