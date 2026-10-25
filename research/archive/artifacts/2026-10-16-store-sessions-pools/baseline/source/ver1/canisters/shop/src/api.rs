//! Owned Candid values. Persistent collection handles never cross this API.
use candid::CandidType;
use serde::Deserialize;

#[derive(CandidType, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct InitArgs {
    /// At most 64 UTF-8 bytes; ordinary application data, not a root identity.
    pub name: String,
    /// At most 80 UTF-8 bytes.
    pub banner: String,
}

#[derive(CandidType, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct AddListing {
    pub id: u64,
    /// At most 64 UTF-8 bytes.
    pub name: String,
    /// Must be positive.
    pub price: u64,
    pub available: u32,
    /// At most 16 KiB. Descriptions live in separate blobs from map search keys.
    pub description: Vec<u8>,
}

#[derive(CandidType, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    pub id: u64,
    pub name: String,
    pub price: u64,
    pub available: u32,
    pub description_bytes: u64,
    pub featured: bool,
}

impl From<crate::ListingView> for Listing {
    fn from(value: crate::ListingView) -> Self {
        Self {
            id: value.id,
            name: value.name,
            price: value.price,
            available: value.available,
            description_bytes: value.description_bytes,
            featured: value.featured,
        }
    }
}
