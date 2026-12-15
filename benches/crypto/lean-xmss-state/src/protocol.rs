//! An exclusive session spans freshness check, both commits and final readback.
//! A reservation seen on entry is a tombstone. Only the call which committed it
//! can proceed to sign. No recovery path returns that capability.
use crate::{Key, Message, Signature, valid};
use cdk_rsx_crypto_hash::sha256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Untrusted,
    Conflict,
    Burned,
    Exhausted,
    Capacity,
    InvalidSignature,
    #[cfg(test)]
    Interrupted,
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum File {
    Witness,
    Log,
}
use File::*;

pub const MAX_LOG: usize = 4 << 20;

// Fixture contract: a singleton authority for this key, locked independently of
// the replaceable local log. An unavailable or stale witness must fail closed.
pub trait Exclusive {
    fn read(&mut self, file: File) -> Result<Vec<u8>>;
    // Replace the 32-byte witness in place, or append an event to the log.
    // Success requires a durable flush.
    fn persist(&mut self, file: File, data: &[u8]) -> Result<()>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Reserve,
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Before(Phase, File),
    After(Phase, File),
    Signing(u32),
    Signed,
    Release,
}

use Error::*;
use Event::*;

fn header(key: &Key) -> Vec<u8> {
    let range = key.leaf_indices();
    let mut bytes = key.public_key().to_bytes().to_vec();
    bytes.extend(range.start().to_le_bytes());
    bytes.extend(range.end().to_le_bytes());
    bytes
}

// Harness-only enrollment on two freshly, exclusively created files. Never
// called on reopen, even if a file is absent, empty or corrupt.
pub fn provision(store: &mut impl Exclusive, key: &Key) -> Result<()> {
    if !store.read(Witness)?.is_empty() || !store.read(Log)?.is_empty() {
        return Err(Untrusted);
    }
    let bytes = header(key);
    store.persist(Witness, &sha256(&bytes))?;
    store.persist(Log, &bytes)?;
    current(store, key)?;
    Ok(())
}

fn current(store: &mut impl Exclusive, key: &Key) -> Result<Vec<u8>> {
    let log = store.read(Log)?;
    if !log.starts_with(&header(key)) || store.read(Witness)? != sha256(&log) {
        return Err(Untrusted);
    }
    Ok(log)
}

fn commit(
    store: &mut impl Exclusive,
    log: &mut Vec<u8>,
    phase: Phase,
    event: &[u8],
    observe: &mut impl FnMut(Event) -> Result<()>,
) -> Result<()> {
    log.extend(event);
    let next = sha256(log);
    // A crash between the two writes strands the key. Even a silent no-op
    // must not advance this call, so check against the intended new state.
    for (file, bytes) in [(Witness, next.as_slice()), (Log, event)] {
        observe(Before(phase, file))?;
        store.persist(file, bytes)?;
        observe(After(phase, file))?;
    }
    *log = store.read(Log)?;
    if store.read(Witness)? != next || sha256(log) != next {
        return Err(Untrusted);
    }
    Ok(())
}

const RESERVE: u8 = 0;
const SAVED: u8 = 1;
const RESERVATION: usize = 1 + 8 + size_of::<Message>();
const DELIVERY: usize = 1 + size_of::<Signature>();

enum Slot<'a> {
    Saved(&'a Signature),
    Vacant(u32),
}

// Each reservation consumes the next leaf in range, implicitly and forever.
// A SAVED event, if present, must immediately follow its own reservation.
fn find<'a>(key: &Key, mut events: &'a [u8], id: u64, message: &Message) -> Result<Slot<'a>> {
    let range = key.leaf_indices();
    let mut next = u64::from(*range.start());
    while !events.is_empty() {
        let (row, rest) = events.split_first_chunk::<RESERVATION>().ok_or(Untrusted)?;
        if row[0] != RESERVE || next > u64::from(*range.end()) {
            return Err(Untrusted);
        }
        let mut saved = None;
        events = rest;
        if let Some(tail) = events.strip_prefix(&[SAVED]) {
            let (sig, rest) = tail
                .split_first_chunk::<{ size_of::<Signature>() }>()
                .ok_or(Untrusted)?;
            if sig[..4] != (next as u32).to_le_bytes() {
                return Err(Untrusted);
            }
            saved = Some(sig);
            events = rest;
        }
        if row[1..9] == id.to_le_bytes() {
            if row[9..] != *message {
                return Err(Conflict);
            }
            return saved.map(Slot::Saved).ok_or(Burned);
        }
        next += 1;
    }
    if next > u64::from(*range.end()) {
        return Err(Exhausted);
    }
    Ok(Slot::Vacant(next as u32))
}

pub fn deliver(
    store: &mut impl Exclusive,
    key: &Key,
    id: u64,
    message: &Message,
    mut observe: impl FnMut(Event) -> Result<()>,
) -> Result<Signature> {
    let mut log = current(store, key)?;
    let start = header(key).len();
    let sig = match find(key, &log[start..], id, message)? {
        Slot::Saved(saved) => *saved,
        Slot::Vacant(leaf) => {
            if log.len() + RESERVATION + DELIVERY > MAX_LOG {
                return Err(Capacity);
            }
            let mut row = vec![RESERVE];
            row.extend(id.to_le_bytes());
            row.extend(message);
            commit(store, &mut log, Phase::Reserve, &row, &mut observe)?;
            observe(Signing(leaf))?;
            let signature = lean_xmss::sign(key, message, leaf).to_bytes();
            observe(Signed)?;
            let mut row = vec![SAVED];
            row.extend(signature);
            commit(store, &mut log, Phase::Save, &row, &mut observe)?;
            // Release the saved bytes, including on the very first reply.
            let Slot::Saved(bytes) = find(key, &log[start..], id, message)? else {
                return Err(Untrusted);
            };
            *bytes
        }
    };
    if !valid(&key.public_key().to_bytes(), message, &sig) {
        return Err(InvalidSignature);
    }
    observe(Release)?;
    Ok(sig)
}
