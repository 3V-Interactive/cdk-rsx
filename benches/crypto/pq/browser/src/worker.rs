//! Private benchmark bridge. One synchronous caller owns each Wasm instance.
//! JS only accesses the byte arrays between calls, never the Rust key object.
use super::{MlDsa44, ml};
use std::cell::RefCell;

struct Session {
    key: Option<ml::SigningKey>,
    seed: [u8; ml::SEED_BYTES],
    rnd: [u8; ml::RANDOMNESS_BYTES],
    public: [u8; ml::PUBLIC_KEY_BYTES],
    message: [u8; 256],
    context: [u8; ml::MAX_CONTEXT_BYTES + 1],
    signature: ml::Signature,
}

thread_local! {
    static SESSION: RefCell<Session> = const { RefCell::new(Session {
        key: None,
        seed: [0; 32],
        rnd: [0; 32],
        public: [0; 1312],
        message: [0; 256],
        context: [0; 256],
        signature: [0; 2420],
    }) };
}

macro_rules! buffer {
    ($name:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> *mut u8 {
            SESSION.with_borrow_mut(|s| s.$name.as_mut_ptr())
        }
    };
}

buffer!(seed);
buffer!(rnd);
buffer!(public);
buffer!(message);
buffer!(context);
buffer!(signature);

#[unsafe(no_mangle)]
pub extern "C" fn simd_ntt() -> bool {
    cfg!(all(feature = "simd128-ntt", target_feature = "simd128"))
}

#[unsafe(no_mangle)]
pub extern "C" fn keygen() {
    SESSION.with_borrow_mut(|s| {
        s.key = None;
        s.public = *ml::keygen_from_seed(&s.seed).public.as_bytes();
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn import_key(seed_len: usize, public_len: usize) -> bool {
    SESSION.with_borrow_mut(|s| {
        s.key = None;
        let (Some(seed), Some(public)) = (s.seed.get(..seed_len), s.public.get(..public_len))
        else {
            return false;
        };
        s.key = ml::PublicKey::from_bytes(public)
            .and_then(|pk| ml::SigningKey::from_seed(seed, &pk))
            .ok();
        s.key.is_some()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sign(context_len: usize) -> bool {
    SESSION.with_borrow_mut(|s| {
        s.signature.fill(0);
        let (Some(sk), Some(ctx)) = (&s.key, s.context.get(..context_len)) else {
            return false;
        };
        let Ok(sig) = sk.sign(&s.message, ctx, &s.rnd) else {
            return false;
        };
        s.signature = sig;
        true
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn verify(context_len: usize, signature_len: usize, reference: bool) -> bool {
    SESSION.with_borrow(|s| {
        let (Some(ctx), Some(sig)) = (
            s.context.get(..context_len),
            s.signature.get(..signature_len),
        ) else {
            return false;
        };
        if reference {
            let pk = ml_dsa::VerifyingKey::<MlDsa44>::decode(&s.public.into());
            ml_dsa::Signature::try_from(sig)
                .is_ok_and(|sig| pk.verify_with_context(&s.message, ctx, &sig))
        } else {
            ml::PublicKey::from_bytes(&s.public)
                .unwrap()
                .verify_streaming(&s.message, ctx, sig)
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn clear_key() {
    SESSION.with_borrow_mut(|s| {
        s.key = None;
        s.seed.fill(0);
        s.rnd.fill(0);
        s.signature.fill(0);
    });
}

// Verifier workers have no signing key. JS stages only public records here.
use super::batch;
thread_local! {
    static ROWS: RefCell<[batch::Row; batch::MAX_ROWS]> =
        const { RefCell::new([[0; size_of::<batch::Row>()]; batch::MAX_ROWS]) };
}

#[unsafe(no_mangle)]
pub extern "C" fn records() -> *mut u8 {
    ROWS.with_borrow_mut(|rows| rows.as_flattened_mut().as_mut_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn verify_batch(count: usize) -> u16 {
    ROWS.with_borrow(|rows| batch::verify(&rows[..count]))
}
