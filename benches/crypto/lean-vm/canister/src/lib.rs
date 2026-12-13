//! Fresh-install benchmark. Only the authenticated program survives a call.
mod root;
use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_store::Scope;
use lean_vm_verifier::{Error, Verifier};
use std::cell::RefCell;

#[cdk_rsx::service(view = View)]
pub(crate) struct Bench {
    program: RefCell<Option<Verifier>>,
}

#[cdk_rsx::dto]
pub struct Report {
    pub status: String,
    pub body_instructions: u64,
    pub heap_pages: u64,
}

fn counter() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}

fn measure(f: impl FnOnce() -> Result<(), &'static str>) -> Report {
    let start = counter();
    let result = f();
    let body_instructions = counter().saturating_sub(start);
    #[cfg(target_family = "wasm")]
    let heap_pages = cdk_rsx_platform::shared_page_stats().committed_pages as u64;
    #[cfg(not(target_family = "wasm"))]
    let heap_pages = 0;
    Report {
        status: result.err().unwrap_or("ok").into(),
        body_instructions,
        heap_pages,
    }
}

impl View<'_, Scope<'_>> {
    fn prepare(&self, bytes: &[u8]) -> Report {
        measure(|| {
            let mut program = self.service.program.borrow_mut();
            if program.is_some() {
                return Err("already prepared");
            }
            *program = Some(Verifier::prepare(bytes).map_err(|_| "guest")?);
            Ok(())
        })
    }

    fn verify(&self, expected: &[u8], proof: &[u8]) -> Report {
        measure(|| {
            let program = self.service.program.borrow();
            program
                .as_ref()
                .ok_or("not prepared")?
                .verify(expected, proof)
                .map_err(|e| match e {
                    Error::Guest => "guest",
                    Error::Claims => "claims",
                    Error::Shape => "shape",
                    Error::Execution => "execution",
                    Error::Deferred => "deferred",
                })
        })
    }
}

#[cdk_rsx::update(request_limits = cdk_rsx::wire::LARGE_PAYLOAD_LIMITS)]
fn prepare(guest: ByteBuf) -> Report {
    root::with(|app| Ok(app.bench().prepare(&guest)))
}

#[cdk_rsx::update(request_limits = cdk_rsx::wire::LARGE_PAYLOAD_LIMITS)]
fn verify(expected: ByteBuf, proof: ByteBuf) -> Report {
    root::with(|app| Ok(app.bench().verify(&expected, &proof)))
}

#[cdk_rsx::update]
fn noop() {}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx::wire::{self, LARGE_PAYLOAD_LIMITS, evolve::Fixed};
    use lean_vm_verifier::{GUEST_BYTES, MAX_CLAIMS, MAX_PROOF_BYTES};

    #[test]
    fn largest_frames_roundtrip_with_installed_limits() {
        #[derive(wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct Prepare(Fixed<ByteBuf>);
        let bytes = wire::evolve::with_encoded_payload(
            Prepare(Fixed(ByteBuf::from(vec![255; GUEST_BYTES]))),
            LARGE_PAYLOAD_LIMITS,
            <[u8]>::to_vec,
        )
        .unwrap();
        let Prepare(Fixed(guest)) =
            wire::evolve::decode_payload(&bytes, LARGE_PAYLOAD_LIMITS).unwrap();
        assert_eq!(guest.len(), GUEST_BYTES);

        #[derive(wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct Verify(Fixed<ByteBuf>, Fixed<ByteBuf>);
        let max_claim_bytes = 17 + 72 * MAX_CLAIMS;
        let bytes = wire::evolve::with_encoded_payload(
            Verify(
                Fixed(ByteBuf::from(vec![255; max_claim_bytes])),
                Fixed(ByteBuf::from(vec![255; MAX_PROOF_BYTES])),
            ),
            LARGE_PAYLOAD_LIMITS,
            <[u8]>::to_vec,
        )
        .unwrap();
        let Verify(Fixed(claims), Fixed(proof)) =
            wire::evolve::decode_payload(&bytes, LARGE_PAYLOAD_LIMITS).unwrap();
        assert_eq!(claims.len(), max_claim_bytes);
        assert_eq!(proof.len(), MAX_PROOF_BYTES);
    }
}
