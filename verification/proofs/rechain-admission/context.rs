// Fixed-width projections for one configured public chain. The production
// dispatcher, count, retained save and load functions are selected separately.
type BlockId = u64;
type String = &'static str;
type Hash = [u8; 32];
type DispatchResult<E> = core::result::Result<BlockId, DispatchError<E>>;
type Header = [u8; 8];
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RecordContract {
    commitment: CommitmentMode,
    schema: u8,
}

#[derive(Clone, Copy)]
pub struct RecordContext {
    source: u8,
    genesis: u8,
    chain: u8,
    index: u64,
    phash: Option<Hash>,
    committed_at_ns: u64,
    contract: RecordContract,
    blinding_epoch: u64,
}

pub struct RecordHeader {
    format: u16,
    context: RecordContext,
    read_policy: [u8; 1],
}

pub struct RecordedPayload {
    bytes: [u8; 2],
    read_policy: [u8; 1],
}

pub trait Chain {
    const ID: u8;
    type Action;
    const CONTRACT: RecordContract;
    fn record(
        action: &Self::Action,
        context: &RecordContext,
        hook_data: &[u8],
    ) -> core::result::Result<RecordedPayload, String>;
}

impl Chain for Transfers {
    type Action = Tx;
    const ID: u8 = 7;
    const CONTRACT: RecordContract = RecordContract {
        commitment: CommitmentMode::Public,
        schema: 5,
    };

    fn record(
        tx: &Tx,
        context: &RecordContext,
        hook_data: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        if context.index != 0 && hook_data[0] != 0 {
            return Err("denied");
        }
        Ok(RecordedPayload {
            bytes: [!tx.amount, tx.authorized as u8],
            read_policy: [9],
        })
    }
}

mod block {
    use super::{
        CommitmentMode, Hash, Header, RecordHeader, String, settings::MAX_READ_POLICY_BYTES,
    };
    pub struct Block {
        pub header: RecordHeader,
        pub payload: [u8; 2],
        pub opening: Hash,
    }

    // Only public records with small test metadata are admitted. The opaque
    // chain link distinguishes these bodies without a cryptographic claim.
    impl Block {
        pub fn hash(&self) -> Hash {
            [self.payload[0]; 32]
        }
    }

    pub fn encode_header(h: &RecordHeader) -> Result<Header, String> {
        let c = h.context;
        Ok([
            h.format as u8,
            c.source,
            c.genesis,
            c.chain,
            c.index.try_into().unwrap(),
            c.committed_at_ns.try_into().unwrap(),
            c.phash.map_or(0, |p| p[0]),
            h.read_policy[0],
        ])
    }
    pub fn decode_header(bytes: &[u8]) -> Result<Header, String> {
        bytes.try_into().map_err(|_| "header")
    }
    include!("block_items.rs");
}

// These paths must never be reached on the public retained chain.
mod blake3 {
    pub struct Hasher;
    pub fn hash(_: &[u8]) -> Hasher {
        panic!("unexpected blinding")
    }
    impl Hasher {
        pub fn new_keyed(_: &[u8; 32]) -> Self {
            panic!("unexpected blinding")
        }
        pub fn update(&mut self, _: &[u8]) {
            panic!("unexpected blinding")
        }
        pub fn finalize(&self) -> Self {
            panic!("unexpected blinding")
        }
        pub fn as_bytes(&self) -> &[u8; 32] {
            panic!("unexpected blinding")
        }
    }
}

mod certification {
    pub enum Tip {
        Tip { index: u64, hash: super::Hash },
    }
}
mod ic {
    pub fn recorded(_: u8, _: super::certification::Tip, _: u64) {}
}

#[derive(Clone, Copy)]
struct History {
    entries: [Option<memory::v1::StoredBlock>; 2],
    used: usize,
}

impl History {
    fn len(&self) -> usize {
        self.used
    }
    fn get(&self, i: usize) -> Option<&memory::v1::StoredBlock> {
        self.entries.get(i)?.as_ref()
    }
    fn push_back(&mut self, b: memory::v1::StoredBlock) {
        self.entries[self.used] = Some(b);
        self.used += 1;
    }
}

