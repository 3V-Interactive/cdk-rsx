//! Freestanding wasm32 test exports. Only the diagnostic embeds public fixtures.
use lean_vm_verifier::{Error, Opening, Verifier};
use std::cell::OnceCell;

thread_local! {
    static PROGRAM: OnceCell<Verifier> = const { OnceCell::new() };
}

macro_rules! fixture {
    ($file:literal) => {
        include_bytes!(concat!(env!("FIXTURES"), "/", $file))
    };
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare() {
    let v = Verifier::prepare(fixture!("guest.deflate")).unwrap();
    PROGRAM.with(|program| assert!(program.set(v).is_ok()));
}

#[unsafe(no_mangle)]
pub extern "C" fn verify(case: u32, scratch: u32) {
    let one = fixture!("1/expected.bin");
    let two = fixture!("2/expected.bin");
    let proof = fixture!("1/proof.bin");
    let (claims, bytes, expected): (&[u8], &[u8], _) = match case {
        0 => (one, proof, Ok(())),
        1 => (two, fixture!("recursive.bin"), Ok(())),
        2 => (one, fixture!("false-value.bin"), Err(Error::Deferred)),
        3 => (one, &proof[..8], Err(Error::Shape)),
        4 => (two, proof, Err(Error::Execution)),
        5 => (
            fixture!("100/expected.bin"),
            fixture!("100/proof.bin"),
            Ok(()),
        ),
        _ => unreachable!(),
    };
    PROGRAM.with(|program| {
        let v = program.get().unwrap();
        if scratch != 0 {
            let mut dirty = vec![0xa5; Opening::BYTES + Opening::ALIGN];
            let offset = dirty.as_ptr().align_offset(Opening::ALIGN);
            let mut table = Opening::from_bytes(&mut dirty[offset..][..Opening::BYTES]).unwrap();
            assert_eq!(v.verify_with(claims, bytes, Some(&mut table)), expected);
        } else {
            assert_eq!(v.verify(claims, bytes), expected);
        }
    });
}
