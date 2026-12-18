//! Exercise the public Platform scratch API without reading unloaned storage.
//!
//! The first byte selects the cap. Each (op, a, b, fill) requests a..b,
//! 0..b via with_bytes (bit 0), or a length b at a (bit 1). Bit 2 nests
//! a distinct workspace and bit 7 returns an ordinary error after writing.
//! Endpoints 0..15 select the table below. Others are literal byte offsets.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_platform::{
    WASM_PAGE as PAGE,
    scratch::{Error, Workspace},
};

fn endpoint(code: u8, cap: usize) -> usize {
    match code {
        0 => 0,
        1 => 1,
        2 => 127,
        3 => 128,
        4 => 129,
        5 => PAGE - 1,
        6 => PAGE,
        7 => PAGE + 1,
        8 => PAGE + 129,
        9 => 2 * PAGE - 1,
        10 => 2 * PAGE,
        11 => 2 * PAGE + 129,
        12 => cap.saturating_sub(1),
        13 => cap,
        14 => cap + 1,
        15 => usize::MAX,
        n => usize::from(n),
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let cap = endpoint(input.byte() % 12, 0);
    let workspace = Workspace::new(cap);
    assert_eq!(workspace.capacity(), cap);
    let peer = Workspace::new(129);
    let mut base = None;
    let mut model = vec![0; cap];
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let a = endpoint(input.byte(), cap);
        let b = endpoint(input.byte(), cap);
        let mark = input.byte() | 1;
        let (start, end) = match op & 3 {
            0 => (a, b),
            2 => (a, a.saturating_add(b)),
            _ => (0, b),
        };
        let mut entered = false;
        let expected = model.get_mut(start..end);
        let admitted = expected.is_some();
        let callback = |bytes: &mut [u8]| {
            entered = true;
            let image = expected.expect("callback on refused range");
            assert_eq!(
                bytes, image,
                "reused grant was dirty or had the wrong length"
            );
            if bytes.is_empty() {
                assert_eq!(bytes.as_ptr().addr() % PAGE, 0);
            } else {
                let origin = bytes.as_ptr().addr().checked_sub(start).unwrap();
                assert_eq!(origin % PAGE, 0);
                assert_eq!(*base.get_or_insert(origin), origin, "reservation moved");
            }
            bytes.fill(mark);
            image.fill(mark);
            assert_eq!(
                workspace.with_bytes(0, |_| panic!("empty reentry")),
                Err(Error::Busy)
            );
            assert_eq!(
                workspace.with_range(0..usize::MAX, |_| panic!("invalid reentry")),
                Err(Error::Busy)
            );
            if op & 4 != 0 {
                peer.with_bytes(bytes.len().min(129), |other| {
                    assert!(other.iter().all(|&b| b == 0));
                    other.fill(!mark);
                    assert_eq!(bytes, image, "nested loan changed outer bytes");
                })
                .unwrap();
            }
            assert_eq!(bytes, image);
            image.fill(0);
            if op & 128 != 0 {
                Err(mark)
            } else {
                Ok(bytes.len())
            }
        };
        let result = if op & 1 == 0 {
            workspace.with_range(start..end, callback)
        } else {
            workspace.with_bytes(end, callback)
        };
        assert_eq!(entered, admitted);
        if admitted {
            let returned = if op & 128 != 0 {
                Err(mark)
            } else {
                Ok(end - start)
            };
            assert_eq!(result, Ok(returned));
        } else {
            assert_eq!(result, Err(Error::CapacityExceeded));
        }
    }
    // A dense grant must safely bridge every gap and restore its prefix for reuse.
    for _ in 0..2 {
        workspace
            .with_bytes(cap, |bytes| {
                assert_eq!(bytes, model);
                bytes.fill(0x5a);
            })
            .unwrap();
    }
    // Impossible layouts are still lazy for valid empty loans.
    let huge = Workspace::new(usize::MAX);
    huge.with_range(usize::MAX..usize::MAX, |b| assert!(b.is_empty()))
        .unwrap();
    assert_eq!(
        huge.with_bytes(1, |_| panic!("impossible layout")),
        Err(Error::SizeOverflow)
    );
}
