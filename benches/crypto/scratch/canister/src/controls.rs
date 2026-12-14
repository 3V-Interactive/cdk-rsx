use crate::{MIB, PAGE, Report, clear, counter, digest, lab};
use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_platform::{Memory, WASM_PAGE};

#[cdk_rsx::dto]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Empty,
    Leave,
    Restore,
    OneByte,
    Regions,
    Boundary,
    ClearOnly,
    Stable,
}

#[cfg(target_family = "wasm")]
fn stable() -> impl Memory {
    // SAFETY: this Nyxus-only fixture attaches no Hylix or other stable owner.
    // These synchronous control endpoints are the sole stable users.
    unsafe { cdk_rsx_platform::StableMemory::acquire() }
}

#[cfg(not(target_family = "wasm"))]
fn stable() -> impl Memory {
    cdk_rsx_platform::VecMemory::new()
}

fn range<R>(f: impl FnOnce(&mut [u8]) -> R) -> R {
    lab::with(MIB, MIB, MIB, f)
}

// Same install and setup endpoint before each control, including empty.
#[cdk_rsx::update]
fn prepare(seed_page: bool) -> u64 {
    let mut memory = stable();
    assert_eq!(memory.len(), 0);
    memory.grow_to(MIB as u64).unwrap();
    range(|bytes| {
        bytes.fill(0);
        if seed_page {
            bytes[..PAGE].fill(0xa5);
        }
        bytes.as_ptr().addr() as u64
    })
}

#[cdk_rsx::update]
fn control(case: Control, seed: u8) -> Report {
    assert_ne!(seed, 0);
    range(|bytes| {
        let mut report = Report::new(bytes);
        if case == Control::Empty {
            return report;
        }
        if case == Control::Stable {
            return stable_restore(bytes, seed, &mut stable());
        }
        report.passes = 1;
        if case == Control::ClearOnly {
            report.digest = digest(report.digest, bytes);
        } else {
            report.write(bytes, seed);
        }
        let start = counter();
        let kept = match case {
            Control::Leave => MIB,
            Control::Restore | Control::ClearOnly => {
                clear(bytes);
                0
            }
            Control::OneByte => {
                clear(&mut bytes[1..]);
                1
            }
            Control::Regions => {
                for region in bytes.chunks_exact_mut(WASM_PAGE) {
                    clear(&mut region[1..]);
                }
                MIB / WASM_PAGE
            }
            Control::Boundary => {
                clear(&mut bytes[..PAGE - 1]);
                clear(&mut bytes[PAGE + 1..]);
                2
            }
            _ => unreachable!(),
        };
        report.cleanup_instructions = counter() - start;
        report.cleared = (MIB - kept) as u32;
        report
    })
}

fn stable_restore(bytes: &mut [u8], seed: u8, memory: &mut impl Memory) -> Report {
    let mut report = Report::new(bytes);
    bytes.fill(seed);
    memory.write(0, bytes).unwrap();
    clear(bytes);
    memory.read(0, bytes).unwrap();
    report.digest = digest(report.digest, bytes);
    report.passes = 1;
    report.written = MIB as u32;
    let start = counter();
    clear(bytes);
    memory.write(0, bytes).unwrap();
    report.cleanup_instructions = counter() - start;
    report.cleared = MIB as u32;
    report
}

// Return every committed byte to the host without reconstructing the pattern.
#[cdk_rsx::query(response_limits = cdk_rsx::wire::LARGE_PAYLOAD_LIMITS)]
fn read_control(read_stable: bool) -> ByteBuf {
    if read_stable {
        let mut bytes = vec![0; MIB];
        stable().read(0, &mut bytes).unwrap();
        bytes.into()
    } else {
        range(|bytes| bytes.to_vec().into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_control_hashes_before_restoring_both_ranges() {
        let mut memory = stable();
        memory.grow_to(MIB as u64).unwrap();
        let mut bytes = vec![0; MIB];
        let report = stable_restore(&mut bytes, 19, &mut memory);
        assert!(bytes.iter().all(|&b| b == 0));
        bytes.fill(19);
        assert_eq!(report.digest, digest(crate::INITIAL, &bytes));
        memory.read(0, &mut bytes).unwrap();
        assert!(bytes.iter().all(|&b| b == 0));
    }
}
