use cdk_rsx_store::collections::log::AppendLog;
use cdk_rsx_store::collections::sequence::{Deque, HistoryRing};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory,
};
use std::collections::VecDeque;

const OWNER: OwnerId = OwnerId(0x54595045);

fn store() -> Result<Store<HybridMemory<VecMemory, VecMemory>>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Idle,
    Running,
    Finished,
}

impl Mode {
    fn at(index: u64) -> Self {
        match index % 3 {
            0 => Self::Idle,
            1 => Self::Running,
            _ => Self::Finished,
        }
    }

    fn tag(self) -> u8 {
        match self {
            Self::Idle => 7,
            Self::Running => 31,
            Self::Finished => 201,
        }
    }
}

impl Codec for Mode {
    const SCHEMA: u64 = 0x545950450001;
    const MAX_SIZE: usize = 1;
    const FIXED_SIZE: Option<usize> = Some(1);
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.push(self.tag());
        Ok(())
    }

    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != 1 {
            return Err(Error::Codec("mode width"));
        }
        out[0] = self.tag();
        Ok(())
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        match bytes {
            [7] => Ok(Self::Idle),
            [31] => Ok(Self::Running),
            [201] => Ok(Self::Finished),
            _ => Err(Error::Codec("mode tag")),
        }
    }
}

/// Deliberately has no fixed or object representation: MAX_SIZE is only a bound.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Variable<const LIMIT: usize>(Vec<u8>);
type SmallVariable = Variable<64>;

impl<const LIMIT: usize> Codec for Variable<LIMIT> {
    const SCHEMA: u64 = 0x545950451000 + LIMIT as u64;
    const MAX_SIZE: usize = LIMIT;
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        if self.0.len() > LIMIT {
            return Err(Error::Codec("variable bound"));
        }
        out.extend_from_slice(&self.0);
        Ok(())
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > LIMIT {
            return Err(Error::Codec("variable bound"));
        }
        Ok(Self(bytes.to_vec()))
    }
}

fn value<const LIMIT: usize>(number: u64) -> Variable<LIMIT> {
    let len = [0, 1, LIMIT, LIMIT / 2, LIMIT - 1][number as usize % 5];
    Variable(
        (0..len)
            .map(|index| (number as u8).wrapping_add(index as u8))
            .collect(),
    )
}

