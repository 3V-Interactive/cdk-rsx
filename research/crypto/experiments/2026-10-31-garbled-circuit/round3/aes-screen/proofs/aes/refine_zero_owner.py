from pathlib import Path
p=Path('/dev/shm/gc-aes-simd-r3-20261031/proposal/crypto/algo/aes/src/simd128.rs')
s=p.read_text()
a=s.index('    /// Load an already-expanded public all-zero-key schedule.')
b=s.index('    #[inline]\n    pub fn encrypt_block(',a)
s=s[:a]+s[b:]
a=s.index('    #[inline]\n    pub fn encrypt_block(')
b=s.index('    // Only the fixed public APIs above call this helper',a)
methods=s[a:b]
s=s[:a]+'}\n\nmacro_rules! encrypt_api {\n    ($owner:ty) => {\n        impl $owner {\n'+methods+'        }\n    };\n}\nencrypt_api!(Aes128);\nencrypt_api!(ZeroKeyAes128);\n\n'+s[b:]
a=s.index('    // Only the fixed public APIs above call this helper')
b=s.index('\nimpl Drop for Aes128',a)
run=s[a:b]
# Remove the impl-closing brace, and remove the inherited four-space indent.
assert run.endswith('\n}\n')
run=run[:-3]
run='\n'.join(line[4:] if line.startswith('    ') else line for line in run.splitlines())+'\n'
run=run.replace('fn encrypt_state<const N: usize>(&self, input: &[[u8; 16]; N]) -> Zeroizing<State> {','fn encrypt_state<const N: usize>(keys: &impl KeySource, input: &[[u8; 16]; N]) -> Zeroizing<State> {')
run=run.replace('add_round_key(&mut state, &self.round_keys[0]);','keys.add_to(&mut state, 0);')
run=run.replace('add_round_key(&mut state, &self.round_keys[10]);','keys.add_to(&mut state, 10);')
for variant,off in [(1,'round'),(2,'round'),(3,'round + 1'),(0,'round + 2')]:
 run=run.replace(f'encrypt_round::<{variant}>(&mut state, &self.round_keys[{off}]);',f'encrypt_round::<{variant}>(&mut state, keys, {off});')
s=s[:a]+run+s[b:]
s=s.replace('self.encrypt_state(','encrypt_state(self, ')
# Add a separate ZST and the private static-dispatch schedule source.
a=s.index('\nimpl Aes128 {')
s=s[:a]+'''
/// A zero-sized AES-128 owner for the fixed public all-zero key.
///
/// Every instance reads the same immutable 1,408-byte preexpanded schedule.
/// Construction performs no key expansion, allocation, copy or secret wipe.
/// Named plaintext/ciphertext scratch is still wiped by the shared kernel.
pub struct ZeroKeyAes128;

impl ZeroKeyAes128 {
    pub const fn new() -> Self { Self }
}
impl Default for ZeroKeyAes128 {
    fn default() -> Self { Self::new() }
}

trait KeySource {
    fn add_to(&self, state: &mut State, round: usize);
}
impl KeySource for Aes128 {
    #[inline(always)]
    fn add_to(&self, state: &mut State, round: usize) {
        for bit in 0..8 { state[bit] = state[bit] ^ self.round_keys[round][bit]; }
    }
}
impl KeySource for ZeroKeyAes128 {
    #[inline(always)]
    fn add_to(&self, state: &mut State, round: usize) {
        for bit in 0..8 { state[bit] = state[bit] ^ V::load(&PUBLIC_ZERO_KEYS[round][bit]); }
    }
}
'''+s[a:]
a=s.index('#[inline(always)]\nfn add_round_key(')
b=s.index('// MC(a)',a)
s=s[:a]+'''#[inline(always)]
fn encrypt_round<const ROUND: usize>(state: &mut State, keys: &impl KeySource, round: usize) {
    sub_bytes(state);
    mix_columns::<ROUND>(state);
    keys.add_to(state, round);
}

'''+s[b:]
p.write_text(s)
# Both owner types must reach exactly the same method corpus.
p=p.parent/'simd128/tests.rs'
s=p.read_text().replace('use super::{Aes128, State, orthogonalize, vector::V};','use super::{Aes128, ZeroKeyAes128, State, orthogonalize, vector::V};')
# A local trait lets the identical tests invoke both static owner types.
a=s.index('fn check_all_apis(')
trait='''trait Encrypt {
    fn encrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]);
    fn encrypt_two(&self, input: &[[u8; 16]; 2], output: &mut [[u8; 16]; 2]);
    fn encrypt_four(&self, input: &[[u8; 16]; 4], output: &mut [[u8; 16]; 4]);
    fn encrypt_eight(&self, input: &[[u8; 16]; 8], output: &mut [[u8; 16]; 8]);
    fn encrypt_block_in_place(&self, block: &mut [u8; 16]);
    fn encrypt_two_in_place(&self, blocks: &mut [[u8; 16]; 2]);
    fn encrypt_four_in_place(&self, blocks: &mut [[u8; 16]; 4]);
    fn encrypt_eight_in_place(&self, blocks: &mut [[u8; 16]; 8]);
}
macro_rules! test_owner {
    ($owner:ty) => {
        impl Encrypt for $owner {
'''
for n in (1,2,4,8):
 name={1:'block',2:'two',4:'four',8:'eight'}[n]
 typ='[u8; 16]' if n==1 else f'[[u8; 16]; {n}]'
 trait+=f'            fn encrypt_{name}(&self, input: &{typ}, output: &mut {typ}) {{ <$owner>::encrypt_{name}(self, input, output); }}\n'
 trait+=f'            fn encrypt_{name}_in_place(&self, blocks: &mut {typ}) {{ <$owner>::encrypt_{name}_in_place(self, blocks); }}\n'
trait+='''        }
    };
}
test_owner!(Aes128);
test_owner!(ZeroKeyAes128);

'''
s=s[:a]+trait+s[a:]
s=s.replace('fn check_all_apis(cipher: &Aes128,','fn check_all_apis(cipher: &impl Encrypt,').replace('Aes128::zero_key()','ZeroKeyAes128::new()')
s=s.replace('assert_eq!(core::mem::size_of::<State>(), 8 * 16);','assert_eq!(core::mem::size_of::<State>(), 8 * 16);\n    assert_eq!(core::mem::size_of::<ZeroKeyAes128>(), 0);\n    assert!(!core::mem::needs_drop::<ZeroKeyAes128>());')
p.write_text(s)
# One immutable data owner, not a per-instance constant materialization.
p=p.parent/'zero_keys.rs'
s=p.read_text().replace('// Private owned copies are still wiped by Aes128::drop.','// Shared by ZeroKeyAes128; this public data needs no secret-owner wipe.').replace('const PUBLIC_ZERO_KEYS:', 'static PUBLIC_ZERO_KEYS:')
p.write_text(s)
p=Path('/dev/shm/gc-aes-simd-r3-20261031/check_model.py')
s=p.read_text().replace('// Private owned copies are still wiped by Aes128::drop.','// Shared by ZeroKeyAes128; this public data needs no secret-owner wipe.').replace('const PUBLIC_ZERO_KEYS:', 'static PUBLIC_ZERO_KEYS:')
p.write_text(s)
