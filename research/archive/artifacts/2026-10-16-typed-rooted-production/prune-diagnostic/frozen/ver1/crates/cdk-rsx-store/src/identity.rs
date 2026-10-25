//! Persistent image identities and store-issued resource handles.
//!
//! An image identity is retained on reopen and on byte-for-byte snapshot copies.
//! A snapshot is the same logical image, not a separately writable fork. There is
//! no rekey/import operation in V1. Identities distinguish independent stores;
//! they are not an authentication mechanism for untrusted serialized input.

/// Identity of one persistent image within its host's address-space authority.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StoreId([u8; 16]);
impl StoreId {
    pub const ENCODED_SIZE: usize = 16;
    /// Backend implementors assign namespaces; applications normally never need this.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0
    }
    pub fn is_nil(self) -> bool {
        self.0 == [0; 16]
    }
}

/// Store-issued durable identity. Slots are allocated automatically and serials
/// prevent a retired slot's old handles from identifying a later occupant.
/// The store qualifier rejects accidental use with another persistent image.
/// Applications receive handles from collection constructors, not slot numbers.
///
/// ```compile_fail
/// use cdk_rsx_store::ResourceId;
/// let manually_assigned = ResourceId { slot: 233, serial: 1 };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceId {
    pub(crate) store: StoreId,
    pub(crate) slot: u64,
    pub(crate) serial: u64,
}
impl ResourceId {
    pub const ENCODED_SIZE: usize = StoreId::ENCODED_SIZE + 16;
    pub(crate) const fn new(store: StoreId, slot: u64, serial: u64) -> Self {
        Self {
            store,
            slot,
            serial,
        }
    }
    pub const fn store_id(self) -> StoreId {
        self.store
    }
    /// Diagnostic slot number; never assign slots in application code.
    pub const fn slot(self) -> u64 {
        self.slot
    }
    pub const fn serial(self) -> u64 {
        self.serial
    }
}
