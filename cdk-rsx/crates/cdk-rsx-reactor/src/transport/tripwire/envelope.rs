//! Fresh-install peer envelope: raw bytes or one independent LZ4 block.
//!
//! The version and segment count stay in the fixed header so the ordinary
//! Reactor receive boundary authenticates and checks them before decompression.
//! Accepted fields still enter RetainedPacket's bounded Nyxus chunks; neither
//! compressed nor decompressed temporary storage can enter durable state.
use super::*;
use cdk_rsx::tripwire::Message;
use cdk_rsx_compression_lz4 as lz4;

const RAW: u8 = 0;
const LZ4: u8 = 1;

#[cdk_rsx::tripwire::message]
pub struct EnvelopePacket {
    version: u32,
    segment_count: u8,
    codec: u8,
    uncompressed_len: u32,
    data: Bytes<2000000>,
}

/// Keep the inner batch's complete 2 MB admission domain available in raw mode.
pub const MAX_ENVELOPE_BYTES: usize = MAX + EnvelopePacket::FIXED_LEN;
const _: () = assert!(EnvelopePacket::FIXED_LEN == 10);

#[derive(Clone, Copy, Debug)]
pub(super) struct Encoded<'a> {
    codec: u8,
    uncompressed_len: usize,
    data: BytesView<'a, MAX>,
}

/// The inner positional contract is unchanged, including all opaque bytes.
pub fn encode_envelope(batch: &SharedBatch) -> Vec<u8> {
    let mut raw = encode_batch(batch);
    let raw_len = raw.len();
    let maximum = lz4::block::get_maximum_output_size(raw_len);
    let mut output = cdk_rsx::tripwire::allocate(EnvelopePacket::FIXED_LEN + maximum)
        .expect("bounded compressed peer allocation");
    let compressed_len = lz4::block::compress_into(&raw, &mut output[EnvelopePacket::FIXED_LEN..])
        .expect("bounded LZ4 output capacity");
    let codec = if compressed_len < raw_len {
        output.truncate(EnvelopePacket::FIXED_LEN + compressed_len);
        LZ4
    } else {
        // Raw mode belongs to this envelope's current contract. It is not an
        // old-format decoder or protocol negotiation path.
        raw.resize(EnvelopePacket::FIXED_LEN + raw_len, 0);
        raw.copy_within(..raw_len, EnvelopePacket::FIXED_LEN);
        output = raw;
        RAW
    };
    EnvelopePacketArgs {
        version: batch.version,
        segment_count: batch.segments.len() as u8,
        codec,
        uncompressed_len: raw_len as u32,
        data: &[],
    }
    .encode_into(&mut output[..EnvelopePacket::FIXED_LEN])
    .expect("compiled peer envelope fixed fields");
    output
}

impl<'a> BatchRef<'a> {
    /// Select only fixed metadata and a checked source range. Payload reads and
    /// allocation are deferred until ReactorView::receive admits this peer.
    pub fn from_envelope(packet: EnvelopePacket<'a>) -> std::result::Result<Self, Error> {
        let uncompressed_len = packet.uncompressed_len() as usize;
        if uncompressed_len > MAX {
            return Err(Error::Bounds);
        }
        Ok(Self {
            version: packet.version(),
            segment_count: usize::from(packet.segment_count()),
            segments: Vec::new(),
            pending: None,
            envelope: Some(Encoded {
                codec: packet.codec(),
                uncompressed_len,
                data: packet.data()?,
            }),
        })
    }

    pub(crate) fn with_materialized<R>(
        mut self,
        consume: impl for<'rows> FnOnce(BatchRef<'rows>) -> Result<R>,
    ) -> Result<R> {
        let Some(encoded) = self.envelope.take() else {
            return self.with_rows_materialized(consume);
        };
        // The caller already authenticated the peer and admitted this version
        // and segment count. The inner header must agree with that admission.
        let version = self.version;
        let segment_count = self.segment_count;
        match encoded.codec {
            RAW => {
                if encoded.data.len() != encoded.uncompressed_len {
                    return Err(invalid());
                }
                let packet =
                    <BatchPacket<'static> as Message>::open_window(encoded.data.window(), MAX)
                        .map_err(|_| invalid())?;
                with_inner(packet, version, segment_count, consume)
            }
            LZ4 => {
                // Bounds precede both allocations and the decoder. Compressed
                // mode is useful only when it actually saves transmitted bytes.
                if encoded.data.len() >= encoded.uncompressed_len {
                    return Err(invalid());
                }
                let borrowed = encoded.data.as_slice();
                let workspace_len = encoded
                    .uncompressed_len
                    .checked_add(if borrowed.is_none() {
                        encoded.data.len()
                    } else {
                        0
                    })
                    .ok_or_else(invalid)?;
                // IC bytes have no native borrow. Keep their copied input and
                // decoded output in disjoint spans of one ordinary allocation.
                // A slice-backed source needs only the output span.
                let mut workspace =
                    cdk_rsx::tripwire::allocate(workspace_len).map_err(|_| invalid())?;
                let (decoded, input) = workspace.split_at_mut(encoded.uncompressed_len);
                let compressed = if let Some(bytes) = borrowed {
                    bytes
                } else {
                    encoded.data.read_into(input).map_err(|_| invalid())?
                };
                let length =
                    lz4::block::decompress_into(compressed, decoded).map_err(|_| invalid())?;
                if length != encoded.uncompressed_len {
                    return Err(invalid());
                }
                BatchPacket::with_slice(decoded, MAX, |packet| {
                    with_inner(packet, version, segment_count, consume)
                })
                .map_err(|_| invalid())?
            }
            _ => Err(invalid()),
        }
    }
}

