from pathlib import Path
import difflib,hashlib,json
BASE=Path(__file__).resolve().parent
ROOT=Path('/srv/shared/code/newstack')
P=BASE/'proposal'
# These are focused prospective edits only; no main-workspace files are written.
for rel in ['crypto/algo/aes/src/lib.rs','crypto/algo/aes/Cargo.toml']:
 text=(ROOT/rel).read_text()
 if rel.endswith('Cargo.toml'):
  text=text.replace('fixslice32 = ["dep:cipher", "dep:zeroize"]','fixslice32 = ["dep:cipher", "dep:zeroize"]\n# Independent Wasm SIMD128 backend; native u128 is correctness emulation.\nsimd128 = ["dep:zeroize"]')
 else:
  text+='''
/// Byte-oriented SIMD128 AES-128 candidate; requires Wasm SIMD128 codegen.
#[cfg(feature = "simd128")]
mod simd128;

#[cfg(all(
    feature = "simd128",
    any(target_arch = "wasm32", target_arch = "wasm64"),
    not(target_feature = "simd128")
))]
compile_error!("the simd128 AES profile requires Wasm +simd128 code generation");

#[cfg(feature = "simd128")]
pub use simd128::{
    Aes128 as Aes128Simd, ZeroKeyAes128 as ZeroKeyAes128Simd,
    PARALLEL_BLOCKS as SIMD_PARALLEL_BLOCKS, PROFILE_ID as SIMD_PROFILE_ID,
};
'''
 target=P/rel;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(text)
# Source-file provenance is separate from the existing fixslice32 profile.
source_files={str(p.relative_to(P/'crypto/algo/aes')):{'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for p in sorted((P/'crypto/algo/aes/src').rglob('*')) if p.is_file() and 'simd128' in str(p)}
meta={
 'schema':'cdk-rsx-crypto-source-profile/v1',
 'profile_id':'rustcrypto-aes128-simd128-byte-fixslice-v1',
 'algorithm':'AES-128 encryption, ordinary 16-byte FIPS block encoding',
 'feature':'simd128',
 'parallel_real_blocks':8,
 'general_key_schedule_bytes':1408,
 'public_zero_owner_bytes':0,
 'public_zero_static_schedule_bytes':1408,
 'upstream':{'repository':'https://github.com/RustCrypto/block-ciphers','crate':'aes','version':'0.8.4','git_commit':'f2dbee516b4d0cf4cb4f3045d09e35b5fd80087b','source_path':'aes/src/soft/fixslice32.rs','source_file_sha256':'c69c0fa430cb62c4d88a13d5c3387202e1962b47978a6a7026bd34789f2d2577','copied_function':'sub_bytes','license':'MIT OR Apache-2.0','license_paths':['vendor/LICENSE-MIT','vendor/LICENSE-APACHE'],'source_verified_byte_equal':True},
 'local_changes':{'src/simd128/sbox.rs':'Only signature generalized from u32 slice to a fixed array of Copy + XOR + AND and redundant length assertion removed. Every Boolean expression and assignment is unchanged.','src/simd128/vector.rs':'Safe SIMD128 bitwise operations, lane shifts and compile-time byte shuffles, with native u128 emulation. Implements zeroize::DefaultIsZeroes because Default is the all-zero vector.','src/simd128.rs':'Constant-time generic key expansion, zero-sized public-zero-key owner, typed borrowed one/two/four/eight APIs, byte-oriented fixsliced rounds, explicit wiping of secret owner arrays.','src/simd128/zero_keys.rs':'Single immutable public-zero-key preexpanded schedule from independent FIPS polynomial arithmetic, checked against generic model and OpenSSL.','src/simd128/tests.rs':'FIPS 197, SP800-38A, general-key/lane differential corpus, every transpose basis bit, unaligned sentinels and owner contracts.'},
 'construction_unchanged':{'aes':'standard AES-128 with arbitrary secret key supported','gc_hash':'AES_0(double(L) XOR LE128(t)) XOR double(L) XOR LE128(t)','gf':'little-endian x^128+x^7+x^2+x+1; reduction 0x87','half_gate':'unchanged ZRE TG || TE, 32 bytes','suite_changes':'none'},
 'secrets':{'generic_schedule':'Private owner; zeroize on Drop. No Clone/Debug/Serde.','named_scratch':'Zeroizing guards for state, rotated/sum arrays, key words, raw round bytes and plane bytes.','original_key_and_api_buffers':'Caller-owned and never automatically erased.','limits':'No claim to wipe all compiler-generated copies or registers.'},
 'source_files':source_files,
 'qualification':{'python_source_model':'PASS; research/model-results.json','rust_native':'Not executed by family agent; root owns builds.','installed_wasm':'Not executed by family agent; root owns builds.','ic_instruction_cost':'Unmeasured; no default-performance recommendation.'},
 'references':[{'url':'https://csrc.nist.gov/pubs/fips/197/final','role':'AES round and key expansion specification'},{'url':'https://csrc.nist.gov/pubs/sp/800/38/a/final','role':'AES-128 ECB four-block known answers'},{'url':'https://eprint.iacr.org/2009/129.pdf','title':'Faster and Timing-Attack Resistant AES-GCM','authors':['Emilia Kasper','Peter Schwabe'],'role':'Eight-block byte-position bitslice background; no native speed result used as an IC claim'},{'url':'https://eprint.iacr.org/2020/1123.pdf','title':'Fixslicing AES-like Ciphers','role':'Round-dependent state permutation background'},{'url':'https://doc.rust-lang.org/core/arch/wasm64/','role':'Wasm SIMD128 intrinsics; target compiler pinned by root build receipt'}]
}
(P/'crypto/algo/aes/SIMD128-PROVENANCE.json').write_text(json.dumps(meta,indent=2)+'\n')
patch=''
for path in sorted(p for p in P.rglob('*') if p.is_file()):
 rel=str(path.relative_to(P));current=ROOT/rel
 before=current.read_text().splitlines(keepends=True) if current.exists() else []
 after=path.read_text().splitlines(keepends=True)
 patch+='diff --git a/'+rel+' b/'+rel+'\n'
 if not current.exists():patch+='new file mode 100644\n'
 patch+=''.join(difflib.unified_diff(before,after,fromfile='a/'+rel if current.exists() else '/dev/null',tofile='b/'+rel))
(BASE/'simd128-proposal.patch').write_text(patch)
print('Wrote focused proposal and patch; main workspace untouched.')
print('Patch SHA256',hashlib.sha256(patch.encode()).hexdigest())
