#[cfg(target_family = "wasm")]
use crate::api::MAX_REQUEST;
use crate::{api::Ack, root};
use cdk_rsx_collections::nyxus;

#[cdk_rsx::tripwire::message]
pub struct UploadRequest {
    request_id: u64,
    user_id: u64,
    body: Bytes<1048576>,
}
#[cdk_rsx::tripwire::message]
pub struct UploadAck {
    accepted: bool,
    request_id: u64,
    len: u64,
}

fn response(ack: Ack) -> [u8; UploadAck::HEADER_LEN] {
    let mut bytes = [0; UploadAck::HEADER_LEN];
    UploadAckArgs {
        accepted: ack.accepted,
        request_id: ack.request_id,
        len: ack.len,
    }
    .encode_into(&mut bytes)
    .expect("fixed upload reply");
    bytes
}
fn store_nyxus(request: UploadRequest<'_>) -> Ack {
    let id = request.request_id();
    if request.user_id() == 0 {
        return Ack::rejected(id);
    }
    let body = request.body().expect("bounded upload body");
    let len = body.len();
    root::with(|app| {
        let final_bytes = body
            .read_in(nyxus::Nyxus)
            .expect("final Nyxus request destination");
        app.heap().put(id, nyxus::Vec::from_std(final_bytes))
    });
    Ack::stored(id, len)
}
fn store_hylix(request: UploadRequest<'_>) -> Ack {
    let id = request.request_id();
    if request.user_id() == 0 {
        return Ack::rejected(id);
    }
    let body = request.body().expect("bounded upload body");
    root::with(|app| {
        app.stable().put_reader(id, body.len(), |at, out| {
            body.read_range_into(at..at + out.len(), out)
                .map(|_| ())
                .map_err(|_| cdk_rsx_engine_hylix::Error::InvalidInput("request copy"))
        })
    });
    Ack::stored(id, body.len())
}
#[cdk_rsx::update(tripwire, max_arg_bytes = MAX_REQUEST)]
fn upload_nyxus(request: UploadRequest<'_>) -> [u8; UploadAck::HEADER_LEN] {
    response(store_nyxus(request))
}
#[cdk_rsx::update(tripwire, max_arg_bytes = MAX_REQUEST)]
fn upload_hylix(request: UploadRequest<'_>) -> [u8; UploadAck::HEADER_LEN] {
    response(store_hylix(request))
}
#[cdk_rsx::update(tripwire, max_arg_bytes = MAX_REQUEST)]
fn upload_nyxus_trap(request: UploadRequest<'_>) -> [u8; UploadAck::HEADER_LEN] {
    let _ = store_nyxus(request);
    cdk_rsx::trap("intentional storage rollback")
}
#[cdk_rsx::update(tripwire, max_arg_bytes = MAX_REQUEST)]
fn upload_hylix_trap(request: UploadRequest<'_>) -> [u8; UploadAck::HEADER_LEN] {
    let _ = store_hylix(request);
    cdk_rsx::trap("intentional storage rollback")
}

#[cfg(not(target_family = "wasm"))]
pub fn layout_manifest() -> serde_json::Value {
    serde_json::json!({ "format": "tripwire-storage-layout-v1", "request": {"descriptor": UploadRequest::DESCRIPTOR, "schema": UploadRequest::SCHEMA}, "response": {"descriptor": UploadAck::DESCRIPTOR, "schema": UploadAck::SCHEMA} })
}
