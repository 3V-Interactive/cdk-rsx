//! Native cross-check for the explicit payload ledger, without changing
//! the installed allocator. Scope counts to the calling test thread.
use super::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static COUNT: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}

struct Counting;

#[global_allocator]
static ALLOCATOR: Counting = Counting;

// SAFETY: bookkeeping does not allocate and requests are passed to System
// unchanged. Default realloc and alloc_zeroed go through alloc.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|count| {
            if let Some((calls, bytes)) = count.get() {
                count.set(Some((calls + 1, bytes + layout.size())));
            }
        });
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
}

fn counted<T>(f: impl FnOnce() -> T) -> (T, (usize, usize)) {
    assert_eq!(COUNT.replace(Some((0, 0))), None);
    let value = f();
    (value, COUNT.take().unwrap())
}

#[test]
fn payload_allocations() {
    // Both batch shapes use the exact same row type, fixed-width envelope
    // and two byte columns. Exclude generation, root, stable I/O and reply.
    let mut keys = Vec::new();
    let mut packets = Vec::new();
    let mut signatures = Vec::new();
    for i in 0..MAX as u8 {
        let pair = ml::keygen_from_seed(&[i; 32]);
        let intent = Intent {
            deployment: [41; 32],
            account: [i; 32],
            nonce: 0,
            deadline: u64::MAX,
            actions: std::array::from_fn(|_| Action {
                side: false,
                price: 100,
                quantity: 7,
            }),
        };
        let payload = wire::encode(&intent, LIMITS).unwrap();
        let mut env = [0; ENVELOPE];
        env[0] = i;
        env[1] = payload.len().try_into().unwrap();
        env[2..2 + payload.len()].copy_from_slice(&payload);
        let sig = pair
            .secret
            .sign_deterministic(blake3::hash(&env).as_bytes(), CONTEXT)
            .unwrap();
        keys.push(*pair.public.as_bytes());
        packets.push(env);
        signatures.push(sig);
    }
    let message = wire::encode(
        &(
            ByteBuf::from(packets.as_flattened()),
            ByteBuf::from(signatures.as_flattened()),
        ),
        REQUEST,
    )
    .unwrap();
    let (frame, alloc) = counted(|| message.clone());
    assert_eq!(alloc, (1, message.len()));
    let (owned, alloc) = counted(|| wire::decode::<(ByteBuf, ByteBuf)>(&frame, REQUEST).unwrap());
    assert_eq!(alloc, (2, MAX * (ENVELOPE + ml::SIGNATURE_BYTES)));
    let (borrowed, alloc) = counted(|| wire::decode::<(&[u8], &[u8])>(&frame, REQUEST).unwrap());
    assert_eq!(alloc, (0, 0));
    assert_eq!(borrowed, (owned.0.as_ref(), owned.1.as_ref()));
    let input = Workspace::new(FRAME);
    for expected in [(1, FRAME), (0, 0)] {
        let (_, alloc) = counted(|| {
            input
                .with_bytes(frame.len(), |buf| buf.copy_from_slice(&frame))
                .unwrap()
        });
        assert_eq!(alloc, expected);
    }
    let (rows, alloc) = counted(|| open(&keys, &packets).unwrap());
    assert_eq!(alloc, (1, MAX * size_of::<Entry>()));
    for expected in [(1, 65536), (0, 0)] {
        let (valid, alloc) = counted(|| verify(&keys, &rows, &signatures, &mut Report::default()));
        assert!(valid);
        assert_eq!(alloc, expected);
    }
    let mut r = Report::default();
    let mut state = State::default();
    let (_, alloc) = counted(|| history::record(&mut state, &rows, &mut r));
    assert_eq!(
        alloc,
        (2, r.raw as usize + history::capacity(r.raw as usize))
    );
    let expected_hash = state.last_hash;
    state.reuse = true;
    for expected in [(2, 2 * 65536), (0, 0)] {
        let (_, alloc) = counted(|| history::record(&mut state, &rows, &mut r));
        assert_eq!(state.last_hash, expected_hash);
        assert_eq!(alloc, expected);
    }
}
