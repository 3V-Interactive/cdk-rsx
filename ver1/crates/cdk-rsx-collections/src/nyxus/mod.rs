//! Native persistent heap collections with ordinary Rust container operations.
pub use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};
mod collections;
mod shared;
mod string;
pub use collections::{Box, Map, Queue, Rc, Set, Vec, Weak};
pub use shared::{SHARED_ALLOCATION_RECIPE_SOURCE, SharedSlice, SharedString};
pub use string::{FromUtf8Error, String};
