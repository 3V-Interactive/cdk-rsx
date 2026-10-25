//! Transport-size fixture: real typed SDK endpoints and an empty actor root.
//! No business payload padding, collections, async work, or persistent writes.
pub mod echo;
#[cfg(feature = "measure-codecs")]
pub mod measurement;
#[cfg(feature = "measure-queries")]
#[path = "../../query_metrics.rs"]
pub mod query_metrics;
pub mod root;
pub mod api {
    include!(concat!(env!("OUT_DIR"), "/api.rs"));
}
include!(concat!(env!("OUT_DIR"), "/endpoints.rs"));
include!(concat!(env!("OUT_DIR"), "/probes.rs"));
