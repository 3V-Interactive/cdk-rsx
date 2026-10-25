//! Qualification fixture for cdk-rsx calls, cleanup and Store integration.
pub mod root;

use cdk_rsx::{query, update};
use std::cell::Cell;
thread_local! { static RECOVERY_DROPS: Cell<u64> = const { Cell::new(0) }; }

#[query]
fn state() -> (u64, u64, u64, u64, u64) {
    root::read(|root| {
        let m = root.get()?;
        Ok((
            m.started,
            m.completed,
            m.touches,
            root.bind(m.stable).get()?,
            RECOVERY_DROPS.get(),
        ))
    })
}

#[update]
fn touch() {
    root::with(|root| {
        root.edit(|m| {
            m.touches += 1;
            Ok(())
        })
    });
}

#[update]
fn echo_once(n: u64) -> u64 {
    n
}

// A long peer message gives the harness a deterministic multi-slice window.
#[update]
fn echo(n: u64, slow: u8) -> u64 {
    if slow != 0 {
        let start = cdk_rsx::api::performance_counter(0);
        while cdk_rsx::api::performance_counter(0) - start < 12_100_000_000 {}
    }
    n
}

#[update]
async fn roundtrip(peer: candid::Principal, trap_after_reply: bool, rounds: u8) -> u64 {
    struct DropProbe(Vec<u8>);
    impl Drop for DropProbe {
        fn drop(&mut self) {
            if cdk_rsx::futures::is_recovering_from_trap() {
                RECOVERY_DROPS.set(RECOVERY_DROPS.get() + 1);
            }
        }
    }

    root::with(|root| {
        root.edit(|m| {
            m.started += 1;
            Ok(())
        })?;
        let cell = root.bind(root.get()?.stable);
        cell.edit(|value| {
            *value += 10;
            Ok(())
        })
    });
    let probe = DropProbe(vec![0xa5; 256 * 1024]);
    let result = cdk_rsx::call::Call::unbounded_wait(peer, "echo")
        .with_args(&(42u64, rounds))
        .await
        .unwrap()
        .candid::<u64>()
        .unwrap();
    assert_eq!(probe.0[0], 0xa5);
    root::with(|root| {
        root.edit(|m| {
            m.completed += 1;
            Ok(())
        })?;
        let cell = root.bind(root.get()?.stable);
        cell.edit(|value| {
            *value += 1;
            Ok(())
        })
    });
    if trap_after_reply {
        cdk_rsx::api::trap("intentional callback failure");
    }
    result
}

#[update(manual_reply = true)]
fn reject() {
    cdk_rsx::api::msg_reject("intentional peer rejection");
}

#[update]
async fn rejected(peer: candid::Principal) -> bool {
    cdk_rsx::call::Call::unbounded_wait(peer, "reject")
        .await
        .is_err()
}

#[update]
// This endpoint deliberately exercises the runtime backstop for invalid leases.
#[allow(must_not_suspend)]
async fn bad_lease(peer: candid::Principal) {
    let store = cdk_rsx::reopen();
    let _ = cdk_rsx::call::Call::unbounded_wait(peer, "echo_once")
        .with_arg(0u64)
        .await;
    drop(store);
}

#[query]
fn timer_ticks() -> u64 {
    root::read(|root| Ok(root.get()?.timer_ticks))
}

#[query]
fn build_revision() -> u32 {
    if cfg!(feature = "revision-two") { 2 } else { 1 }
}

#[query]
fn singleton_tuple() -> (u64,) {
    (7,)
}

// Deliberate invalid query: prove ambient write acquisition is blocked in guards.
#[query]
fn attempts_query_write() -> Result<(), String> {
    root::with(|root| {
        root.edit(|m| {
            m.touches += 1;
            Ok(())
        })
    });
    Ok(())
}
#[query(guard = attempts_query_write)]
fn bad_query_guard() -> u64 {
    0
}
