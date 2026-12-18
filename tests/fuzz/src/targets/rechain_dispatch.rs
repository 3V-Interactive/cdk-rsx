//! Byte 0 sets the record limit (1..=16). Each of up to 32 pairs chooses a
//! nonce (bits 0..3), debit side (bit 4) and amount (second byte modulo 81).
//! Run the same history through Store and Rechain, then replay only public
//! recorded actions into a fresh Store. No panic is treated as rollback.
use super::store_support::quiescent;
use crate::input::Input;
use cdk_rsx_rechain::{
    Chain, ChainConfig, DispatchError, LibraryError, Limits, ReadContext, Runtime,
    TransactionRange, block, memory, reducer::recorded,
};
use cdk_rsx_store::{
    Access, Actor, Store,
    binding::Memory,
    reducer::{dispatch, pure},
};
use ic_principal::Principal;
use std::rc::Rc;

#[cdk_rsx_store::memory(owner = crate::targets::rechain_dispatch, data = u64, key = BALANCE)]
struct Balance;

cdk_rsx_store::module_memory! {
    owner = crate::targets::rechain_dispatch,
    data = u64,
    dependencies = [];
    struct Root;
    struct Children {
        left: Balance,
        right: Balance,
        history: memory::Memory,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Transfer {
    nonce: u8,
    from_right: bool,
    amount: u8,
}

struct Transfers;
impl Chain for Transfers {
    const ID: u8 = 0;
    type Action = Transfer;
}

type Refusal = DispatchError<&'static str>;
type State = (u64, u64, u64);

fn reserve(seen: &u64, tx: &Transfer) -> Result<u64, &'static str> {
    let bit = 1 << tx.nonce;
    if seen & bit != 0 {
        return Err("duplicate");
    }
    if tx.amount == 0 {
        return Err("empty");
    }
    Ok(seen | bit)
}

fn balance<const RIGHT: bool>(value: &u64, tx: &Transfer) -> Result<u64, &'static str> {
    let amount = u64::from(tx.amount);
    if RIGHT == tx.from_right {
        value.checked_sub(amount).ok_or("insufficient")
    } else {
        Ok(value.checked_add(amount).unwrap())
    }
}

fn apply(value: &mut u64, next: u64) {
    *value = next;
}

struct Book {
    actor: Actor<Root>,
    seen: Memory<Root>,
    left: Memory<Balance>,
    right: Memory<Balance>,
    history: Rc<Runtime>,
}

impl Book {
    fn new(max_local_records: u64) -> Self {
        let config = [ChainConfig::of::<Transfers>(
            "tx",
            "transfers",
            Limits {
                max_local_records,
                ..Limits::default()
            },
        )];
        let actor = Store::default()
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, 0)?;
                let children = root.reference().children(scope, &KEY)?;
                children.left.attach(scope, scope.create(&BALANCE, 64)?)?;
                children.right.attach(scope, scope.create(&BALANCE, 16)?)?;
                children
                    .history
                    .attach(scope, memory::new(scope, &config).unwrap())?;
                drop(children);
                Ok(root)
            })
            .unwrap();
        let (seen, left, right, history) = actor
            .read(|scope, root| {
                let children = root.children(scope, &KEY)?;
                Ok((
                    Memory::bind(root, &KEY),
                    Memory::bind(children.left.reference(scope)?.unwrap(), &BALANCE),
                    Memory::bind(children.right.reference(scope)?.unwrap(), &BALANCE),
                    Runtime::bind(scope, children.history.reference(scope)?.unwrap(), &config)
                        .unwrap(),
                ))
            })
            .unwrap();
        Self {
            actor,
            seen,
            left,
            right,
            history,
        }
    }

    fn state(&self, scope: &impl Access) -> State {
        (
            *self.seen.view(scope).read().unwrap(),
            *self.left.view(scope).read().unwrap(),
            *self.right.view(scope).read().unwrap(),
        )
    }

    fn send(
        &self,
        tx: &Transfer,
        record: Option<(u64, u64)>,
        expected: State,
    ) -> Result<(), Refusal> {
        let result = self
            .actor
            .with(|scope, _| {
                let tree = (
                    pure(self.seen.view(scope), reserve, apply),
                    (
                        pure(self.left.view(scope), balance::<false>, apply),
                        pure(self.right.view(scope), balance::<true>, apply),
                    ),
                );
                let Some((index, now)) = record else {
                    return Ok(dispatch(tx, &tree)?.map_err(DispatchError::App));
                };
                let mut notified = None;
                let response = self
                    .history
                    .view(scope)
                    .dispatch::<Transfers, _>(
                        tx,
                        &recorded::<Transfers, _>(tree),
                        now,
                        |action, id| {
                            assert_eq!(action, tx);
                            assert_eq!(self.state(scope), expected);
                            notified = Some(id);
                            Ok(())
                        },
                    )
                    .unwrap();
                assert_eq!(notified, response.as_ref().ok().copied());
                Ok(response.map(|id| assert_eq!(id, index)))
            })
            .unwrap();
        self.actor
            .read(|scope, _| {
                assert_eq!(self.state(scope), expected);
                let stats = self
                    .history
                    .view(scope)
                    .stats(Transfers::ID)
                    .unwrap()
                    .unwrap();
                let height = record.map_or(0, |(index, _)| index + u64::from(result.is_ok()));
                assert_eq!((stats.next_index, stats.local_records), (height, height));
                assert_eq!(stats.phash.is_some(), height > 0);
                Ok(())
            })
            .unwrap();
        quiescent();
        result
    }

    fn replay(&self, accepted: &[(Transfer, u64, State)]) {
        let (blocks, tip) = self
            .actor
            .read(|scope, _| {
                let history = self.history.view(scope);
                let page = history
                    .get_blocks(
                        Transfers::ID,
                        &[TransactionRange {
                            start: 0,
                            length: 16,
                        }],
                        &ReadContext {
                            caller: Principal::anonymous(),
                            now_ns: 33,
                        },
                    )
                    .unwrap()
                    .unwrap();
                assert_eq!(page.log_length, accepted.len() as u64);
                let stats = history.stats(Transfers::ID).unwrap().unwrap();
                Ok((page.blocks, stats.phash))
            })
            .unwrap();
        assert_eq!(blocks.len(), accepted.len());
        let replay = Self::new(16);
        let mut previous = None;
        for (index, (saved, (tx, now, state))) in blocks.into_iter().zip(accepted).enumerate() {
            let original = saved.block.into_original().unwrap();
            let context = &original.header.context;
            assert_eq!(context.index, index as u64);
            assert_eq!(context.chain, Transfers::ID);
            assert_eq!(context.committed_at_ns, *now);
            assert_eq!(context.phash, previous);
            previous = Some(original.hash());
            assert_eq!(original.payload, block::encode(tx).unwrap());
            let action: Transfer = block::decode(&original.payload).unwrap();
            assert_eq!(action, *tx);
            assert_eq!(replay.send(&action, None, *state), Ok(()));
        }
        assert_eq!(previous, tip);
    }
}

