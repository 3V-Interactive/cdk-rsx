//! Fresh-install benchmark. Program, workspace and history have separate owners.
mod root;
mod scoped;
use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_platform::scratch::Workspace;
use cdk_rsx_store::{Access, Scope};
use lean_vm_verifier::{Error, Opening, Request, Verifier};
use std::cell::RefCell;

#[cdk_rsx::service(view = View)]
pub(crate) struct Bench {
    program: RefCell<Option<Verifier>>,
    experiment: RefCell<Option<Experiment>>,
}

enum Mode {
    Baseline,
    Allocate,
    Reuse(Vec<u64>),
    Clean(Workspace),
}

struct Experiment {
    mode: Mode,
    history: Option<Box<History>>,
}

#[repr(align(4096))]
struct History([u8; 4096]);

impl History {
    fn record(&mut self, claims: &[u8]) {
        let count = u64::from_le_bytes(self.0[..8].try_into().unwrap()) + 1;
        self.0.fill(count as u8);
        self.0[..8].copy_from_slice(&count.to_le_bytes());
        let len = claims.len().min(32);
        self.0[8..8 + len].copy_from_slice(&claims[..len]);
    }
}

#[cdk_rsx::dto]
pub struct Report {
    pub status: String,
    pub body_instructions: u64,
    pub heap_pages: u64,
    pub runtime_pages: u64,
    pub borrowed_bytes: u32,
    pub cleared_bytes: u32,
    pub scope_exit_instructions: u64,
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
    let (heap_pages, runtime_pages) = {
        let stats = cdk_rsx_platform::shared_page_stats();
        (stats.committed_pages as u64, stats.runtime_pages as u64)
    };
    #[cfg(not(target_family = "wasm"))]
    let (heap_pages, runtime_pages) = (0, 0);
    Report {
        status: result.err().unwrap_or("ok").into(),
        body_instructions,
        heap_pages,
        runtime_pages,
        borrowed_bytes: 0,
        cleared_bytes: 0,
        scope_exit_instructions: 0,
    }
}

fn status(error: Error) -> &'static str {
    match error {
        Error::Guest => "guest",
        Error::Claims => "claims",
        Error::Shape => "shape",
        Error::Execution => "execution",
        Error::Deferred => "deferred",
    }
}

impl<A: Access> View<'_, A> {
    fn history(&self) -> ByteBuf {
        scoped::check_input();
        let experiment = self.service.experiment.borrow();
        // A subsequent query sees the previously committed image. The
        // platform initializes only newly exposed ranges on entry.
        if let Some(Mode::Clean(workspace)) = experiment.as_ref().map(|e| &e.mode) {
            workspace
                .with_bytes(Opening::BYTES, |bytes| {
                    assert!(bytes.iter().all(|&b| b == 0));
                })
                .expect("opening readback");
        }
        let page = experiment.as_ref().and_then(|e| e.history.as_ref());
        ByteBuf::from(page.map_or_else(Vec::new, |p| p.0.to_vec()))
    }
}

impl View<'_, Scope<'_>> {
    fn configure(&self, mode: u8, history: bool) -> Report {
        measure(|| {
            let mut experiment = self.service.experiment.borrow_mut();
            if experiment.is_some() {
                return Err("already configured");
            }
            let mode = match mode {
                0 => Mode::Baseline,
                1 => Mode::Allocate,
                2 => Mode::Reuse(Vec::new()),
                3 => Mode::Clean(Workspace::new(Opening::BYTES)),
                _ => return Err("mode"),
            };
            *experiment = Some(Experiment {
                mode,
                history: history.then(|| Box::new(History([0; 4096]))),
            });
            Ok(())
        })
    }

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
        let (mut borrowed, mut cleared, mut exit) = (0, 0, 0);
        let mut report = measure(|| {
            let program = self.service.program.borrow();
            let program = program.as_ref().ok_or("not prepared")?;
            let mut experiment = self.service.experiment.borrow_mut();
            if let Some(history) = experiment.as_mut().and_then(|e| e.history.as_mut()) {
                history.record(expected);
            }
            let request = Request::parse(expected, proof).map_err(status)?;
            let mut verify = |bytes: &mut [u8]| {
                let mut table = Opening::from_bytes(bytes).expect("aligned opening");
                borrowed = Opening::BYTES as u32;
                let result = program.verify_request(&request, Some(&mut table));
                (result, counter())
            };
            let result = match experiment.as_mut().map(|e| &mut e.mode) {
                None | Some(Mode::Baseline) => program.verify_request(&request, None),
                Some(Mode::Allocate) => {
                    let mut words = vec![0u64; Opening::BYTES / 8];
                    verify(bytemuck::cast_slice_mut(&mut words)).0
                }
                Some(Mode::Reuse(words)) => {
                    words.resize(Opening::BYTES / 8, 0);
                    let (result, end) = verify(bytemuck::cast_slice_mut(words));
                    exit = counter() - end;
                    result
                }
                Some(Mode::Clean(workspace)) => {
                    let (result, end) = workspace
                        .with_bytes(Opening::BYTES, verify)
                        .map_err(|_| "scratch")?;
                    exit = counter() - end;
                    cleared = Opening::BYTES as u32;
                    result
                }
            };
            result.map_err(status)
        });
        report.borrowed_bytes = borrowed;
        report.cleared_bytes = cleared;
        report.scope_exit_instructions = exit;
        report
    }
}

#[cdk_rsx::update]
fn configure(mode: u8, history: bool) -> Report {
    root::with(|app| Ok(app.bench().configure(mode, history)))
}

#[cdk_rsx::query]
fn history() -> ByteBuf {
    root::read(|app| Ok(app.bench().history()))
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
