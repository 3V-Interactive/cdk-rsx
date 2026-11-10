#!/usr/bin/env python3
"""Compile independent DTO clients and require only the intended WireType error.

Source tools/env.sh and hold the lane's exclusive CARGO_TARGET_DIR first.
The temporary client's lockfile is generated offline once, then every client
check is locked. This does not mistake another compilation failure for rejection.
"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

CRATE = Path(__file__).resolve().parents[2]
SDK = CRATE.parents[1]
FACTORY = SDK.parents[1]
FIXED = '''use serde::{Serialize, Deserialize};
use cdk_rsx_wire::{WireType, Registry, encode, decode, DEFAULT_LIMITS};
#[derive(Debug, PartialEq, Serialize, Deserialize, WireType)]
struct Record { narrow: u32, wide: u64, signed: i64, optional: Option<i32> }
fn main() {
    let mut registry = Registry::default();
    let root = Record::wire_type(&mut registry);
    let fields = registry.types[root["name"].as_str().unwrap()]["fields"].as_array().unwrap();
    for (field, bits) in fields.iter().take(3).zip([32, 64, 64]) {
        assert_eq!(field["value"]["bits"], bits);
    }
    let value = Record { narrow: u32::MAX, wide: u64::MAX,
        signed: i64::MIN, optional: Some(i32::MIN) };
    let bytes = encode(&value, DEFAULT_LIMITS).unwrap();
    assert_eq!(decode::<Record>(&bytes, DEFAULT_LIMITS).unwrap(), value);
}
'''
CASES = {
    'unsigned-field': ('struct Request { value: usize }', 'usize'),
    'signed-field': ('struct Request { value: isize }', 'isize'),
    'nested-unsigned-alias': ('type Count = usize; struct Request { values: Vec<Option<Count>> }', 'usize'),
    'nested-signed-alias': ('type Offset = isize; struct Request { values: (u64, Vec<Offset>) }', 'isize'),
}


def main():
    host = os.environ.get('ICRUSTMEM_HOST_TARGET')
    if not host or host.startswith('wasm'):
        raise SystemExit('source tools/env.sh to select the pinned native compiler first')
    with tempfile.TemporaryDirectory(prefix='wire-authoring-', dir=os.environ.get('TMPDIR')) as temporary:
        project = Path(temporary)
        source = project / 'src/main.rs'
        source.parent.mkdir()
        manifest = project / 'Cargo.toml'
        manifest.write_text('''[package]
name = "wire-authoring-client"
version = "0.0.0"
edition = "2024"
[workspace]
[dependencies]
serde = { version = "=1.0.229", features = ["derive"] }
cdk-rsx-wire = { path = ''' + json.dumps(str(SDK / 'crates/cdk-rsx-wire')) + ' }\n')
        source.write_text(FIXED)
        subprocess.run(['cargo', 'generate-lockfile', '--offline', '--manifest-path', str(manifest)],
                       cwd=SDK, check=True)
        common = ['--offline', '--locked', '--manifest-path', str(manifest), '--target', host]
        subprocess.run(['cargo', 'run', '--quiet', *common], cwd=SDK, check=True)
        print('fixed-width descriptor and extreme-value roundtrip: passed')
        for name, (declaration, primitive) in CASES.items():
            # Derive the record after any alias, exercising the resolved field
            # type rather than a lexical ban that an alias could bypass.
            declaration = declaration.replace('struct Request', '#[derive(cdk_rsx_wire::WireType)] struct Request')
            source.write_text(declaration + '\nfn main() {}\n')
            result = subprocess.run(['cargo', 'check', '--message-format=json', *common],
                                    cwd=SDK, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            messages = [json.loads(line) for line in result.stdout.splitlines() if line.startswith('{')]
            errors = [item['message'] for item in messages
                      if item.get('reason') == 'compiler-message' and item['message']['level'] == 'error']
            assert result.returncode != 0 and errors, f'{name}: unexpectedly accepted or missing diagnostics'
            assert all((error.get('code') or {}).get('code') == 'E0277'
                       and primitive in error['message'] and 'WireType' in error['message']
                       for error in errors), f'{name}: wrong rejection reason:\n{result.stdout}\n{result.stderr}'
            print(f'{name}: intended WireType E0277 only')


if __name__ == '__main__':
    main()