#[test]
fn fixed_enum_bool_and_zero_width_slots_survive_reopen_and_chunk_boundaries() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (modes, flags, units, history, log) = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let modes = Deque::<Mode>::new(w)?;
                let flags = Deque::<bool>::new(w)?;
                let units = Deque::<()>::new(w)?;
                let history = HistoryRing::<Mode>::new(w, 37)?;
                let log = AppendLog::<Mode>::new(w)?;
                for index in 0..160 {
                    modes.push_back(w, Mode::at(index))?;
                    flags.push_front(w, index % 3 == 0)?;
                    units.push_back(w, ())?;
                    assert_eq!(history.push(w, Mode::at(index))?, index);
                    assert_eq!(log.append(w, Mode::at(index))?, index);
                }
                Ok((modes, flags, units, history, log))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            for index in 0..160 {
                assert_eq!(modes.get(r, index)?, Some(Mode::at(index)));
                assert_eq!(flags.get(r, index)?, Some((159 - index) % 3 == 0));
                assert_eq!(units.get(r, index)?, Some(()));
                assert_eq!(log.get(r, index)?, Some(Mode::at(index)));
                assert_eq!(
                    history.get(r, index)?,
                    (index >= 123).then(|| Mode::at(index))
                );
            }
            assert_eq!(
                modes.cursor_at(r, 29)?.read_page(r, 100)?,
                (29..129).map(Mode::at).collect::<Vec<_>>()
            );
            Ok(())
        })?;
        store.write(OWNER, |w| {
            for index in 0..80 {
                assert_eq!(modes.pop_front(w)?, Some(Mode::at(index)));
                assert_eq!(modes.pop_back(w)?, Some(Mode::at(159 - index)));
                assert_eq!(units.pop_front(w)?, Some(()));
                assert_eq!(units.pop_back(w)?, Some(()));
            }
            assert_eq!(modes.pop_back(w)?, None);
            assert_eq!(units.pop_front(w)?, None);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn variable_inline_lengths_survive_mixed_endpoint_reuse() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (queue, ring) = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                Ok((Deque::<SmallVariable>::new(w)?, HistoryRing::new(w, 3)?))
            })
        })?;
        let baseline = store.stats()?.allocated_blocks;
        let mut expected = VecDeque::new();
        for round in 0..4 {
            store.write(OWNER, |w| {
                for index in 0..160 {
                    let item = value::<64>(round * 160 + index);
                    if index % 2 == 0 {
                        queue.push_front(w, item.clone())?;
                        expected.push_front(item);
                    } else {
                        queue.push_back(w, item.clone())?;
                        expected.push_back(item);
                    }
                }
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                assert_eq!(
                    queue.cursor(r)?.read_page(r, 200)?,
                    expected.iter().cloned().collect::<Vec<_>>()
                );
                for index in [0, 15, 16, 31, 32, 63, 64, 159] {
                    assert_eq!(queue.get(r, index)?, expected.get(index as usize).cloned());
                }
                Ok(())
            })?;
            store.write(OWNER, |w| {
                for _ in 0..80 {
                    assert_eq!(queue.pop_back(w)?, expected.pop_back());
                    assert_eq!(queue.pop_front(w)?, expected.pop_front());
                }
                Ok(())
            })?;
            // The separate wide-chunk/index classes retain exactly four blocks;
            // variable external values and excess slabs have all been freed.
            assert_eq!(store.stats()?.allocated_blocks, baseline + 4);
        }
        store.write(OWNER, |w| {
            for index in 0..100 {
                ring.push(w, value::<64>(index))?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(ring.get(r, 96)?, None);
            for index in 97..100 {
                assert_eq!(ring.get(r, index)?, Some(value::<64>(index)));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn cursors_reject_drained_repopulated_and_retired_resources() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let queue = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let queue = Deque::<u64>::new(w)?;
                for index in 0..160 {
                    queue.push_back(w, index)?;
                }
                Ok(queue)
            })
        })?;
        let (mut cursor, mut exhausted) = store.read(OWNER, |r| {
            Ok((queue.cursor_at(r, 31)?, queue.cursor_at(r, 160)?))
        })?;
        store.write(OWNER, |w| {
            assert_eq!(queue.truncate_front(w, 160)?, 160);
            for index in 1000..1160 {
                queue.push_back(w, index)?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |r| cursor.next(r)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |r| exhausted.next(r)),
            Err(Error::StaleCursor)
        );
        let mut retired = store.read(OWNER, |r| queue.cursor(r))?;
        let replacement = store.write(OWNER, |w| {
            queue.retire(w)?;
            while w.reclaim_step(4)? != 0 {}
            w.with_storage(storage, |w| {
                let replacement = Deque::<u64>::new(w)?;
                for index in 2000..2160 {
                    replacement.push_back(w, index)?;
                }
                Ok(replacement)
            })
        })?;
        assert!(store.read(OWNER, |r| retired.next(r)).is_err());
        assert!(store.read(OWNER, |r| queue.get(r, 0)).is_err());
        store.read(OWNER, |r| {
            assert_eq!(
                replacement.cursor(r)?.read_page(r, 160)?,
                (2000..2160).collect::<Vec<_>>()
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn variable_external_log_values_survive_indexed_pruning_and_reuse() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let log = store.write(OWNER, |w| {
            w.with_storage(storage, AppendLog::<Variable<1024>>::new)
        })?;
        let baseline = store.stats()?.allocated_blocks;
        let mut next = 0;
        for _ in 0..3 {
            store.write(OWNER, |w| {
                for _ in 0..1152 {
                    assert_eq!(log.append(w, value::<1024>(next))?, next);
                    next += 1;
                }
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            let first = next - 1152;
            store.read(OWNER, |r| {
                for offset in [0, 15, 16, 31, 32, 511, 512, 1023, 1024, 1151] {
                    assert_eq!(
                        log.get(r, first + offset)?,
                        Some(value::<1024>(first + offset))
                    );
                }
                assert_eq!(
                    log.read_page(r, first + 1000, 100)?.entries,
                    (first + 1000..first + 1100)
                        .map(value::<1024>)
                        .collect::<Vec<_>>()
                );
                Ok(())
            })?;
            let before = next - 53;
            while !store.write(OWNER, |w| Ok(log.prune_before(w, before, 37)?.done))? {}
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                assert_eq!(log.first_position(r)?, before);
                assert_eq!(log.get(r, before - 1)?, None);
                assert_eq!(
                    log.read_page(r, before, 100)?.entries,
                    (before..next).map(value::<1024>).collect::<Vec<_>>()
                );
                Ok(())
            })?;
            store.write(OWNER, |w| {
                assert!(log.prune_before(w, next, 53)?.done);
                assert_eq!(log.next_position(w)?, next);
                Ok(())
            })?;
            // The separate wide-chunk/index classes retain exactly four blocks;
            // variable external values and excess slabs have all been freed.
            assert_eq!(store.stats()?.allocated_blocks, baseline + 4);
        }
    }
    Ok(())
}

#[cfg(feature = "derive")]
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx_store::Persistent)]
enum Event {
    Empty,
    Count(u64),
    Label(cdk_rsx_store::codec::BoundedString<13>),
}

