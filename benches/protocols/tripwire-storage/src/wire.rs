use crate::{
    api::{Ack, MAX_BODY, Upload},
    root,
};
use cdk_rsx::wire::LARGE_PAYLOAD_LIMITS;
use cdk_rsx_collections::nyxus;

fn store_nyxus(request: Upload) -> Ack {
    if request.user_id == 0 {
        return Ack::rejected(request.request_id);
    }
    assert!(request.body.len() <= MAX_BODY);
    let len = request.body.len();
    root::with(|app| {
        app.heap()
            .put(request.request_id, nyxus::Vec::from_transient(request.body))
    });
    Ack::stored(request.request_id, len)
}
fn store_hylix(request: Upload) -> Ack {
    if request.user_id == 0 {
        return Ack::rejected(request.request_id);
    }
    assert!(request.body.len() <= MAX_BODY);
    let len = request.body.len();
    root::with(|app| {
        app.stable().put_reader(request.request_id, len, |at, out| {
            out.copy_from_slice(&request.body[at..at + out.len()]);
            Ok(())
        })
    });
    Ack::stored(request.request_id, len)
}
#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS)]
fn upload_nyxus(request: Upload) -> Ack {
    store_nyxus(request)
}
#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS)]
fn upload_hylix(request: Upload) -> Ack {
    store_hylix(request)
}
#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS)]
fn upload_nyxus_trap(request: Upload) -> Ack {
    let _ = store_nyxus(request);
    cdk_rsx::trap("intentional storage rollback")
}
#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS)]
fn upload_hylix_trap(request: Upload) -> Ack {
    let _ = store_hylix(request);
    cdk_rsx::trap("intentional storage rollback")
}
