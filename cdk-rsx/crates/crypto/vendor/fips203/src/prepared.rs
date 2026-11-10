//! Explicit reusable contexts built from checked key types. Arithmetic, noise
//! generation, byte contracts and implicit rejection remain the FIPS primitives.
use crate::byte_fns::byte_decode;
use crate::helpers::{g, h, j, xof};
use crate::k_pke::{k_pke_decrypt_expanded, k_pke_encrypt_expanded};
use crate::sampling::sample_ntt;
use crate::types::Z;
use crate::SharedSecretKey;
use subtle::{ConditionallySelectable, ConstantTimeEq};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Zeroize, ZeroizeOnDrop)]
pub(crate) struct EncapsKey<const K: usize> {
    t_hat: [[Z; 256]; K],
    rho: [u8; 32],
    a_hat: [[[Z; 256]; K]; K],
    hash: [u8; 32],
}
impl<const K: usize> EncapsKey<K> {
    pub(crate) fn new(ek: &[u8]) -> Result<Self, &'static str> {
        let mut t_hat = [[Z::default(); 256]; K];
        for (i, chunk) in ek.chunks(384).enumerate().take(K) {
            byte_decode(12, chunk, &mut t_hat[i])?;
        }
        let rho = ek[384 * K..384 * K + 32].try_into().unwrap();
        let a_hat = core::array::from_fn(|i: usize| {
            core::array::from_fn(|j: usize| {
                sample_ntt(xof(&rho, j.to_le_bytes()[0], i.to_le_bytes()[0]))
            })
        });
        Ok(Self { t_hat, rho, a_hat, hash: h(ek) })
    }

    pub(crate) fn encaps<const ETA1_64: usize, const ETA2_64: usize>(
        &self, du: u32, dv: u32, m: &[u8; 32], ct: &mut [u8],
    ) -> Result<SharedSecretKey, &'static str> {
        // FIPS 203 Algorithm 17, with H(ek) and the public matrix precomputed.
        let (mut k, mut r) = (Zeroizing::new([0u8; 32]), Zeroizing::new([0u8; 32]));
        g(&[m, &self.hash], &mut k, &mut r);
        self.encrypt::<ETA1_64, ETA2_64>(du, dv, m, &r, ct)?;
        Ok(SharedSecretKey(*k))
    }

    fn encrypt<const ETA1_64: usize, const ETA2_64: usize>(
        &self, du: u32, dv: u32, m: &[u8; 32], r: &[u8; 32], ct: &mut [u8],
    ) -> Result<(), &'static str> {
        k_pke_encrypt_expanded::<K, ETA1_64, ETA2_64>(
            du,
            dv,
            &self.t_hat,
            &self.rho,
            Some(&self.a_hat),
            m,
            r,
            ct,
        )
    }
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub(crate) struct DecapsKey<const K: usize> {
    s_hat: [[Z; 256]; K],
    public: EncapsKey<K>,
    hash: [u8; 32],
    z: [u8; 32],
}
impl<const K: usize> DecapsKey<K> {
    pub(crate) fn new(dk: &[u8]) -> Result<Self, &'static str> {
        let mut key = Self {
            s_hat: [[Z::default(); 256]; K],
            public: EncapsKey::new(&dk[384 * K..768 * K + 32])?,
            hash: dk[768 * K + 32..768 * K + 64].try_into().unwrap(),
            z: dk[768 * K + 64..768 * K + 96].try_into().unwrap(),
        };
        for (i, chunk) in dk[..384 * K].chunks(384).enumerate() {
            byte_decode(12, chunk, &mut key.s_hat[i])?;
        }
        Ok(key)
    }

    pub(crate) fn decaps<const ETA1_64: usize, const ETA2_64: usize, const CT_LEN: usize>(
        &self, du: u32, dv: u32, ct: &[u8; CT_LEN],
    ) -> Result<SharedSecretKey, &'static str> {
        // FIPS 203 Algorithm 18, using the same ciphertext-independent sequence
        // and subtle selection as the encoded-key implementation.
        let mut m_prime = Zeroizing::new([0u8; 32]);
        k_pke_decrypt_expanded::<K>(du, dv, &self.s_hat, ct, &mut m_prime)?;
        let (mut k_prime, mut r_prime) = (Zeroizing::new([0u8; 32]), Zeroizing::new([0u8; 32]));
        g(&[&m_prime[..], &self.hash], &mut k_prime, &mut r_prime);
        let mut k_bar = Zeroizing::new([0u8; 32]);
        j(&self.z, ct, &mut k_bar);
        let mut c_prime = Zeroizing::new([0u8; CT_LEN]);
        self.public.encrypt::<ETA1_64, ETA2_64>(du, dv, &m_prime, &r_prime, &mut c_prime[..])?;
        k_prime.conditional_assign(&k_bar, ct.ct_ne(&*c_prime));
        Ok(SharedSecretKey(*k_prime))
    }
}
