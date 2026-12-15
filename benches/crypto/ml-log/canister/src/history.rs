use super::*;
use lz4::block::{compress_into, decompress_into, get_maximum_output_size};

const HEADER: usize = 8;
// Wire lengths fit one byte per slot, 32 per digest, 64 per context,
// 15 for nonce and deadline, 44 for actions and two bytes for the root.
const PER_ROW: usize = 160;
const MAX_RAW: usize = MAX * PER_ROW;
pub(super) const fn capacity(len: usize) -> usize {
    HEADER + get_maximum_output_size(len)
}

thread_local! {
    static WIRE: Workspace = const { Workspace::new(MAX_RAW) };
    static BLOCK: Workspace = const { Workspace::new(capacity(MAX_RAW)) };
}

pub(super) fn record(s: &mut State, rows: &[Entry], r: &mut Report) {
    let start = counter();
    let exit = if s.reuse {
        WIRE.with(|w| {
            w.with_bytes(rows.len() * PER_ROW, |buf| {
                r.wire = span(buf);
                use wire::upstream::{
                    Encoding,
                    evolution::{Projected, encode_projected_to_slice},
                };
                let raw = encode_projected_to_slice(buf, Encoding::Payload, LIMITS, |_| {
                    Ok(Projected::empty(rows))
                })
                .unwrap();
                let encoded = counter();
                r.encode = encoded - start;
                BLOCK.with(|b| {
                    b.with_bytes(capacity(raw.len()), |out| store(s, raw, out, r, encoded))
                        .unwrap()
                })
            })
            .unwrap()
        })
    } else {
        let raw = wire::encode(rows, LIMITS).unwrap();
        r.wire = span(&raw);
        let encoded = counter();
        r.encode = encoded - start;
        let mut block = vec![0; capacity(raw.len())];
        store(s, &raw, &mut block, r, encoded)
    };
    r.output_exit = counter() - exit;
}

pub(super) fn pack(raw: &[u8], out: &mut [u8]) -> usize {
    let len = compress_into(raw, &mut out[HEADER..]).unwrap();
    out[..4].copy_from_slice(&(raw.len() as u32).to_le_bytes());
    out[4..HEADER].copy_from_slice(&(len as u32).to_le_bytes());
    HEADER + len
}

fn store(s: &mut State, raw: &[u8], out: &mut [u8], r: &mut Report, start: u64) -> u64 {
    r.block = span(out);
    let len = pack(raw, out);
    r.raw = raw.len() as u32;
    r.stored = len as u32;
    let compressed = counter();
    r.compress = compressed - start;
    let record = &out[..len];
    let end = s.end + len as u64;
    assert!(end <= 16 * 1024 * 1024);
    #[cfg(target_family = "wasm")]
    {
        use cdk_rsx_platform::memory::Memory;
        // SAFETY: this synchronous log is the only stable owner. The root
        // has an empty Nyxus record and no stable provider.
        let mut memory = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        if memory.len() < end {
            memory.grow_to(end).unwrap();
        }
        memory.write(s.end, record).unwrap();
    }
    s.last_hash = *blake3::hash(record).as_bytes();
    s.last_len = len;
    s.end = end;
    let exit = counter();
    r.append = exit - compressed;
    exit
}

pub(super) fn unpack(record: &[u8], expected: Digest) -> Option<(u32, Digest)> {
    if blake3::hash(record).as_bytes() != &expected {
        return None;
    }
    let (header, block) = record.split_first_chunk::<HEADER>()?;
    let raw = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
    let len = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
    if !(1..=MAX_RAW).contains(&raw) || len != block.len() || len > get_maximum_output_size(raw) {
        return None;
    }
    let mut bytes = vec![0; raw];
    if decompress_into(block, &mut bytes).ok()? != raw {
        return None;
    }
    let rows: Vec<Entry> = wire::decode(&bytes, LIMITS).ok()?;
    if !(1..=MAX).contains(&rows.len()) || wire::encode(&rows, LIMITS).ok()? != bytes {
        return None;
    }
    Some((rows.len() as u32, *blake3::hash(&bytes).as_bytes()))
}

pub(super) fn replay(s: &State) -> (u64, u32, Digest, Digest) {
    if s.last_len == 0 {
        return (0, 0, [0; 32], [0; 32]);
    }
    #[allow(unused_mut)]
    let mut bytes = vec![0; s.last_len];
    #[cfg(target_family = "wasm")]
    {
        use cdk_rsx_platform::memory::Memory;
        // SAFETY: the same sole owner as store(), under a synchronous query.
        let memory = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        memory.read(s.end - s.last_len as u64, &mut bytes).unwrap();
    }
    let (count, digest) = unpack(&bytes, s.last_hash).expect("corrupt log");
    (s.end, count, digest, s.last_hash)
}
