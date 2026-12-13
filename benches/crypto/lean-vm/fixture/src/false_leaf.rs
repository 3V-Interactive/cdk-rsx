//! Negative control for the final check. The guest accepts a leaf at an
//! arbitrary deferred value, so prove that precise execution and ensure that
//! both complete aggregate verifiers still reject it.
use super::Inputs;
use aggregation::{AggregateProof, OutputClaims, aggregate, unified_guest};
use isa::{Program, Prover, Stats};
use lean_vm_verifier::{DEFERRED_BYTES, Error, Expected, LOG_INV_RATE, Verifier};
use sha3::{Digest, Keccak256};
use std::marker::PhantomData;
use verifier::E;

struct FalseLeaf<P>(PhantomData<P>);
const VALUE_AT: usize = DEFERRED_BYTES - 16;

impl<P: Prover> Prover for FalseLeaf<P> {
    const NAME: &'static str = "test-false-leaf";

    fn init() {
        P::init()
    }
    fn set_num_threads(n: usize) {
        P::set_num_threads(n)
    }
    fn map_collect<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
        P::map_collect(n, f)
    }
    fn combine_rows(_: &[u64], _: &[E]) -> Vec<E> {
        unreachable!("leaf only")
    }
    fn dot_rows(_: &[u64], _: &[E]) -> Vec<E> {
        unreachable!("leaf only")
    }

    fn prove(
        program: &Program,
        witness: &[(String, Vec<Vec<E>>)],
        _: [E; 2],
        rate: usize,
    ) -> Result<(Vec<u8>, Stats), String> {
        let mut witness = witness.to_vec();
        let entry = |name: &str| witness.iter().position(|(key, _)| key == name).unwrap();
        let deferred = entry("leaf_defer");
        let claims = entry("claims");
        assert_eq!(witness[deferred].1, [vec![E::ZERO]]);
        witness[deferred].1[0][0] = E::ONE;
        let mut list = Keccak256::new();
        for word in witness[claims].1.iter().flatten() {
            list.update(word.c0.to_le_bytes());
            list.update(word.c1.to_le_bytes());
        }
        let mut claim = [0; DEFERRED_BYTES];
        claim[VALUE_AT] = 1;
        // A single signature in exactly one of the guest's two input lists.
        let has = |name| witness.iter().any(|(key, _)| key == name);
        assert_ne!(has("lx_claim"), has("sp_claim"));
        let mut digests = [Keccak256::digest([]), list.finalize()];
        if has("lx_claim") {
            digests.swap(0, 1);
        }
        let pi = Keccak256::new()
            .chain_update(program.bytecode().fiat_shamir_iv())
            .chain_update(digests[0])
            .chain_update(digests[1])
            .chain_update([0; 32])
            .chain_update(claim)
            .finalize();
        let (a, b) = verifier::Digest(pi.into()).halves();
        P::prove(program, &witness, [a, b], rate)
    }
}

pub(super) fn generate<P: Prover>(inputs: Inputs, verifier: &Verifier) -> Vec<u8> {
    let expected = inputs.expected().unwrap();
    let (claims, proof, _) = aggregate::<FalseLeaf<P>>(
        &[],
        inputs.xmss,
        inputs.sphincs,
        None,
        OutputClaims::All,
        LOG_INV_RATE,
    )
    .unwrap();
    assert_eq!(claims, expected);
    let encoded = claims.to_bytes();
    let mut bytes = proof.to_bytes();
    bytes[VALUE_AT] = 1;
    let (defer, body) = bytes.split_first_chunk().unwrap();
    let input = Expected::parse(&encoded).unwrap().statement(defer);
    verifier::verify_execution(unified_guest().bytecode(), &input, body).unwrap();
    assert!(!AggregateProof::from_bytes(&bytes).unwrap().verify(&claims));
    assert_eq!(verifier.verify(&encoded, &bytes), Err(Error::Deferred));
    bytes
}
