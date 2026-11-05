// Exact production release prefix; no loop, page-base or bin effect is claimed.
use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn actual_release_live_count_prefix() {
    let mut page = spec::page(kani::any());
    kani::assume(page.live_spans > 0);
    let before = spec::copied(&page);
    let expected_bin = (0..8).rev().find(|&o| before.available & (1 << o) != 0).unwrap_or(8);
    let bin = unsafe { proof_release_live_count(&mut page) };
    assert!(bin == expected_bin);
    assert!(page.live_spans == before.live_spans - 1);
    for i in 0..8 { assert!(page.free[i] == before.free[i]); }
    assert!(page.previous == before.previous && page.next == before.next);
    assert!(page.available == before.available && page.nonempty_words == before.nonempty_words);
    assert!(page.band == before.band);
    kani::cover!(before.live_spans == 1, "last live span reaches zero");
    kani::cover!(before.live_spans == 2, "nonfinal live span remains");
    kani::cover!(before.live_spans == u16::MAX, "maximum live count decrements");
    kani::cover!(bin == 8, "no free bin before release");
    kani::cover!(bin == 0, "minimum free bin before release");
    kani::cover!(bin == 7, "maximum free bin before release");
}

fn three_page_history<const B: usize, const P: usize>() {
    let mut heap = AllocatorHeap::<B,P>::empty();
    let mut a = spec::page([0;8]);
    let mut b = spec::page([0;8]);
    let mut c = spec::page([0;8]);
    a.band = 0; b.band = 0; c.band = 0;
    a.live_spans = 1; b.live_spans = 1; c.live_spans = 1;
    unsafe {
        set_free(&mut a,512,0); set_free(&mut b,512,0); set_free(&mut c,512,0);
        heap.link_page(&mut a,0); heap.link_page(&mut b,0); heap.link_page(&mut c,0);
    }
    let ap = &mut a as *mut _;
    let bp = &mut b as *mut _;
    let cp = &mut c as *mut _;
    assert!(heap.pages[0][0] == cp);
    assert!(c.previous.is_null() && c.next == bp);
    assert!(b.previous == cp && b.next == ap);
    assert!(a.previous == bp && a.next.is_null());
    unsafe { clear_free(&mut c,512,0); set_free(&mut c,512,1); heap.rebin_page(&mut c,0); }
    assert!(heap.pages[0][0] == bp && heap.pages[0][1] == cp);
    assert!(b.previous.is_null() && b.next == ap && a.previous == bp);
    assert!(c.previous.is_null() && c.next.is_null() && c.available == 2);
    unsafe { clear_free(&mut b,512,0); heap.rebin_page(&mut b,0); }
    assert!(heap.pages[0][0] == ap && a.previous.is_null() && a.next.is_null());
    assert!(b.previous.is_null() && b.next == ap); // stale inactive edge retained
    for band in 0..P { for order in 0..8 {
        assert!(heap.pages[band][order] == if band == 0 && order == 0 { ap }
            else if band == 0 && order == 1 { cp } else { ptr::null_mut() });
    }}
    let bin = unsafe { proof_release_live_count(&mut b) };
    assert!(bin == 8 && b.live_spans == 0);
    assert!(a.live_spans == 1 && c.live_spans == 1);
    kani::cover!(heap.pages[0][0] == ap && heap.pages[0][1] == cp,
        "three-page native history retains distinct correct bin heads");
}

#[kani::proof] #[kani::unwind(10)]
fn actual_three_page_bin_history() { three_page_history::<3,2>(); }
#[kani::proof] #[kani::unwind(10)]
fn actual_three_page_heap_history() { three_page_history::<2,1>(); }
