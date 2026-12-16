//! A finite ordered log with one (possibly empty) archive interval. Only the
//! fair suffix of the history promises delivery and advancing acknowledgements.
//! The first five bytes select length, archive start and length, page size and
//! request limit. Each of up to 24 polls uses one byte. Bits 0..4 reverse a
//! batch, fail archive calls, supersede the poll, report an application error
//! and reopen Store. Bits 5..7 choose a leading prefix to acknowledge.
use crate::input::Input;
use cdk_rsx_rechain::{
    ReadDecision, RecordContract, block,
    reader::{Error, Limits, Poll, ReadResult, Reader, Start, memory},
    wire,
};
use cdk_rsx_store::{Actor, MemoryKey, Store};
use ic_principal::Principal;
use std::{ops::Range, rc::Rc};

struct Root;
cdk_rsx_store::module_children! { struct Children {
    reader: cdk_rsx_store::ChildSlot<memory::Memory>,
} }
// SAFETY: this test owns a single fresh root with a single Reader child. Its
// private key is never used with a different layout or a different root type.
unsafe impl cdk_rsx_store::ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = [111; 32];
    fn physical_contract() -> [u8; 32] {
        [112; 32]
    }
}
const KEY: MemoryKey<Root> = unsafe { MemoryKey::new() };
const GENESIS: block::Hash = [7; 32];
const CHAIN: u8 = 7;
const CONTRACT: RecordContract = RecordContract::IDENTITY;
fn source() -> Principal {
    Principal::from_slice(&[1])
}
fn archive() -> Principal {
    Principal::from_slice(&[2])
}

fn bind(actor: &Actor<Root>, limits: Limits) -> Rc<Reader> {
    actor
        .read(|cx, root| {
            Ok(Reader::bind(
                cx,
                root.children(cx, &KEY)?.reader.reference(cx)?.unwrap(),
                source(),
                GENESIS,
                CHAIN,
                CONTRACT,
                limits,
            )
            .unwrap())
        })
        .unwrap()
}

struct History {
    log: Vec<wire::ServiceBlock>,
    archived: Range<usize>,
    page: usize,
    limits: Limits,
}

#[derive(Default)]
struct Observed {
    zero_ack_reopen: bool,
    local_gap: bool,
    reversed: bool,
    archive_failure: bool,
    superseded: bool,
    partial_error: bool,
}

impl History {
    fn new(input: &mut Input<'_>) -> Self {
        let n = 1 + input.byte() as usize % 12;
        let start = input.byte() as usize % n;
        let archived = start..start + input.byte() as usize % (n - start + 1);
        let page = 1 + input.byte() as usize % n;
        let limits = Limits {
            max_requests: 1 + u32::from(input.byte() % 4),
            max_blocks: n as u32,
            max_redirect_depth: 1,
        };
        let mut parent = None;
        let log = (0..n as u64)
            .map(|index| {
                let block = block::Block {
                    header: block::RecordHeader {
                        format: block::RECORD_FORMAT,
                        context: block::RecordContext {
                            source: source(),
                            genesis: GENESIS,
                            chain: CHAIN,
                            index,
                            phash: parent,
                            committed_at_ns: index + 1,
                            contract: CONTRACT,
                            blinding_epoch: 0,
                        },
                        read_policy: vec![],
                    },
                    payload: block::encode(&index).unwrap(),
                    opening: [0; 32],
                };
                parent = Some(block.hash());
                wire::ServiceBlock {
                    id: index.into(),
                    block: block.read_view(ReadDecision::Original),
                }
            })
            .collect();
        Self {
            log,
            archived,
            page,
            limits,
        }
    }

    /// Derive the available prefix from rows actually sent, independently of
    /// the Reader's route plan. The log is small enough to fit in one assembly.
    fn serve(&self, poll: &mut Poll, next: usize, flags: u8, observed: &mut Observed) -> usize {
        let mut delivered = vec![false; self.log.len()];
        let mut issued = 0;
        loop {
            let mut batch = Vec::new();
            while let Some(request) = poll.next_request() {
                issued += 1;
                assert!(issued <= self.limits.max_requests);
                batch.push(request);
            }
            assert_eq!(poll.outstanding_requests(), batch.len());
            if batch.is_empty() {
                break;
            }
            if flags & 1 != 0 {
                observed.reversed |= batch.len() > 1;
                batch.reverse();
            }
            for request in batch {
                let start = request.range().start as usize;
                let end = (start + request.range().length as usize).min(self.log.len());
                assert!(start >= next && start < end);
                let local = request.callback().principal == source();
                let mut archived_blocks = Vec::new();
                if local {
                    observed.local_gap |= observed.zero_ack_reopen
                        && self.limits.max_requests == 1
                        && start == next
                        && end == self.archived.start
                        && !self.archived.is_empty();
                    let first = start.max(self.archived.start);
                    let last = end.min(self.archived.end);
                    if first < last {
                        archived_blocks.push(wire::ArchivedBlocks {
                            chain: CHAIN,
                            args: vec![wire::TransactionRange {
                                start: (first as u64).into(),
                                length: ((last - first) as u64).into(),
                            }],
                            callback: wire::GetBlocksFn::new(archive(), "get_blocks".into()),
                        });
                    }
                } else {
                    assert_eq!(request.callback().principal, archive());
                    assert!(self.archived.contains(&start) && end <= self.archived.end);
                    if flags & 2 != 0 {
                        poll.fail(request).unwrap();
                        observed.archive_failure = true;
                        continue;
                    }
                }
                let blocks = (start..end)
                    .filter(|id| self.archived.contains(id) != local)
                    .take(self.page)
                    .map(|id| {
                        delivered[id] = true;
                        self.log[id].clone()
                    })
                    .collect();
                poll.accept(
                    request,
                    Ok(wire::GetBlocksResult {
                        chain: CHAIN,
                        log_length: (self.log.len() as u64).into(),
                        blocks,
                        archived_blocks,
                    }),
                )
                .unwrap();
            }
        }
        delivered[next..].iter().take_while(|&&sent| sent).count()
    }
}

