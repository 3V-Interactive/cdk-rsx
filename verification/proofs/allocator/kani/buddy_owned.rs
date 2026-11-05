include!("buddy_owned_support.rs");

#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(10))]
pub fn owned_split_heap() { acquire::<2, 1, 6>(); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(10))]
pub fn owned_split_hinted() { acquire::<3, 2, 6>(); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(10))]
pub fn owned_exhaust_heap() { acquire::<2, 1, 7>(); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(10))]
pub fn owned_exhaust_hinted() { acquire::<3, 2, 7>(); }
