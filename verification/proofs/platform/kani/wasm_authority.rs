use super::*;
use page_pool::Backing;

fn history<B: Backing>(mut first: B, mut second: B, ensure: fn(u64) -> error::MemoryResult<()>,
                      small: bool) {
    let initial: usize = kani::any();
    let fail_bootstrap: bool = kani::any();
    let fail_first: bool = kani::any();
    let fail_second: bool = kani::any();
    let request_first: usize = kani::any();
    let request_second: usize = kani::any();
    let maximum = if small { 65_535usize } else { 98_304usize };
    let maximum_user = maximum - 256;
    kani::assume(initial <= maximum);
    // One initialization, before all production wrapper calls. In particular,
    // no reset reconstructs the world after a successful or failed operation.
    primitive::initialize(initial, fail_bootstrap);
    let bootstrap = ensure(profile::INITIAL_MEMORY as u64);
    let bootstrap_grows = initial < 481;
    let bootstrap_ok = !bootstrap_grows || !fail_bootstrap;
    assert!(bootstrap.is_ok() == bootstrap_ok);
    let (boot_pages, boot_calls, boot_delta) = primitive::observation();
    assert!(boot_pages == if bootstrap_ok { initial.max(481) } else { initial });
    assert!(boot_calls == usize::from(bootstrap_grows));
    assert!(boot_delta == if bootstrap_grows { 481 - initial } else { 0 });
    kani::cover!(initial == 0 && !bootstrap_ok, "empty bootstrap failure preserves the absent image");
    if !bootstrap_ok { return; }
    assert!(first.pages() == boot_pages - 256);
    assert!(second.pages() == boot_pages - 256);
    assert!(first.control_ptr() == profile::CONTROL_BASE as *mut u8);
    assert!(second.control_ptr() == first.control_ptr());
    let previous = boot_pages - 256;

    primitive::set_failure(fail_first);
    let first_result = first.grow_to(request_first);
    let first_grows = request_first <= maximum_user && request_first > previous;
    let first_ok = request_first <= maximum_user && (!first_grows || !fail_first);
    let after_first = if first_ok { previous.max(request_first) } else { previous };
    assert!(first_result == first_ok);
    // Even a separately created unit receiver must observe the changed world.
    assert!(first.pages() == after_first);
    assert!(second.pages() == after_first);
    let (first_physical, first_calls, first_delta) = primitive::observation();
    assert!(first_physical == after_first + 256);
    assert!(first_calls == boot_calls + usize::from(first_grows));
    assert!(first_delta == if first_grows { request_first - previous } else { boot_delta });

    primitive::set_failure(fail_second);
    let second_result = second.grow_to(request_second);
    let second_grows = request_second <= maximum_user && request_second > after_first;
    let second_ok = request_second <= maximum_user && (!second_grows || !fail_second);
    let after_second = if second_ok { after_first.max(request_second) } else { after_first };
    assert!(second_result == second_ok);
    assert!(first.pages() == after_second);
    assert!(second.pages() == after_second);
    assert!(first.control_ptr() == profile::CONTROL_BASE as *mut u8);
    let (final_physical, final_calls, final_delta) = primitive::observation();
    assert!(final_physical == after_second + 256);
    assert!(final_calls == first_calls + usize::from(second_grows));
    assert!(final_delta == if second_grows { request_second - after_first } else { first_delta });
    assert!(final_physical <= maximum);
    // Repeating the satisfied request through the other receiver cannot grow.
    assert!(first.grow_to(after_second));
    assert!(primitive::observation() == (final_physical, final_calls, final_delta));

    kani::cover!(initial == 0 && !fail_bootstrap, "empty bootstrap exposes the real profile prefix");
    kani::cover!(initial >= 481 && fail_bootstrap, "already exposed bootstrap ignores unused failure");
    kani::cover!(first_grows && first_ok, "first handle grows the shared world");
    kani::cover!(first_grows && !first_ok, "first failed grow preserves both observations");
    kani::cover!(first_grows && !first_ok && second_grows && second_ok,
                 "successful second growth follows failed first growth without reset");
    kani::cover!(first_grows && first_ok && second_grows && !second_ok,
                 "second failure preserves successful first growth");
    kani::cover!(request_first == usize::MAX && !first_result,
                 "multiplication overflow preserves subsequent operations");
    kani::cover!(request_first == 0 && request_second == 0,
                 "redundant requests through distinct handles preserve the world");
    kani::cover!(after_second > after_first,
                 "first handle sees later growth through the second handle");
}

#[kani::proof]
fn wasm32_bootstrap_and_interleaved_growth() {
    history(small::backing(), small::backing(), small::call_ensure, true);
}

#[kani::proof]
fn wasm64_bootstrap_and_interleaved_growth() {
    history(large::backing(), large::backing(), large::call_ensure, false);
}