fn with_inner<R>(
    packet: BatchPacket<'_>,
    version: u32,
    segment_count: usize,
    consume: impl for<'rows> FnOnce(BatchRef<'rows>) -> Result<R>,
) -> Result<R> {
    let inner = BatchRef::from_packet(packet).map_err(|_| invalid())?;
    if inner.version != version || inner.segment_count != segment_count {
        return Err(invalid());
    }
    inner.with_rows_materialized(consume)
}

fn invalid() -> CommonError {
    CommonError::InvalidInput("invalid compressed Tripwire peer envelope")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn open(bytes: &[u8]) -> Result<Vec<Frame>> {
        open_source(&cdk_rsx::tripwire::SliceSource::new(bytes))
    }

    fn open_source(source: &impl Source) -> Result<Vec<Frame>> {
        EnvelopePacket::with_source(source, MAX_ENVELOPE_BYTES, |packet| {
            BatchRef::from_envelope(packet)
                .map_err(|_| invalid())?
                .with_materialized(|batch| {
                    let remaining = batch
                        .segments
                        .iter()
                        .map(|segment| segment.frames.wire_bound())
                        .sum::<u64>() as usize;
                    let mut packet = RetainedPacket::new();
                    batch
                        .segments
                        .into_iter()
                        .flat_map(|segment| segment.frames)
                        .map(|frame| {
                            packet
                                .frame(frame, frame.wire_bound(), remaining)
                                .map(|f| f.to_owned())
                        })
                        .collect()
                })
        })
        .map_err(|_| invalid())?
    }

    fn envelope(codec: u8, length: usize, bytes: &[u8]) -> Vec<u8> {
        EnvelopePacketArgs {
            version: 1,
            segment_count: 0,
            codec,
            uncompressed_len: length as u32,
            data: bytes,
        }
        .encode()
        .unwrap()
    }

    fn pseudorandom(length: usize) -> Vec<u8> {
        let mut word = 0x6d253c174f89a2b1u64;
        (0..length)
            .map(|_| {
                word ^= word << 13;
                word ^= word >> 7;
                word ^= word << 17;
                (word >> 31) as u8
            })
            .collect()
    }

    #[test]
    fn invalid_route_text_returns_a_decode_error() {
        let input = super::super::tests::batch(vec![Payload::Response {
            id: 1,
            route: "r".into(),
            outcome: Outcome::Expired,
        }]);
        let mut bytes = encode_envelope(&SharedBatch::from(input));
        assert!(open(&bytes).is_ok());
        // The route is the only variable data in this single-row batch.
        assert_eq!(bytes.last(), Some(&b'r'));
        *bytes.last_mut().unwrap() = 0xff;
        assert!(open(&bytes).is_err());
    }

    #[test]
    fn every_frame_variant_and_arbitrary_body_byte_roundtrips() {
        let bodies = [
            vec![],
            (0..=255).collect(),
            pseudorandom(65_537),
            vec![0; 130_001],
        ];
        for body in bodies {
            let mut variants = super::super::tests::payloads();
            for payload in &mut variants {
                match payload {
                    Payload::Request { body: saved, .. }
                    | Payload::Notify { body: saved, .. }
                    | Payload::Event { body: saved, .. }
                    | Payload::Response {
                        outcome: Outcome::Reply(saved),
                        ..
                    } => *saved = body.clone(),
                    Payload::Response {
                        outcome: Outcome::Expired,
                        ..
                    } => {}
                }
            }
            let input = super::super::tests::batch(variants);
            let bytes = encode_envelope(&SharedBatch::from(input.clone()));
            assert_eq!(open(&bytes).unwrap(), input.segments[0].frames);
        }
    }

    struct NoSliceSource<'a> {
        bytes: &'a [u8],
        copies: RefCell<Vec<(usize, usize)>>,
    }
    impl Source for NoSliceSource<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(&self, offset: usize, output: &mut [u8]) -> std::result::Result<(), Error> {
            let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
            output.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
            self.copies.borrow_mut().push((offset, output.len()));
            Ok(())
        }
    }

    #[test]
    fn nonborrowing_source_roundtrips_variants_and_exact_maximum_inner_frame() {
        let mut maximum = super::super::tests::batch(vec![Payload::Event {
            id: 0,
            body: vec![],
        }]);
        let overhead = encode_batch(&SharedBatch::from(maximum.clone())).len();
        let Payload::Event { body, .. } = &mut maximum.segments[0].frames[0].payload else {
            unreachable!()
        };
        *body = vec![0; MAX - overhead];
        for input in [
            super::super::tests::batch(super::super::tests::payloads()),
            maximum,
        ] {
            let bytes = encode_envelope(&SharedBatch::from(input.clone()));
            EnvelopePacket::with_slice(&bytes, MAX_ENVELOPE_BYTES, |packet| {
                assert_eq!(packet.codec(), LZ4);
                assert!(packet.uncompressed_len() as usize <= MAX);
                if input.segments[0].frames.len() == 1 {
                    assert_eq!(packet.uncompressed_len() as usize, MAX);
                }
            })
            .unwrap();
            let source = NoSliceSource {
                bytes: &bytes,
                copies: RefCell::new(Vec::new()),
            };
            assert_eq!(open_source(&source).unwrap(), input.segments[0].frames);
            assert_eq!(
                *source.copies.borrow(),
                [
                    (0, EnvelopePacket::FIXED_LEN),
                    (
                        EnvelopePacket::FIXED_LEN,
                        bytes.len() - EnvelopePacket::FIXED_LEN
                    ),
                ]
            );
        }
    }

    #[test]
    fn nonborrowing_source_preserves_raw_incompressible_and_malformed_contracts() {
        let input = super::super::tests::batch(vec![Payload::Event {
            id: 0,
            body: pseudorandom(65_536),
        }]);
        let bytes = encode_envelope(&SharedBatch::from(input.clone()));
        EnvelopePacket::with_slice(&bytes, MAX_ENVELOPE_BYTES, |packet| {
            assert_eq!(packet.codec(), RAW);
        })
        .unwrap();
        let source = NoSliceSource {
            bytes: &bytes,
            copies: RefCell::new(Vec::new()),
        };
        assert_eq!(open_source(&source).unwrap(), input.segments[0].frames);
        for bytes in [
            envelope(LZ4, MAX, &[255; 128]),
            envelope(LZ4, MAX + 1, &[0]),
        ] {
            let source = NoSliceSource {
                bytes: &bytes,
                copies: RefCell::new(Vec::new()),
            };
            assert!(open_source(&source).is_err());
        }
    }

    #[test]
    fn empty_batch_raw_mode_and_compressed_mode_preserve_exact_inner_bytes() {
        for input in [
            super::super::tests::batch(vec![]),
            super::super::tests::batch(vec![Payload::Event {
                id: 7,
                body: pseudorandom(32_768),
            }]),
            super::super::tests::batch(vec![Payload::Event {
                id: 8,
                body: vec![0; 131_072],
            }]),
        ] {
            let shared = SharedBatch::from(input.clone());
            let inner = encode_batch(&shared);
            let bytes = encode_envelope(&shared);
            EnvelopePacket::with_slice(&bytes, MAX_ENVELOPE_BYTES, |packet| {
                let field = packet.data().unwrap();
                let encoded = field.as_slice().unwrap();
                let decoded = match packet.codec() {
                    RAW => {
                        assert_eq!(encoded.len(), inner.len());
                        encoded.to_vec()
                    }
                    LZ4 => {
                        assert!(encoded.len() < inner.len());
                        let mut decoded = vec![0; packet.uncompressed_len() as usize];
                        assert_eq!(
                            lz4::block::decompress_into(encoded, &mut decoded).unwrap(),
                            inner.len()
                        );
                        decoded
                    }
                    _ => panic!("one compiled codec"),
                };
                assert_eq!(decoded, inner);
            })
            .unwrap();
            assert_eq!(open(&bytes).unwrap(), input.segments[0].frames);
        }
    }

    #[test]
    fn bounded_lz4_roundtrips_empty_incompressible_and_maximum_values() {
        let mut lengths = (0..=25).collect::<Vec<_>>();
        lengths.extend([255, 256, 4095, 4096, 65534, 65535, 65536, MAX]);
        for length in lengths {
            for input in [
                vec![0; length],
                vec![255; length],
                pseudorandom(length),
                (0..length).map(|index| b"ababaa"[index % 6]).collect(),
            ] {
                let mut encoded = vec![0; lz4::block::get_maximum_output_size(length)];
                let encoded_len = lz4::block::compress_into(&input, &mut encoded).unwrap();
                let mut decoded = vec![0; length];
                assert_eq!(
                    lz4::block::decompress_into(&encoded[..encoded_len], &mut decoded).unwrap(),
                    length
                );
                assert_eq!(decoded, input);
            }
        }
    }

    #[test]
    fn malformed_codec_lengths_truncation_corruption_and_trailing_bytes_reject() {
        let inner = encode_batch(&SharedBatch {
            version: 1,
            segments: vec![],
        });
        for bytes in [
            envelope(255, inner.len(), &inner),
            envelope(RAW, inner.len() + 1, &inner),
            envelope(LZ4, 1024, &[0]),
            envelope(LZ4, 1024, &[0, 0, 0]),
            envelope(LZ4, 1024, &[255, 255]),
            envelope(LZ4, 1, &[0, 0]),
            envelope(RAW, MAX + 1, &[]),
        ] {
            assert!(open(&bytes).is_err());
        }
        let input = super::super::tests::batch(vec![Payload::Event {
            id: 7,
            body: vec![0; 65_536],
        }]);
        let bytes = encode_envelope(&SharedBatch::from(input));
        for end in 0..bytes.len() {
            assert!(open(&bytes[..end]).is_err(), "truncated at {end}");
        }
        let mut trailing = bytes.clone();
        trailing.push(255);
        assert!(open(&trailing).is_err());
        let mut wrong_header = bytes.clone();
        wrong_header[4] = 2;
        assert!(open(&wrong_header).is_err());
        let mut wrong_version = bytes.clone();
        wrong_version[..4].copy_from_slice(&99u32.to_le_bytes());
        assert!(open(&wrong_version).is_err());
        // Declared output length cannot hide an otherwise complete block.
        let mut wrong_output = bytes;
        let length = u32_at(&wrong_output, 6);
        wrong_output[6..10].copy_from_slice(&(length + 1).to_le_bytes());
        assert!(open(&wrong_output).is_err());
        wrong_output[6..10].copy_from_slice(&(length - 1).to_le_bytes());
        assert!(open(&wrong_output).is_err());
        // The longest admitted malformed length extension remains bounded.
        assert!(open(&envelope(LZ4, MAX, &vec![255; MAX - 1])).is_err());
    }

    #[test]
    fn rejected_fixed_header_never_reads_compressed_payload() {
        struct HeaderOnly<'a> {
            bytes: &'a [u8],
            payload_reads: Cell<usize>,
        }
        impl Source for HeaderOnly<'_> {
            fn len(&self) -> usize {
                self.bytes.len()
            }
            fn copy_range(
                &self,
                offset: usize,
                output: &mut [u8],
            ) -> std::result::Result<(), Error> {
                if offset + output.len() > EnvelopePacket::FIXED_LEN {
                    self.payload_reads.set(self.payload_reads.get() + 1);
                }
                output.copy_from_slice(
                    self.bytes
                        .get(offset..offset + output.len())
                        .ok_or(Error::Bounds)?,
                );
                Ok(())
            }
        }
        let bytes = envelope(LZ4, MAX, &[255; 128]);
        let source = HeaderOnly {
            bytes: &bytes,
            payload_reads: Cell::new(0),
        };
        EnvelopePacket::with_source(&source, MAX_ENVELOPE_BYTES, |packet| {
            let batch = BatchRef::from_envelope(packet).unwrap();
            assert_eq!(batch.version, 1);
            assert_eq!(batch.segment_count(), 0);
            // Authentication and version rejection return without materializing.
        })
        .unwrap();
        assert_eq!(source.payload_reads.get(), 0);
        let bytes = envelope(LZ4, MAX + 1, &[255; 128]);
        let source = HeaderOnly {
            bytes: &bytes,
            payload_reads: Cell::new(0),
        };
        EnvelopePacket::with_source(&source, MAX_ENVELOPE_BYTES, |packet| {
            assert!(BatchRef::from_envelope(packet).is_err());
        })
        .unwrap();
        assert_eq!(source.payload_reads.get(), 0);
    }
}
