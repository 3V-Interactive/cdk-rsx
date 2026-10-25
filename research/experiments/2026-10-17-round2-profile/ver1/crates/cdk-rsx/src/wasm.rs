use crate::lease::Lease;
use candid::utils::{ArgumentDecoder, ArgumentEncoder};
use cdk_rsx_platform::{RetainedMemory, StableMemory};
use cdk_rsx_store::Store;
use cdk_rsx_store::memory::HybridMemory;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::AtomicBool;

static STORE_OPEN: AtomicBool = AtomicBool::new(false);

// Runtime state is reset by the checked binary-startup profile. Between calls,
// keep the Store and its bounded metadata-location caches beside the bindings.
// Neither application payloads nor a live Store borrow are cached here.
std::thread_local! {
    static STORE: core::cell::RefCell<Option<Store<CanisterMemory>>> = const {
        core::cell::RefCell::new(None)
    };
}

use crate::api::trap;
/// The paired physical arenas managed by the canister's single store.
pub type CanisterMemory = HybridMemory<RetainedMemory, StableMemory>;

/// A store opened exclusively for the current synchronous entrypoint.
///
/// Its guard prevents two safe acquisitions from aliasing either memory domain.
/// Dropping it releases only the runtime capability: persisted data remains.
#[must_not_suspend = "release Store access before awaiting; use root::read or root::with scopes"]
pub struct HostedStore {
    store: Option<Store<CanisterMemory>>,
    // Drop returns the Store before this field releases exclusive access.
    _lease: Lease<'static>,
}

impl Deref for HostedStore {
    type Target = Store<CanisterMemory>;

    fn deref(&self) -> &Self::Target {
        self.store.as_ref().expect("hosted Store is present")
    }
}

impl DerefMut for HostedStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.store.as_mut().expect("hosted Store is present")
    }
}

impl Drop for HostedStore {
    fn drop(&mut self) {
        STORE.with_borrow_mut(|slot| *slot = self.store.take());
    }
}

fn acquire() -> Lease<'static> {
    Lease::acquire(&STORE_OPEN).unwrap_or_else(|| trap("canister store already open"))
}

fn configure(store: Store<CanisterMemory>, lease: Lease<'static>) -> HostedStore {
    HostedStore {
        store: Some(store),
        _lease: lease,
    }
}

/// Format a fresh store over both memory domains. Call only from
/// `canister_init`, then create the application's root. An existing retained
/// anchor or nonempty stable memory is rejected.
pub fn initialize() -> HostedStore {
    let lease = acquire();
    if STORE.with_borrow(Option::is_some) {
        trap("canister Store is already initialized");
    }
    // Safety: the checked final artifact reserves this arena exclusively; the
    // lease prevents another live safe acquisition through this host library
    // and owns the entire stable address space for the same lifetime.
    let retained = checked(unsafe { RetainedMemory::initialize() });
    // SAFETY: the same live host lease exclusively owns the stable address space.
    let stable = unsafe { StableMemory::acquire() };
    let backing = HybridMemory::new(retained, stable);
    configure(checked(Store::format(backing)), lease)
}

/// Acquire the installed Store. Startup validates and opens the saved image;
/// subsequent scopes reuse that Store until the next binary startup. Missing or
/// mismatched anchors, wrong retained profiles and corrupt stores trap; never
/// reformat. The whole graph requires a keep-memory upgrade because its root,
/// catalog and allocation metadata are retained, including stable objects.
pub fn reopen() -> HostedStore {
    let lease = acquire();
    if let Some(store) = STORE.with_borrow_mut(Option::take) {
        return configure(store, lease);
    }
    // Safety: as in initialize, the lease grants exclusive arena access for the
    // full HostedStore lifetime, and the build profile fixes its address range.
    // The same capability exclusively owns stable memory as well.
    let retained = checked(unsafe { RetainedMemory::reopen() });
    // SAFETY: the same live host lease exclusively owns the stable address space.
    let stable = unsafe { StableMemory::acquire() };
    let backing = HybridMemory::new(retained, stable);
    configure(checked(Store::open(backing)), lease)
}

/// Trap on a rejected persistence operation. A trap rolls the entire IC update
/// back, including any earlier successful Store write scopes in that message.
pub fn checked<T>(result: cdk_rsx_store::Result<T>) -> T {
    result.unwrap_or_else(|error| trap(format!("memory operation rejected: {error}")))
}

/// Read and decode an owned Candid argument tuple. The envelope is checked
/// before allocating or copying the ingress payload.
pub fn bounded_arg_data() -> Vec<u8> {
    if cdk_rsx_sys::msg_arg_data_size() > crate::MAX_ARGUMENT_BYTES {
        trap("argument exceeds 128 KiB envelope limit");
    }
    crate::api::msg_arg_data()
}

pub fn argument<T: for<'a> ArgumentDecoder<'a>>() -> T {
    crate::decode_arguments(&bounded_arg_data())
        .unwrap_or_else(|_| trap("invalid or excessive Candid arguments"))
}

/// Send an ordinary Candid reply tuple. The applications bound result sizes
/// before calling this encoder; this also enforces the final byte envelope.
pub fn reply<T: ArgumentEncoder>(values: T) {
    let bytes = crate::encode_reply(values).unwrap_or_else(|_| trap("Candid reply rejected"));
    crate::api::msg_reply(bytes);
}

/// Run synchronous storage work; the borrowed store cannot escape this scope.
pub fn with_store<R>(f: impl FnOnce(&mut Store<CanisterMemory>) -> R) -> R {
    let mut store = reopen();
    f(&mut store)
}

pub(crate) fn assert_store_released() {
    if STORE_OPEN.load(core::sync::atomic::Ordering::Acquire) {
        trap("release Store access before making an inter-canister call");
    }
}

/// Generated pre-upgrade gate. An outstanding callback belongs to the old binary.
#[doc(hidden)]
pub fn assert_upgrade_ready() {
    assert_store_released();
    if !crate::call::callbacks_drained() || !cdk_rsx_executor::is_idle() {
        trap(
            "cdk-rsx upgrade requires drained callbacks and async tasks; stop/drain before upgrading",
        );
    }
}

/// Access Store without exposing its mutation capability.
pub fn read_store<R>(f: impl FnOnce(&Store<CanisterMemory>) -> R) -> R {
    let store = reopen();
    f(&store)
}

/// Defense at the SDK boundary; generated query views additionally reject writes at build time.
#[doc(hidden)]
pub fn assert_storage_update() {
    if cdk_rsx_executor::is_query_context() {
        trap("query cannot acquire mutable storage access");
    }
}

/// Owned allocation and capacity counters; call outside a root access scope.
pub fn storage_statistics() -> cdk_rsx_store::Result<(
    cdk_rsx_store::storage::Stats,
    cdk_rsx_store::storage::StorageStats,
    cdk_rsx_store::storage::StorageStats,
)> {
    read_store(|store| {
        Ok((
            store.stats()?,
            store.storage_stats(cdk_rsx_store::Storage::Retained)?,
            store.storage_stats(cdk_rsx_store::Storage::Stable)?,
        ))
    })
}