#[cfg(feature = "derive")]
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx_store::Persistent)]
struct Entry {
    sequence: u64,
    event: Event,
}

#[cfg(feature = "derive")]
fn entry(sequence: u64) -> Result<Entry> {
    use cdk_rsx_store::codec::BoundedString;
    Ok(Entry {
        sequence,
        event: match sequence % 4 {
            0 => Event::Empty,
            1 => Event::Count(sequence * 7),
            2 => Event::Label(BoundedString::new("")?),
            _ => Event::Label(BoundedString::new("hello world!")?),
        },
    })
}

#[cfg(feature = "derive")]
#[test]
fn derived_record_and_enum_use_object_layout_across_sequence_families() -> Result<()> {
    assert!(Entry::OBJECT_SIZE.is_some());
    assert!(Event::OBJECT_SIZE.is_some());
    // Their wire encodings remain variable despite their compiled object widths.
    assert_eq!(Entry::FIXED_SIZE, None);
    assert_eq!(Event::FIXED_SIZE, None);
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (queue, ring, log) = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let queue = Deque::<Entry>::new(w)?;
                let ring = HistoryRing::<Entry>::new(w, 65)?;
                let log = AppendLog::<Entry>::new(w)?;
                for sequence in 0..160 {
                    queue.push_back(w, entry(sequence)?)?;
                    ring.push(w, entry(sequence)?)?;
                    log.append(w, entry(sequence)?)?;
                }
                Ok((queue, ring, log))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(
                queue.cursor_at(r, 30)?.read_page(r, 100)?,
                (30..130).map(entry).collect::<Result<Vec<_>>>()?
            );
            assert_eq!(
                log.read_page(r, 15, 100)?.entries,
                (15..115).map(entry).collect::<Result<Vec<_>>>()?
            );
            for sequence in 0..160 {
                assert_eq!(queue.get(r, sequence)?, Some(entry(sequence)?));
                assert_eq!(
                    ring.get(r, sequence)?,
                    if sequence >= 95 {
                        Some(entry(sequence)?)
                    } else {
                        None
                    }
                );
            }
            Ok(())
        })?;
        store.write(OWNER, |w| {
            for sequence in 0..160 {
                assert_eq!(queue.pop_front(w)?, Some(entry(sequence)?));
            }
            assert!(log.prune_before(w, 160, 160)?.done);
            assert_eq!(log.append(w, entry(160)?)?, 160);
            assert_eq!(log.get(w, 160)?, Some(entry(160)?));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn pooled_ring_reuses_slots_at_capacities_around_chunk_boundaries() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for capacity in [1, 3, 31, 32, 33] {
            let mut store = store()?;
            let ring = store.write(OWNER, |w| {
                w.with_storage(storage, |w| HistoryRing::<u64>::new(w, capacity))
            })?;
            let mut model = VecDeque::new();
            let mut high_water = None;
            for round in 0..12 {
                store.write(OWNER, |w| {
                    for sequence in round * 97..(round + 1) * 97 {
                        assert_eq!(ring.push(w, sequence * 11)?, sequence);
                        model.push_back(sequence * 11);
                        if model.len() as u64 > capacity {
                            model.pop_front();
                        }
                    }
                    Ok(())
                })?;
                store = Store::open(store.into_memory())?;
                store.read(OWNER, |r| {
                    assert_eq!(ring.len(r)?, capacity);
                    assert_eq!(ring.next_sequence(r)?, (round + 1) * 97);
                    assert_eq!(
                        ring.cursor(r)?.read_page(r, capacity as usize + 1)?,
                        model.iter().copied().collect::<Vec<_>>()
                    );
                    Ok(())
                })?;
                // The first interval has exercised both endpoint boundaries.
                // Subsequent rolling history must reuse the same physical arena.
                let physical = store.stats()?.physical_bytes;
                if let Some(peak) = high_water {
                    assert_eq!(physical, peak, "capacity {capacity}, round {round}");
                } else {
                    high_water = Some(physical);
                }
            }
            store.write(OWNER, |w| {
                ring.retire(w)?;
                while w.reclaim_step(2)? != 0 {}
                Ok(())
            })?;
            let stats = store.stats()?;
            assert_eq!(stats.live_resources, 0);
            assert_eq!(stats.private_slots, 0);
            assert_eq!(stats.pool_reserved_bytes, 0);
        }
    }
    Ok(())
}
