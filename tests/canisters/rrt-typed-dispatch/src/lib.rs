//! Disposable local canister for the typed dispatch proof's two owners.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

mod accounts;
mod root;

type Snapshot = (u64, u64, u64, u64);

#[cdk_rsx::dto]
enum Reply {
    Success,
    Zero,
    Insufficient,
    Overflow,
}

fn read_accounts() -> Snapshot {
    root::read(|app| {
        let (from, from_tag) = app.source().snapshot()?;
        let (to, to_tag) = app.destination().snapshot()?;
        Ok((from, to, from_tag, to_tag))
    })
}

#[cdk_rsx::query]
fn snapshot() -> Snapshot {
    read_accounts()
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn move_units(amount: u64, trap: bool) -> Reply {
    let reply = root::with(|app| app.source().send(app.destination(), amount));
    if trap && matches!(reply, Reply::Success) {
        // The write frame has closed. Report the tentative values from a
        // new frame so the host can distinguish rollback from a skipped write.
        let (from, to, from_tag, to_tag) = read_accounts();
        cdk_rsx::trap(format!(
            "typed-dispatch-applied[{from},{to},{from_tag},{to_tag}]"
        ));
    }
    reply
}
