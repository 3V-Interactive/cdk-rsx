//! Opt-in installed lifecycle checks. All probe state is transient.
use cdk_rsx::{Principal, transient::Reclaimable};
use cdk_rsx_platform::{WASM_PAGE, scratch::Workspace};
#[cfg(target_family = "wasm")]
use {
    crate::root,
    cdk_rsx::{
        call::Call,
        transient::ReclaimableKey,
        wire::{self, DEFAULT_LIMITS},
    },
    cdk_rsx_collections::nyxus::Vec as RetainedVec,
    cdk_rsx_platform::scratch::Error,
};

// V2 changes only the transient budget. Both versions use the same Nyxus
// owners and Wire methods, including the original workload.
const CAP: usize = if cfg!(feature = "scratch-v2") {
    3 * WASM_PAGE + 7
} else {
    2 * WASM_PAGE + 7
};

#[cdk_rsx::dto]
#[derive(Clone, Copy, Default)]
struct Status {
    cap: u32,
    address: u64,
    grants: u32,
    phase: u8,
    callbacks: u32,
    timers: u32,
    paused: bool,
}

pub(crate) struct State {
    workspace: Workspace,
    status: Status,
}
impl Default for State {
    fn default() -> Self {
        Self {
            workspace: Workspace::new(CAP),
            status: Status::default(),
        }
    }
}
thread_local! {
    pub(crate) static STATE: Reclaimable<State> = const { Reclaimable::new() };
}

#[cdk_rsx::query]
fn scratch_status() -> Status {
    let mut status = STATE.inspect(|state| state.map(|s| s.status).unwrap_or_default());
    status.cap = CAP as u32;
    status.paused = cdk_rsx::dispatch::is_paused();
    status
}

#[cfg(target_family = "wasm")]
fn check_zero(bytes: &[u8]) -> u64 {
    assert!(bytes.iter().all(|&b| b == 0));
    let address = bytes.as_ptr().addr();
    assert!(address.is_multiple_of(WASM_PAGE));
    for offset in (0..bytes.len()).step_by(WASM_PAGE) {
        assert!(cdk_rsx_platform::runtime_owns(address + offset));
    }
    address as u64
}

// Action 1 is an ordinary business refusal. Action 2 traps after both
// transient and retained writes. Only action 0 produces a successful sum.
// Keep the over-limit probe below the transport ceiling.
#[cdk_rsx::update(request_limits = cdk_rsx::wire::Limits::new(64))]
fn scratch_run(len: u32, pattern: u8, action: u8) -> Result<u64, u8> {
    assert!(pattern != 0 && action <= 2);
    STATE.with_borrow_mut(|state| {
        let result = state.workspace.with_bytes(len as usize, |bytes| {
            let address = check_zero(bytes);
            if !bytes.is_empty() {
                state.status.address = address;
            }
            state.status.grants += 1;
            bytes.fill(pattern);
            let sum = std::hint::black_box(&*bytes)
                .iter()
                .map(|&b| u64::from(b))
                .sum();
            match action {
                1 => Err(2),
                2 => {
                    root::with(|app| app.lab().mixed(5, 32, true));
                    cdk_rsx::trap("scratch rollback during loan")
                }
                _ => Ok(sum),
            }
        });
        match result {
            Ok(value) => value,
            Err(Error::CapacityExceeded) => Err(1),
            Err(error) => panic!("unexpected scratch failure {error:?}"),
        }
    })
}

// Use a dedicated short-lived workspace to observe real transfers in both
// directions. The registered workspace and seeded owners stay live throughout.
#[cdk_rsx::update]
fn scratch_reuse() -> [u64; 3] {
    root::with(|_| {
        let mut old = RetainedVec::<u8>::with_capacity(CAP);
        old.resize(CAP, 0x97);
        let first = std::hint::black_box(old.as_slice()).as_ptr().addr();
        assert!(!cdk_rsx_platform::runtime_owns(first));
        drop(old);
        let scratch = Workspace::new(CAP);
        let middle = scratch
            .with_bytes(CAP, |bytes| {
                let address = check_zero(bytes);
                bytes.fill(0x43);
                address
            })
            .unwrap();
        drop(scratch);
        let mut next = RetainedVec::<u8>::with_capacity(CAP);
        next.resize(CAP, 0x71);
        let last = next.as_ptr().addr();
        assert!(!cdk_rsx_platform::runtime_owns(last));
        assert!(next.iter().all(|&b| b == 0x71));
        Ok([first as u64, middle, last as u64])
    })
}

#[cdk_rsx::update]
fn scratch_echo(nonce: u64) -> u64 {
    nonce.rotate_left(17)
}

#[cdk_rsx::update]
fn scratch_resume() {
    STATE.with_borrow_mut(|state| {
        assert_eq!(state.status.phase, 2);
        state.status.phase = 3;
    });
}

#[cdk_rsx::dto]
struct Exchange {
    #[serde(with = "cdk_rsx::wire::bytes")]
    retry: Vec<u8>,
    #[serde(with = "cdk_rsx::wire::bytes")]
    reply: Vec<u8>,
    retries: u32,
}

#[cdk_rsx::update]
async fn scratch_suspend(peer: Principal, nonce: u64) -> Exchange {
    assert!(cdk_rsx::api::is_controller(&cdk_rsx::api::msg_caller()));
    STATE.with_borrow_mut(|state| {
        assert_eq!(state.status.phase, 0);
        state.status.phase = 1;
    });
    let retry = wire::encode(&(nonce,), DEFAULT_LIMITS).unwrap();
    let reply = Call::unbounded_wait(peer, "scratch_echo")
        .take_raw_args(retry.clone())
        .await
        .unwrap()
        .into_bytes();
    STATE.with_borrow_mut(|state| state.status.phase = 2);
    // Keep an actual physical callback outstanding while the host submits
    // unrelated ingress. Only owned bytes and scalar values cross each await.
    for retries in 1..=64 {
        let duplicate = Call::unbounded_wait(peer, "scratch_echo")
            .take_raw_args(retry.clone())
            .await
            .unwrap();
        assert_eq!(duplicate.into_bytes(), reply);
        if STATE.with_borrow(|state| state.status.phase == 3) {
            assert_eq!(scratch_run(CAP as u32, 0x83, 0), Ok(CAP as u64 * 0x83));
            STATE.with_borrow_mut(|state| {
                state.status.phase = 0;
                state.status.callbacks += 1;
            });
            return Exchange {
                retry,
                reply,
                retries,
            };
        }
    }
    cdk_rsx::trap("host did not resume the scratch probe")
}

#[cdk_rsx::update]
fn scratch_timer() {
    cdk_rsx_timers::set_timer(std::time::Duration::from_secs(2), async {
        assert_eq!(scratch_run(CAP as u32, 0x57, 0), Ok(CAP as u64 * 0x57));
        STATE.with_borrow_mut(|state| state.status.timers += 1);
    });
}

#[cfg(all(target_family = "wasm", feature = "scratch-reject"))]
pub(crate) fn reject_restore() -> ! {
    root::with(|app| app.lab().mixed(17, 32, true));
    scratch_run(CAP as u32, 0xbd, 0).unwrap();
    cdk_rsx::trap("scratch rejection after rebind")
}
