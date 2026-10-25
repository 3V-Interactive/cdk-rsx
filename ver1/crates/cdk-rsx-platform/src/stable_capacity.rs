//! Physical stable capacity cached for one exclusive adapter lease.

use crate::WASM_PAGE;

#[derive(Debug, PartialEq)]
pub(crate) enum CapacityError {
    Overflow,
    Exhausted,
    LeaseChanged,
}

pub(crate) struct StableCapacity {
    bytes: u64,
}
impl StableCapacity {
    pub(crate) fn new(pages: u64) -> Option<Self> {
        Some(Self {
            bytes: pages.checked_mul(WASM_PAGE as u64)?,
        })
    }
    pub(crate) fn byte_len(&self) -> u64 {
        self.bytes
    }
    pub(crate) fn grow_to(
        &mut self,
        bytes: u64,
        grow: impl FnOnce(u64) -> Option<u64>,
    ) -> Result<(), CapacityError> {
        if bytes <= self.bytes {
            return Ok(());
        }
        let pages = bytes
            .checked_add(WASM_PAGE as u64 - 1)
            .ok_or(CapacityError::Overflow)?
            / WASM_PAGE as u64;
        let capacity = pages
            .checked_mul(WASM_PAGE as u64)
            .ok_or(CapacityError::Overflow)?;
        let previous = self.bytes / WASM_PAGE as u64;
        match grow(pages - previous) {
            None => Err(CapacityError::Exhausted),
            Some(actual) if actual != previous => Err(CapacityError::LeaseChanged),
            Some(_) => {
                self.bytes = capacity;
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquisition_and_growth_cache_capacity() {
        let mut capacity = StableCapacity::new(3).unwrap();
        assert_eq!(capacity.byte_len(), 3 * WASM_PAGE as u64);
        capacity.grow_to(1, |_| panic!("redundant grow")).unwrap();
        capacity
            .grow_to(3 * WASM_PAGE as u64 + 1, |delta| {
                assert_eq!(delta, 1);
                Some(3)
            })
            .unwrap();
        assert_eq!(capacity.byte_len(), 4 * WASM_PAGE as u64);
        capacity
            .grow_to(capacity.byte_len(), |_| panic!("redundant grow"))
            .unwrap();
    }

    #[test]
    fn failed_growth_preserves_capacity_and_can_be_retried() {
        let mut capacity = StableCapacity::new(2).unwrap();
        let request = 10 * WASM_PAGE as u64;
        assert_eq!(
            capacity.grow_to(request, |_| None),
            Err(CapacityError::Exhausted)
        );
        assert_eq!(capacity.byte_len(), 2 * WASM_PAGE as u64);
        assert_eq!(
            capacity.grow_to(request, |_| Some(7)),
            Err(CapacityError::LeaseChanged)
        );
        assert_eq!(capacity.byte_len(), 2 * WASM_PAGE as u64);
        capacity
            .grow_to(request, |delta| {
                assert_eq!(delta, 8);
                Some(2)
            })
            .unwrap();
        assert_eq!(capacity.byte_len(), request);
    }

    #[test]
    fn overflow_never_calls_grow() {
        assert!(StableCapacity::new(u64::MAX).is_none());
        let mut capacity = StableCapacity::new(0).unwrap();
        assert_eq!(
            capacity.grow_to(u64::MAX, |_| panic!("overflow called grow")),
            Err(CapacityError::Overflow)
        );
        assert_eq!(capacity.byte_len(), 0);
    }
}
