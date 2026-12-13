//! Synchronous input alternative for the same bounded Wire request as verify.
#![cfg_attr(not(any(test, target_family = "wasm")), allow(dead_code))]
use super::{Report, Workspace, counter};
use cdk_rsx::{
    tripwire::Source,
    wire::{self, LARGE_PAYLOAD_LIMITS as REQUEST},
};
use lean_vm_verifier::{MAX_CLAIMS, MAX_PROOF_BYTES};
use std::cell::Cell;

// Two u64 varint lengths and the empty Wire extension section. Reserve
// seven pages for ordinary frames. Larger frames still get the original
// Wire and verifier checks, without retaining a 2 MiB run for every call.
const PACKET: usize = 17 + 72 * MAX_CLAIMS + MAX_PROOF_BYTES + 2 * 10 + 1;
const _: () = assert!(PACKET <= REQUEST.bytes);

thread_local! {
    static INPUT: Workspace = const { Workspace::new(PACKET) };
    static HIGH_WATER: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn check_input() {
    // The final history query reads back the entire previously lent prefix,
    // including the tail of a long request followed by a shorter one.
    INPUT.with(|input| {
        input
            .with_bytes(HIGH_WATER.get(), |bytes| {
                assert!(bytes.iter().all(|&b| b == 0));
            })
            .expect("input readback");
    });
}

struct WireRequest<'a>(&'a dyn Source);
impl WireRequest<'_> {
    #[cfg(target_family = "wasm")]
    fn with_current<R>(
        max: usize,
        f: impl for<'a> FnOnce(WireRequest<'a>) -> R,
    ) -> Result<R, cdk_rsx::tripwire::Error> {
        cdk_rsx::tripwire::with_current(max, |source| Ok(f(WireRequest(source))))
    }
}

// The longest status is 18 bytes. Even allowing ten bytes per integer
// and per length leaves room for the empty extension section. Tripwire
// replies from the initialized prefix only, after both loans have ended.
struct Reply {
    bytes: [u8; 96],
    len: usize,
}

impl Reply {
    fn write(report: &Report, bytes: &mut [u8]) -> Result<usize, wire::Error> {
        use wire::upstream::{
            Encoding,
            evolution::{Projected, encode_projected_to_slice},
        };
        let limits = wire::DEFAULT_LIMITS;
        let len = wire::encoded_len(report, limits)?;
        let output = bytes
            .get_mut(..len)
            .ok_or(wire::Error::Limit(wire::LimitKind::Output))?;
        let written = encode_projected_to_slice(output, Encoding::Payload, limits, |_| {
            Ok(Projected::empty(report))
        })?;
        if written.len() != len {
            return Err(wire::Error::Malformed);
        }
        Ok(len)
    }

    fn encode(report: &Report) -> Self {
        let mut bytes = [0; 96];
        let len = Self::write(report, &mut bytes).expect("bounded Wire reply");
        Self { bytes, len }
    }
}

impl AsRef<[u8]> for Reply {
    fn as_ref(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

fn receive(source: &dyn Source, verify: impl FnOnce(&[u8], &[u8]) -> Report) -> Reply {
    let len = source.len();
    let (mut report, end) = INPUT.with(|input| {
        let overflow;
        let storage = if len <= PACKET {
            HIGH_WATER.set(HIGH_WATER.get().max(len));
            input
        } else {
            overflow = Workspace::new(REQUEST.bytes);
            &overflow
        };
        storage
            .with_bytes(len, |packet| {
                source.copy_range(0, packet).expect("complete request");
                let (expected, proof): (&[u8], &[u8]) =
                    wire::decode(packet, REQUEST).expect("bounded Wire request");
                (verify(expected, proof), counter())
            })
            .expect("input workspace")
    });
    report.scope_exit_instructions += counter() - end;
    report.borrowed_bytes += len as u32;
    report.cleared_bytes += len as u32;
    Reply::encode(&report)
}

// Only the IC argument source comes from Tripwire. The host uses the
// generated verify codec for both directions and checks the same verdicts.
#[cdk_rsx::update(tripwire, max_arg_bytes = REQUEST.bytes)]
fn scoped_verify(request: WireRequest<'_>) -> Reply {
    receive(request.0, |expected, proof| {
        super::root::with(|app| Ok(app.bench().verify(expected, proof)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx::{
        tripwire::SliceSource,
        wire::{bytes::ByteBuf, evolve::Fixed},
    };

    #[test]
    fn fixed_reply_matches_owned_encoding_and_rejects_short_output() {
        let report = Report {
            status: "already configured".into(),
            body_instructions: u64::MAX,
            heap_pages: u64::MAX,
            runtime_pages: u64::MAX,
            borrowed_bytes: u32::MAX,
            cleared_bytes: u32::MAX,
            scope_exit_instructions: u64::MAX,
        };
        let expected = wire::encode(&report, wire::DEFAULT_LIMITS).unwrap();
        assert_eq!(Reply::encode(&report).as_ref(), expected);
        let mut short = vec![0xa5; expected.len() - 1];
        assert_eq!(
            Reply::write(&report, &mut short),
            Err(wire::Error::Limit(wire::LimitKind::Output))
        );
        assert!(short.iter().all(|&b| b == 0xa5));
    }

    #[test]
    fn typed_frames_and_owned_reply_survive_input_cleanup() {
        #[derive(wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct Verify(Fixed<ByteBuf>, Fixed<ByteBuf>);
        #[derive(wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct Reply(Fixed<Report>);
        for (n, m) in [
            (17 + MAX_CLAIMS * 72, MAX_PROOF_BYTES),
            (89, PACKET),
            (89, 512),
            (0, 0),
        ] {
            let frame = Verify(Fixed(vec![11; n].into()), Fixed(vec![22; m].into()));
            let bytes = wire::evolve::encode_payload(&frame, REQUEST).unwrap();
            assert_eq!(bytes.len() <= PACKET, m <= MAX_PROOF_BYTES);
            let (claims, proof): (&[u8], &[u8]) = wire::decode(&bytes, REQUEST).unwrap();
            assert!(bytes.as_ptr_range().contains(&claims.as_ptr()));
            assert!(bytes.as_ptr_range().contains(&proof.as_ptr()));
            let result = receive(&SliceSource::new(&bytes), |claims, proof| {
                assert_eq!(claims, vec![11; n]);
                assert_eq!(proof, vec![22; m]);
                super::super::measure(|| Err("shape"))
            });
            check_input();
            let Reply(Fixed(report)) =
                wire::evolve::decode_payload(result.as_ref(), wire::DEFAULT_LIMITS).unwrap();
            assert_eq!(report.status, "shape");
            assert_eq!(report.borrowed_bytes as usize, bytes.len());
            assert_eq!(report.cleared_bytes, report.borrowed_bytes);
            let mut trailing = bytes;
            trailing.push(0);
            assert!(wire::decode::<(&[u8], &[u8])>(&trailing, REQUEST).is_err());
        }
    }
}