// Independent conservation model: track one signed balance and a list of
// admitted nonces. Only recorded dispatch has a capacity limit.
struct Model {
    left: i16,
    nonces: Vec<u8>,
}

impl Model {
    fn new() -> Self {
        Self {
            left: 64,
            nonces: vec![],
        }
    }

    fn step(&mut self, tx: Transfer, full: bool) -> Result<(), Refusal> {
        if self.nonces.contains(&tx.nonce) {
            return Err(DispatchError::App("duplicate"));
        }
        if tx.amount == 0 {
            return Err(DispatchError::App("empty"));
        }
        let next = self.left + i16::from(tx.amount) * if tx.from_right { 1 } else { -1 };
        if !(0..=80).contains(&next) {
            return Err(DispatchError::App("insufficient"));
        }
        if full {
            return Err(DispatchError::Rechain(LibraryError::StorageFull));
        }
        self.left = next;
        self.nonces.push(tx.nonce);
        Ok(())
    }

    fn state(&self) -> State {
        let mask = self.nonces.iter().map(|nonce| 1u64 << nonce).sum();
        (mask, self.left as u64, (80 - self.left) as u64)
    }
}

fn exercise(data: &[u8]) -> Vec<Result<(), Refusal>> {
    let mut input = Input::new(data);
    let capacity = 1 + u64::from(input.byte() % 16);
    let (local, recorded) = (Book::new(capacity), Book::new(capacity));
    let (mut plain, mut logged) = (Model::new(), Model::new());
    let mut accepted = vec![];
    let mut outcomes = vec![];
    for now in 1..=32 {
        let Some(code) = input.next() else { break };
        let tx = Transfer {
            nonce: code & 15,
            from_right: code & 16 != 0,
            amount: input.byte() % 81,
        };
        let index = accepted.len() as u64;
        let local_result = plain.step(tx, false);
        assert_eq!(local.send(&tx, None, plain.state()), local_result);
        let expected = logged.step(tx, index == capacity);
        let result = recorded.send(&tx, Some((index, now)), logged.state());
        assert_eq!(result, expected);
        if result.is_ok() {
            accepted.push((tx, now, logged.state()));
        }
        outcomes.push(result);
    }
    recorded.replay(&accepted);
    outcomes
}

pub fn run(data: &[u8]) {
    exercise(data);
}

pub fn check_seed(data: &[u8]) {
    assert_eq!(
        exercise(data),
        [
            Err(DispatchError::App("insufficient")),
            Err(DispatchError::App("insufficient")),
            Err(DispatchError::App("empty")),
            Ok(()),
            Err(DispatchError::App("duplicate")),
            Ok(()),
            Err(DispatchError::Rechain(LibraryError::StorageFull)),
        ],
    );
}
