//! Test-only host bindings for a dedicated worker with locked OPFS handles.
//! No export accepts a seed, message, leaf, key or signature buffer.
use crate::protocol::{Error, Event, Exclusive, File, MAX_LOG, Result, deliver, provision};
use crate::{bench, generate};
use zeroize::Zeroizing;

#[link(wasm_import_module = "fixture")]
unsafe extern "C" {
    fn length(file: File) -> usize;
    fn read(file: File, dst: *mut u8, len: usize) -> usize;
    fn persist(file: File, src: *const u8, len: usize) -> usize;
    fn print(src: *const u8, len: usize);
    fn clock() -> f64;
}

struct Worker;
impl Exclusive for Worker {
    fn read(&mut self, file: File) -> Result<Vec<u8>> {
        // SAFETY: the trusted worker host reads only the two locked files.
        let len = unsafe { length(file) };
        if len > MAX_LOG {
            return Err(Error::Untrusted);
        }
        let mut bytes = vec![0; len];
        // SAFETY: the synchronous host writes at most len bytes without re-entry.
        if unsafe { read(file, bytes.as_mut_ptr(), len) } != len {
            return Err(Error::Untrusted);
        }
        Ok(bytes)
    }

    fn persist(&mut self, file: File, data: &[u8]) -> Result<()> {
        // SAFETY: the host synchronously consumes this slice, then flushes.
        if unsafe { persist(file, data.as_ptr(), data.len()) } != data.len() {
            return Err(Error::Untrusted);
        }
        Ok(())
    }
}

#[unsafe(no_mangle)]
extern "C" fn measure(case: usize) {
    bench::known_answer();
    // SAFETY: the clock has no memory effects. The host copies the report
    // within this call and does not retain its pointer.
    let result = bench::profile(&mut Worker, bench::CASES[case], || unsafe { clock() });
    unsafe { print(result.as_ptr(), result.len()) };
}

// Two requests can succeed on this test tree. The JS caller checks
// sign vs replay separately and compares exact persisted bytes across tabs.
#[unsafe(no_mangle)]
extern "C" fn contention(case: u32) -> u32 {
    let key = generate(Zeroizing::new([0xab; 32]), 0, 1);
    if case == 0 {
        provision(&mut Worker, &key).unwrap();
        return 0;
    }
    let id = match case {
        1 | 2 => 1,
        3 => 2,
        4 => 3,
        _ => unreachable!(),
    };
    let mut signed = false;
    let result = deliver(&mut Worker, &key, id, &bench::message(case.into()), |e| {
        signed |= matches!(e, Event::Signing(_));
        Ok(())
    });
    match result {
        Ok(sig) => u32::from(sig[0]) + if signed { 10 } else { 20 },
        Err(Error::Conflict) if !signed => 30,
        Err(Error::Exhausted) if !signed => 31,
        Err(Error::Untrusted) if !signed => 40,
        _ => unreachable!(),
    }
}
