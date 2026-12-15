use cdk_rsx_platform::{WASM_PAGE, scratch::Workspace};
use std::{
    future::poll_fn,
    task::{Context, Poll, Waker},
};

#[test]
fn owned_reply_and_retry_bytes_survive_suspension_reuse_and_drop() {
    let workspace = Workspace::new(WASM_PAGE + 11);
    let saved = b"\x00exact\xffretry\x00";
    let deferred = workspace
        .with_bytes(saved.len(), |bytes| {
            bytes.copy_from_slice(saved);
            let retry = bytes.to_vec();
            let reply = bytes[1..6].to_vec();
            async move {
                let mut first = true;
                poll_fn(|cx| {
                    if std::mem::take(&mut first) {
                        cx.waker().wake_by_ref();
                        Poll::Pending
                    } else {
                        Poll::Ready(())
                    }
                })
                .await;
                (reply, retry)
            }
        })
        .unwrap();
    let mut pending = Box::pin(deferred);
    let mut cx = Context::from_waker(Waker::noop());
    assert!(pending.as_mut().poll(&mut cx).is_pending());
    workspace
        .with_bytes(workspace.capacity(), |bytes| {
            assert!(bytes.iter().all(|&b| b == 0));
            bytes.fill(0x7d);
        })
        .unwrap();
    drop(workspace);
    assert_eq!(
        pending.as_mut().poll(&mut cx),
        Poll::Ready((b"exact".to_vec(), saved.to_vec()))
    );
}
