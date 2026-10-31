//! Bounded, allocation-free adapter framing. This is not authentication.
use crate::{QueryId, SessionId};

pub const VERSION: u16 = 1;
pub const HEADER_BYTES: usize = 84;
pub const MAX_PAYLOAD_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Phase {
    BaseOt = 0,
    Extension = 1,
    GarbledInputs = 2,
    Output = 3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Direction {
    AliceToBob = 0,
    BobToAlice = 1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameError {
    Length,
    Version,
    Phase,
    Direction,
    Context,
    Sequence,
    Exhausted,
}

/// Public framing only. Authenticate this entire header and its payload in the
/// eventual envelope; a digest alone does not authenticate peers or messages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Header {
    pub suite_id: [u8; 32],
    pub session_id: SessionId,
    pub query_id: QueryId,
    pub phase: Phase,
    pub direction: Direction,
    pub sequence: u32,
    pub payload_length: u32,
}

impl Header {
    pub fn encode(&self) -> Result<[u8; HEADER_BYTES], FrameError> {
        if self.payload_length as usize > MAX_PAYLOAD_BYTES {
            return Err(FrameError::Length);
        }
        let mut out = [0; HEADER_BYTES];
        out[..2].copy_from_slice(&VERSION.to_le_bytes());
        out[2..34].copy_from_slice(&self.suite_id);
        out[34..66].copy_from_slice(&self.session_id);
        out[66..74].copy_from_slice(&self.query_id.to_le_bytes());
        out[74] = self.phase as u8;
        out[75] = self.direction as u8;
        out[76..80].copy_from_slice(&self.sequence.to_le_bytes());
        out[80..84].copy_from_slice(&self.payload_length.to_le_bytes());
        Ok(out)
    }

    /// Validate length before returning a borrowed payload. No allocation is
    /// controlled by the incoming length. Reference OT bytes remain opaque.
    pub fn parse(bytes: &[u8]) -> Result<(Self, &[u8]), FrameError> {
        if bytes.len() < HEADER_BYTES { return Err(FrameError::Length); }
        if u16::from_le_bytes(bytes[..2].try_into().unwrap()) != VERSION {
            return Err(FrameError::Version);
        }
        let phase = match bytes[74] {
            0 => Phase::BaseOt, 1 => Phase::Extension,
            2 => Phase::GarbledInputs, 3 => Phase::Output,
            _ => return Err(FrameError::Phase),
        };
        let direction = match bytes[75] {
            0 => Direction::AliceToBob, 1 => Direction::BobToAlice,
            _ => return Err(FrameError::Direction),
        };
        let payload_length = u32::from_le_bytes(bytes[80..84].try_into().unwrap());
        if payload_length as usize > MAX_PAYLOAD_BYTES ||
            bytes.len() - HEADER_BYTES != payload_length as usize {
            return Err(FrameError::Length);
        }
        Ok((Self {
            suite_id: bytes[2..34].try_into().unwrap(),
            session_id: bytes[34..66].try_into().unwrap(),
            query_id: u64::from_le_bytes(bytes[66..74].try_into().unwrap()),
            phase, direction,
            sequence: u32::from_le_bytes(bytes[76..80].try_into().unwrap()),
            payload_length,
        }, &bytes[HEADER_BYTES..]))
    }

    /// The caller supplies the expected public route and counter. This helper
    /// neither consumes OT material nor silently accepts an old batch.
    pub fn expect(&self, expected: &Self) -> Result<(), FrameError> {
        if self.suite_id != expected.suite_id || self.session_id != expected.session_id ||
            self.query_id != expected.query_id { return Err(FrameError::Context); }
        if self.phase != expected.phase { return Err(FrameError::Phase); }
        if self.direction != expected.direction { return Err(FrameError::Direction); }
        if self.sequence != expected.sequence { return Err(FrameError::Sequence); }
        Ok(())
    }
}

pub fn next_sequence(sequence: u32) -> Result<u32, FrameError> {
    sequence.checked_add(1).ok_or(FrameError::Exhausted)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn header() -> Header {
        Header { suite_id:[1;32],session_id:[2;32],query_id:3,
            phase:Phase::GarbledInputs,direction:Direction::AliceToBob,
            sequence:4,payload_length:2 }
    }
    #[test]
    fn exact_borrowed_roundtrip_and_bad_lengths() {
        let h = header(); let mut bytes = h.encode().unwrap().to_vec();
        bytes.extend_from_slice(&[5,6]);
        let (decoded, payload) = Header::parse(&bytes).unwrap();
        assert_eq!(decoded,h); assert_eq!(payload,&[5,6]);
        decoded.expect(&h).unwrap();
        for length in 0..bytes.len() { assert!(Header::parse(&bytes[..length]).is_err()); }
        bytes.push(0); assert_eq!(Header::parse(&bytes),Err(FrameError::Length));
    }
    #[test]
    fn reject_external_route_and_overflow() {
        let h=header(); let mut bytes=h.encode().unwrap().to_vec();
        bytes.extend_from_slice(&[5,6]);
        for (index,value,expected) in [(0,2,FrameError::Version),(74,255,FrameError::Phase),
            (75,255,FrameError::Direction),(83,255,FrameError::Length)] {
            let mut bad=bytes.clone(); bad[index]=value;
            assert_eq!(Header::parse(&bad),Err(expected));
        }
        let mut wrong=h; wrong.session_id[0]^=1;
        assert_eq!(h.expect(&wrong),Err(FrameError::Context));
        wrong=h; wrong.sequence+=1;
        assert_eq!(h.expect(&wrong),Err(FrameError::Sequence));
        assert_eq!(next_sequence(u32::MAX),Err(FrameError::Exhausted));
        assert_eq!(next_sequence(0),Ok(1));
    }
}