mod memory {
    use super::{Hash, Header, Result};
    pub mod v1 {
        #[derive(Clone, Copy)]
        pub struct StoredBlock {
            pub header: super::Header,
            pub payload: [u8; 2],
            pub opening: super::Hash,
        }
        pub type ChainState = crate::Saved;
    }
    type Vec<T> = [T; 8];
    struct RetainedVec;
    impl RetainedVec {
        fn from_transient<const N: usize>(data: [u8; N]) -> [u8; N] {
            data
        }
    }
    pub struct Record<'a> {
        pub header: Header,
        pub payload: &'a [u8],
        pub opening: Hash,
        pub size: u64,
    }
    include!("memory_items.rs");
}

#[derive(Clone, Copy)]
struct Blinding {
    ready: bool,
    epoch: u64,
    seed: Hash,
}

#[derive(Clone, Copy)]
struct Saved {
    next: u64,
    first: u64,
    local_bytes: u64,
    history: History,
    blinding: Blinding,
    phash: ParentHash,
}

struct Chains(Saved);
impl Chains {
    fn get(&self, id: &u8) -> Option<&Saved> {
        (*id == 7).then_some(&self.0)
    }
    fn get_mut(&mut self, id: &u8) -> Option<&mut Saved> {
        (*id == 7).then_some(&mut self.0)
    }
}
struct DataRows {
    chains: Chains,
}
struct State(RefCell<DataRows>);
impl State {
    fn read(&self) -> Result<Ref<'_, DataRows>> {
        self.0.try_borrow().map_err(|_| Error::Borrowed)
    }
    fn write(&self) -> Result<RefMut<'_, DataRows>> {
        self.0.try_borrow_mut().map_err(|_| Error::Borrowed)
    }
    fn access(&self) {}
}

struct Direct;
impl Direct {
    fn count(&self, _: (), _: u8) -> Result<u64> {
        panic!("unexpected direct count")
    }
    fn append(&self, _: (), _: u8, _: u64, _: &Header, _: &[u8], _: Hash) -> Result<()> {
        panic!("unexpected direct append")
    }
    fn load<'a>(&self, _: (), _: u8, _: u64, _: u64) -> Result<Option<memory::Record<'a>>> {
        panic!("unexpected direct load")
    }
}

#[derive(Clone, Copy)]
struct Config {
    source: u8,
    genesis: u8,
    contract: RecordContract,
    limits: Limits,
    hook_data: [u8; 1],
}
struct Runtime {
    chains: [Option<Config>; 8],
    stable: Option<Direct>,
}
struct View {
    state: State,
    runtime: Runtime,
}

fn abort_on_commit_error(result: Result<()>) {
    if result.is_err() {
        panic!("unexpected post-admission error")
    }
}

const SIZE: u64 = 8 + 2 + 32;

fn chain(record: bool, max_bytes: u64, max_records: u64, fail_hook: bool) -> View {
    let saved = Saved {
        next: 0,
        first: 0,
        local_bytes: 0,
        history: History {
            entries: [None, None],
            used: 0,
        },
        blinding: Blinding {
            ready: false,
            epoch: 0,
            seed: [0; 32],
        },
        phash: ParentHash::default(),
    };
    let mut chains = [None; 8];
    chains[7] = Some(Config {
        source: 11,
        genesis: 13,
        contract: Transfers::CONTRACT,
        limits: Limits {
            record,
            max_local_bytes: max_bytes,
            max_local_records: max_records,
            max_payload_bytes: 2,
        },
        hook_data: [fail_hook as u8],
    });
    View {
        state: State(RefCell::new(DataRows {
            chains: Chains(saved),
        })),
        runtime: Runtime {
            chains,
            stable: None,
        },
    }
}

fn send(
    v: &View,
    row: &RefCell<Row>,
    tx: &Tx,
    time: u64,
    seen: &Cell<Option<(Row, u64, u64, u64)>>,
) -> Result<DispatchResult<u8>> {
    let reducers = recorded::<Transfers, _>(pure(view(row), decide, apply));
    v.dispatch::<Transfers, _>(tx, &reducers, time, |_, block| {
        let state = v.state.read()?;
        let chain = &state.chains.0;
        seen.set(Some((*row.borrow(), block, chain.next, chain.local_bytes)));
        Ok(())
    })
}
