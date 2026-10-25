//! Diagnostic provider counters. They observe only an active controller turn;
//! no decoded data or stable bytes are retained by the observer.
//! A turn is a synchronous subset of one IC execution, not a complete-message
//! observer. `hylix-page-reuse` adds bounded absolute 64-KiB range counts below
//! the Arena working cache and 4-KiB read/write history within that interval;
//! these observations do not establish IC page fees or mapping bypass eligibility.
use cdk_rsx_platform::memory::Memory;
use cdk_rsx_engine_hylix::{Block, Result, Storage};
use std::cell::{Cell, RefCell};

#[cfg(feature = "hylix-page-reuse")]
mod page_reuse;

#[derive(Default)]
struct Counts {
    start: u64,
    values: [u64; 15],
    #[cfg(feature = "hylix-page-reuse")]
    turn: u32,
    #[cfg(feature = "hylix-page-reuse")]
    regions: page_reuse::Regions,
}
thread_local! {
    static COUNTS:RefCell<Option<Counts>>=const {RefCell::new(None)};
    static TURNS:Cell<u32>=const {Cell::new(0)};
}
fn clock() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
pub struct Turn;
impl Drop for Turn {
    fn drop(&mut self) {
        finish();
    }
}
#[inline]
fn count(index: usize, bytes: usize) {
    COUNTS.with_borrow_mut(|slot| {
        if let Some(counts) = slot {
            counts.values[index] += 1;
            if bytes != 0 {
                counts.values[index + 1] += bytes as u64;
            }
        }
    });
}
pub fn begin() -> Turn {
    COUNTS.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        let turn = TURNS.with(|turns| {
            let n = turns.get();
            turns.set(n.saturating_add(1));
            n
        });
        if turn < 16 {
            *slot = Some(Counts {
                start: clock(),
                #[cfg(feature = "hylix-page-reuse")]
                turn,
                ..Counts::default()
            });
        }
    });
    Turn
}
fn finish() {
    let Some(counts) = COUNTS.with_borrow_mut(Option::take) else {
        return;
    };
    if std::thread::panicking() {
        return;
    }
    let instructions = clock() - counts.start;
    #[cfg(feature = "hylix-page-reuse")]
    cdk_rsx::api::debug_print(
        counts
            .regions
            .json(counts.turn, instructions, &counts.values),
    );
    #[cfg(not(feature = "hylix-page-reuse"))]
    cdk_rsx::api::debug_print(format!(
        "stable-turn instructions={} storage_reads={} storage_read_bytes={} storage_writes={} storage_write_bytes={} api_reads={} api_read_bytes={} api_writes={} api_write_bytes={} allocations={} allocated_bytes={} frees={} resizes={} lengths={} growths={} grown_pages={}",
        instructions,
        counts.values[0],
        counts.values[1],
        counts.values[2],
        counts.values[3],
        counts.values[4],
        counts.values[5],
        counts.values[6],
        counts.values[7],
        counts.values[8],
        counts.values[9],
        counts.values[10],
        counts.values[11],
        counts.values[12],
        counts.values[13],
        counts.values[14]
    ));
}

pub struct CountedMemory<M>(pub M);
// SAFETY: this wrapper forwards the exclusive byte capability and adds only
// counters; it has no way to mutate backing bytes through an external alias.
unsafe impl<M: Memory> Memory for CountedMemory<M> {
    fn abort(&self, error: cdk_rsx_platform::memory::MemoryError) -> ! {
        self.0.abort(error)
    }
    fn len(&self) -> u64 {
        self.0.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        count(
            13,
            len.saturating_sub(self.0.len()).div_ceil(65536) as usize,
        );
        self.0.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.0.read(at, out)?;
        count(4, out.len());
        #[cfg(feature = "hylix-page-reuse")]
        COUNTS.with_borrow_mut(|slot| {
            if let Some(counts) = slot {
                counts.regions.read(at, out.len());
            }
        });
        Ok(())
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.0.write(at, bytes)?;
        count(6, bytes.len());
        #[cfg(feature = "hylix-page-reuse")]
        COUNTS.with_borrow_mut(|slot| {
            if let Some(counts) = slot {
                counts.regions.write(at, bytes.len());
            }
        });
        Ok(())
    }
}

#[cfg(all(test, feature = "hylix-page-reuse"))]
#[path = "profile_tests.rs"]
mod tests;
pub struct CountedStorage<S>(pub S);
impl<S: Storage> Storage for CountedStorage<S> {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.0.frame_begin(writable)
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        self.0.frame_finish()
    }
    fn frame_discard(&self) {
        self.0.frame_discard();
    }

    fn allocate(&mut self, len: u64) -> Result<Block> {
        count(8, len as usize);
        self.0.allocate(len)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        count(10, 0);
        self.0.deallocate(block)
    }
    fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
        count(11, 0);
        self.0.resize(block, len)
    }
    fn len(&self, block: Block) -> Result<u64> {
        count(12, 0);
        self.0.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        count(0, out.len());
        self.0.read(block, at, out)
    }
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        count(0, len);
        self.0.read_with(block, at, len, visit)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        count(2, bytes.len());
        self.0.write(block, at, bytes)
    }
}
