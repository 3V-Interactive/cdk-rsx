use super::*;

type Observation = (u8, u64, u8, u64);
const PAGE: u64 = 65_536;
const MAX_PAGES: u64 = u64::MAX / PAGE;

// Independent wide arithmetic: no implementation checked_add/division shortcuts.
fn constructor_matches(pages: u64, bytes: Option<u64>) -> bool {
    let wide = (pages as u128) * (PAGE as u128);
    if wide > u64::MAX as u128 { bytes.is_none() } else { bytes == Some(wide as u64) }
}

fn transition_matches(o: Observation, old: u64, request: u64, response: Option<u64>) -> bool {
    let before = old * PAGE;
    if request <= before { return o == (0, before, 0, 0); }
    let rounded = ((request as u128 + PAGE as u128 - 1) / PAGE as u128) * PAGE as u128;
    if rounded > u64::MAX as u128 { return o == (1, before, 0, 0); }
    let delta = (rounded / PAGE as u128) as u64 - old;
    match response {
        None => o == (2, before, 1, delta),
        Some(actual) if actual != old => o == (3, before, 1, delta),
        Some(_) => o == (0, rounded as u64, 1, delta),
    }
}

fn observe_growth(old: u64, request: u64, response: Option<u64>) -> Observation {
    let mut capacity = StableCapacity::new(old).unwrap();
    let mut calls = 0;
    let mut delta = 0;
    let result = capacity.grow_to(request, |pages| {
        calls += 1;
        delta = pages;
        response
    });
    let tag = match result {
        Ok(()) => 0,
        Err(CapacityError::Overflow) => 1,
        Err(CapacityError::Exhausted) => 2,
        Err(CapacityError::LeaseChanged) => 3,
    };
    (tag, capacity.byte_len(), calls, delta)
}