pub fn run(data: &[u8]) {
    exercise(data);
}

pub fn check_seed(file: &str, data: &[u8]) {
    let seen = exercise(data);
    match file {
        "local_gap.hex" => assert!(seen.local_gap, "expected a local gap after reopening"),
        "reordered_resume.hex" => assert!(
            seen.partial_error
                && seen.reversed
                && seen.superseded
                && seen.archive_failure
                && seen.zero_ack_reopen,
            "incomplete Reader resume schedule"
        ),
        _ => panic!("unknown Reader regression seed"),
    }
}

fn exercise(data: &[u8]) -> Observed {
    let mut observed = Observed::default();
    let mut input = Input::new(data);
    let history = History::new(&mut input);
    let store = Store::default();
    let mut actor = store
        .install(&KEY, |cx| {
            let root = cx.create(&KEY, ())?;
            root.reference().children(cx, &KEY)?.reader.attach(
                cx,
                memory::new(cx, source(), GENESIS, CHAIN, CONTRACT, Start::At(0)).unwrap(),
            )?;
            Ok(root)
        })
        .unwrap();
    let mut reader = bind(&actor, history.limits);
    let mut next = 0usize;
    let mut steps = (0..24)
        .map_while(|_| input.next())
        .map(Some)
        .chain(std::iter::repeat_n(None, 2 * history.log.len() + 1));
    while next < history.log.len() {
        let step = steps.next().expect("fair Reader drain stalled");
        let flags = step.unwrap_or(0);
        let cursor = || {
            actor
                .read(|cx, _| Ok(reader.view(cx).cursor().unwrap()))
                .unwrap()
        };
        let before = cursor();
        let mut poll = actor
            .with(|cx, _| Ok(reader.view(cx).begin().unwrap()))
            .unwrap();
        let supplied = history.serve(&mut poll, next, flags, &mut observed);
        if flags & 4 != 0 {
            actor
                .with(|cx, _| Ok(reader.view(cx).begin().unwrap()))
                .unwrap();
            let result = actor
                .with(|cx, _| {
                    Ok(reader
                        .view(cx)
                        .apply::<u64, ()>(poll, |_, _| panic!("superseded poll delivered rows"))
                        .unwrap())
                })
                .unwrap();
            assert_eq!(result, Err(Error::StalePoll));
            assert_eq!(cursor(), before);
            observed.superseded = true;
        } else {
            let accepted = if step.is_none() {
                supplied
            } else {
                (flags >> 5) as usize % (supplied + 1)
            };
            let error = flags & 8 != 0 && supplied > 0;
            let mut invoked = false;
            let applied = actor
                .with(|cx, _| {
                    Ok(reader
                        .view(cx)
                        .apply(poll, |rows: &[u64], first| {
                            invoked = true;
                            assert_eq!(first, next as u64);
                            assert!(
                                rows.iter()
                                    .copied()
                                    .eq(next as u64..(next + supplied) as u64)
                            );
                            if error {
                                ReadResult::Err {
                                    accepted: accepted as u32,
                                    error: (),
                                }
                            } else {
                                ReadResult::Ok(accepted as u32)
                            }
                        })
                        .unwrap())
                })
                .unwrap()
                .unwrap();
            assert_eq!(invoked, supplied != 0);
            assert_eq!(applied.first, next as u64);
            assert_eq!(applied.supplied, supplied as u32);
            assert_eq!(applied.accepted, accepted as u32);
            assert_eq!(applied.error.is_some(), error);
            observed.partial_error |= error && accepted > 0 && accepted < supplied;
            observed.zero_ack_reopen |= supplied > 0 && accepted == 0 && flags & 16 != 0;
            next += accepted;
            assert_eq!(applied.next, next as u64);
        }
        if flags & 16 != 0 {
            drop(reader);
            drop(actor);
            actor = store.open(&KEY).unwrap();
            reader = bind(&actor, history.limits);
        }
        let saved = actor
            .read(|cx, _| Ok(reader.view(cx).cursor().unwrap()))
            .unwrap();
        assert_eq!(saved.next, next as u64);
        assert_eq!(
            saved.hash,
            history.log[..next].last().map(|row| row.block.hash())
        );
    }
    observed
}
