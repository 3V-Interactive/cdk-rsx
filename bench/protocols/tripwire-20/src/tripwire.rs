//! Matched logical work using generated requests and generated reply frames.
use crate::{model, tripwire_types::*};
use cdk_rsx::tripwire::BytesView;

const REQUEST_BYTES: usize = 2 * 1024 * 1024;

fn ack_reply(value: model::Ack) -> [u8; AckReply::FIXED_LEN] {
    let mut output = [0; AckReply::FIXED_LEN];
    AckReplyArgs {
        accepted: value.accepted,
        id: value.id,
        total: value.total,
    }
    .encode_into(&mut output)
    .expect("fixed Ack reply");
    output
}

fn stats_reply(value: model::Stats) -> [u8; StatsReply::FIXED_LEN] {
    let mut output = [0; StatsReply::FIXED_LEN];
    StatsReplyArgs {
        len: value.len,
        checksum: value.checksum,
        extra: value.extra,
    }
    .encode_into(&mut output)
    .expect("fixed Stats reply");
    output
}

fn scan_bytes<const MAX: usize>(field: BytesView<'_, MAX>, nonce: u64) -> model::Stats {
    let mut scratch = [0; 4096];
    let mut checksum = model::fnv_start(nonce);
    let mut offset = 0;
    while offset < field.len() {
        let bytes = field
            .read_chunk_into(offset, &mut scratch)
            .expect("selected byte chunk");
        checksum = model::fnv_update(checksum, bytes);
        offset += bytes.len();
    }
    model::stats(field.len(), checksum, 0)
}

fn own_bytes<const MAX: usize>(field: BytesView<'_, MAX>) -> Vec<u8> {
    let mut data = Vec::with_capacity(field.len());
    let mut scratch = [0; 4096];
    let mut offset = 0;
    while offset < field.len() {
        let bytes = field
            .read_chunk_into(offset, &mut scratch)
            .expect("owned byte chunk");
        data.extend_from_slice(bytes);
        offset += bytes.len();
    }
    data
}

fn blob_reply(value: model::Blob) -> Vec<u8> {
    BlobReplyArgs { data: &value.data }
        .encode()
        .expect("bounded Blob reply")
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case01(request: ScalarReq<'_>) -> [u8; ScalarReply::FIXED_LEN] {
    let mut output = [0; ScalarReply::FIXED_LEN];
    ScalarReplyArgs {
        value: model::increment(request.value()),
    }
    .encode_into(&mut output)
    .expect("fixed scalar reply");
    output
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case02(request: TransferReq<'_>) -> [u8; AckReply::FIXED_LEN] {
    ack_reply(model::transfer(
        request.from(),
        request.to(),
        request.amount(),
        request.nonce(),
    ))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case03(request: HashReq<'_>) -> [u8; HashReply::FIXED_LEN] {
    let digest = model::hash_digest(request.nonce(), request.digest());
    let mut output = [0; HashReply::FIXED_LEN];
    HashReplyArgs { digest }
        .encode_into(&mut output)
        .expect("fixed hash reply");
    output
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case04(request: ShortTextReq<'_>) -> Vec<u8> {
    let mut scratch = [0; 64];
    let value = request
        .value()
        .expect("short text field")
        .read_into(&mut scratch)
        .expect("short UTF-8 text")
        .to_owned();
    ShortTextReplyArgs { value: &value }
        .encode()
        .expect("bounded text echo")
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case05(request: LongTextReq<'_>) -> [u8; StatsReply::FIXED_LEN] {
    let mut scratch = [0; 8192];
    let value = request
        .value()
        .expect("long text field")
        .read_into(&mut scratch)
        .expect("complete long UTF-8 text");
    stats_reply(model::stats(
        value.len(),
        model::fnv_update(model::fnv_start(0), value.as_bytes()),
        0,
    ))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case06(request: BlobReq<'_>) -> [u8; StatsReply::FIXED_LEN] {
    stats_reply(scan_bytes(
        request.data().expect("data field"),
        request.nonce(),
    ))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case07(request: BlobReq<'_>) -> [u8; StatsReply::FIXED_LEN] {
    stats_reply(scan_bytes(
        request.data().expect("data field"),
        request.nonce(),
    ))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case08(request: BlobReq<'_>) -> [u8; AckReply::FIXED_LEN] {
    ack_reply(model::admit_user(request.user_id(), request.nonce()))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case09(request: BlobReq<'_>) -> [u8; StatsReply::FIXED_LEN] {
    let mut scratch = [0; 256];
    let field = request.data().expect("data field");
    let bytes = field
        .read_range_into(0..256, &mut scratch)
        .expect("first 256 data bytes");
    stats_reply(model::stats(
        bytes.len(),
        model::fnv_update(model::fnv_start(request.nonce()), bytes),
        0,
    ))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case10(request: TripleReq<'_>) -> [u8; StatsReply::FIXED_LEN] {
    let mut scratch = [0; 4096];
    let field = request.middle().expect("middle field");
    let bytes = field
        .read_range_into(131071..135167, &mut scratch)
        .expect("selected middle range");
    stats_reply(model::stats(
        bytes.len(),
        model::fnv_update(model::fnv_start(request.nonce()), bytes),
        0,
    ))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case11(request: ProfileReq<'_>) -> Vec<u8> {
    let mut name_storage = [0; 64];
    let mut bio_storage = [0; 8192];
    let name = request
        .name()
        .expect("profile name")
        .read_into(&mut name_storage)
        .expect("name UTF-8");
    let bio = request
        .bio()
        .expect("profile bio")
        .read_into(&mut bio_storage)
        .expect("bio UTF-8");
    let value = model::profile_out(request.user_id(), request.flags(), name, bio);
    ProfileReplyArgs {
        user_id: value.user_id,
        flags: value.flags,
        name: &value.name,
        bio_len: value.bio_len,
        checksum: value.checksum,
    }
    .encode()
    .expect("bounded profile reply")
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case12(request: ProfileReq<'_>) -> [u8; AckReply::FIXED_LEN] {
    ack_reply(model::admit_profile(request.user_id(), request.flags()))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case13(request: RowsReq<'_>) -> [u8; StatsReply::FIXED_LEN] {
    let rows = request.rows().expect("bounded row list");
    let bytes = rows.len() * Row::FIXED_LEN;
    let mut checksum = model::fnv_start(request.nonce());
    let mut total = 0_u64;
    for row in rows.iter() {
        let row = row.expect("typed row");
        for value in [row.id(), row.amount(), row.sequence(), row.flags()] {
            checksum = model::fnv_update(checksum, &value.to_le_bytes());
        }
        total = total.wrapping_add(row.amount());
    }
    stats_reply(model::stats(bytes, checksum, total))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case14(request: RowsReq<'_>) -> [u8; AckReply::FIXED_LEN] {
    let rows = request.rows().expect("bounded row list");
    ack_reply(model::admit_rows(request.nonce(), rows.len() as u32))
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case15(request: ScalarReq<'_>) -> Vec<u8> {
    blob_reply(model::Blob {
        data: model::pattern_bytes(32, request.value() as u8),
    })
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case16(request: ScalarReq<'_>) -> Vec<u8> {
    let value = model::pattern_text(4096, request.value() as u8);
    TextReplyArgs { value: &value }
        .encode()
        .expect("bounded generated text reply")
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case17(request: ScalarReq<'_>) -> Vec<u8> {
    blob_reply(model::Blob {
        data: model::pattern_bytes(65536, request.value() as u8),
    })
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case18(request: ScalarReq<'_>) -> Vec<u8> {
    blob_reply(model::Blob {
        data: model::pattern_bytes(1048576, request.value() as u8),
    })
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case19(request: BlobReq<'_>) -> Vec<u8> {
    blob_reply(model::Blob {
        data: own_bytes(request.data().expect("data echo field")),
    })
}

#[cfg_attr(target_family = "wasm", cdk_rsx::update(tripwire, max_arg_bytes = REQUEST_BYTES))]
fn case20(request: BlobReq<'_>) -> Vec<u8> {
    blob_reply(model::Blob {
        data: own_bytes(request.data().expect("data echo field")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx::tripwire::{Error, SliceSource, Source};
    use std::{cell::RefCell, ops::Range};

    struct Observed<'a> {
        bytes: &'a [u8],
        reads: RefCell<Vec<Range<usize>>>,
    }
    impl Source for Observed<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
            let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
            output.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
            self.reads.borrow_mut().push(offset..end);
            Ok(())
        }
    }
    fn row_args(count: usize) -> Vec<RowArgs> {
        (0..count as u64)
            .map(|row| RowArgs {
                id: row,
                amount: row * 7 + 11,
                sequence: row + 100,
                flags: row % 4,
            })
            .collect()
    }

    fn stats(bytes: &[u8]) -> (u64, u64, u64) {
        StatsReply::with_source(&SliceSource::new(bytes), REQUEST_BYTES, |reply| {
            (reply.len(), reply.checksum(), reply.extra())
        })
        .unwrap()
    }
    fn ack(bytes: &[u8]) -> (bool, u64, u64) {
        AckReply::with_source(&SliceSource::new(bytes), REQUEST_BYTES, |reply| {
            (reply.accepted().unwrap(), reply.id(), reply.total())
        })
        .unwrap()
    }
    fn blob(bytes: &[u8]) -> Vec<u8> {
        BlobReply::with_source(&SliceSource::new(bytes), REQUEST_BYTES, |reply| {
            let field = reply.data().unwrap();
            let mut storage = vec![0; field.len()];
            field.read_into(&mut storage).unwrap();
            storage
        })
        .unwrap()
    }

    #[test]
    fn fixed_replies_are_compact_generated_bytes_matching_shared_model() {
        let input = ScalarReqArgs { value: u64::MAX }.encode().unwrap();
        let output =
            ScalarReq::with_source(&SliceSource::new(&input), REQUEST_BYTES, case01).unwrap();
        assert_eq!(output.as_slice(), &model::increment(u64::MAX).to_le_bytes());
        assert_eq!(output.len(), ScalarReply::FIXED_LEN);
        assert_eq!(
            ScalarReply::with_source(&SliceSource::new(&output), REQUEST_BYTES, |reply| reply
                .value()),
            Ok(model::increment(u64::MAX))
        );

        let input = TransferReqArgs {
            from: u64::MAX,
            to: 7,
            amount: 128,
            nonce: 42,
        }
        .encode()
        .unwrap();
        let output =
            TransferReq::with_source(&SliceSource::new(&input), REQUEST_BYTES, case02).unwrap();
        let expected = model::transfer(u64::MAX, 7, 128, 42);
        assert_eq!(
            ack(&output),
            (expected.accepted, expected.id, expected.total)
        );

        let digest = std::array::from_fn(|index| index as u8);
        let input = HashReqArgs {
            nonce: 0x0807_0605_0403_0201,
            digest,
        }
        .encode()
        .unwrap();
        let output =
            HashReq::with_source(&SliceSource::new(&input), REQUEST_BYTES, case03).unwrap();
        assert_eq!(
            HashReply::with_source(&SliceSource::new(&output), REQUEST_BYTES, |reply| reply
                .digest()),
            Ok(model::hash_digest(0x0807_0605_0403_0201, digest))
        );
    }

    #[test]
    fn early_rejection_reads_only_fixed_areas() {
        let body = model::pattern_bytes(1048576, 7);
        let bytes = BlobReqArgs {
            user_id: 0,
            nonce: 99,
            data: &body,
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
        };
        let output = BlobReq::with_source(&source, REQUEST_BYTES, case08).unwrap();
        assert_eq!(ack(&output), (false, 99, 0));
        assert_eq!(source.reads.borrow().as_slice(), &[0..BlobReq::FIXED_LEN]);

        let bytes = ProfileReqArgs {
            user_id: 42,
            flags: 128,
            name: "é🦀",
            bio: "unused",
            avatar: &body[..262144],
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
        };
        let output = ProfileReq::with_source(&source, REQUEST_BYTES, case12).unwrap();
        assert_eq!(ack(&output), (false, 42, 0));
        assert_eq!(
            source.reads.borrow().as_slice(),
            &[0..ProfileReq::FIXED_LEN]
        );

        let rows = row_args(4096);
        let bytes = RowsReqArgs {
            nonce: 17,
            rows: &rows,
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
        };
        let output = RowsReq::with_source(&source, REQUEST_BYTES, case14).unwrap();
        assert_eq!(ack(&output), (false, 17, 0));
        assert_eq!(
            source.reads.borrow().as_slice(),
            &[
                0..RowsReq::FIXED_LEN,
                RowsReq::FIXED_LEN..RowsReq::FIXED_LEN + 4
            ]
        );
    }

    #[test]
    fn partial_reads_copy_only_the_selected_ranges() {
        let body = model::pattern_bytes(1048576, 3);
        let bytes = BlobReqArgs {
            user_id: 42,
            nonce: 19,
            data: &body,
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
        };
        let output = BlobReq::with_source(&source, REQUEST_BYTES, case09).unwrap();
        assert_eq!(
            stats(&output),
            (
                256,
                model::fnv_update(model::fnv_start(19), &body[..256]),
                0
            )
        );
        assert_eq!(
            source.reads.borrow().as_slice(),
            &[
                0..BlobReq::FIXED_LEN,
                BlobReq::FIXED_LEN..BlobReq::FIXED_LEN + 256
            ]
        );

        let bytes = TripleReqArgs {
            nonce: 29,
            first: &body[..262144],
            middle: &body[262144..524288],
            last: &body[524288..786432],
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
        };
        let output = TripleReq::with_source(&source, REQUEST_BYTES, case10).unwrap();
        let start = TripleReq::FIXED_LEN + 262144 + 131071;
        assert_eq!(
            source.reads.borrow().as_slice(),
            &[0..TripleReq::FIXED_LEN, start..start + 4096]
        );
        assert_eq!(
            stats(&output),
            (
                4096,
                model::fnv_update(
                    model::fnv_start(29),
                    &body[262144 + 131071..262144 + 135167]
                ),
                0
            )
        );
    }

    #[test]
    fn malformed_selected_boundaries_and_admission_reject_before_payload_reads() {
        let bytes = TripleReqArgs {
            nonce: 29,
            first: b"a",
            middle: b"bc",
            last: b"def",
        }
        .encode()
        .unwrap();
        let first_boundary = TripleReq::FIELDS[1].3.unwrap() as usize;
        let middle_boundary = TripleReq::FIELDS[2].3.unwrap() as usize;
        for (offset, end) in [(first_boundary, 4_u32), (middle_boundary, u32::MAX)] {
            let mut invalid = bytes.clone();
            invalid[offset..offset + 4].copy_from_slice(&end.to_le_bytes());
            let source = Observed {
                bytes: &invalid,
                reads: RefCell::new(Vec::new()),
            };
            assert!(
                TripleReq::with_source(&source, REQUEST_BYTES, |request| {
                    request.middle().map(|_| ())
                })
                .unwrap()
                .is_err()
            );
            assert_eq!(source.reads.borrow().as_slice(), &[0..TripleReq::FIXED_LEN]);
        }
        for (data, limit) in [
            (&bytes[..TripleReq::FIXED_LEN - 1], REQUEST_BYTES),
            (bytes.as_slice(), bytes.len() - 1),
        ] {
            let source = Observed {
                bytes: data,
                reads: RefCell::new(Vec::new()),
            };
            assert!(TripleReq::with_source(&source, limit, |_| ()).is_err());
            assert!(source.reads.borrow().is_empty());
        }
    }

    #[test]
    fn complete_scans_match_model_checksums_and_use_four_kib_byte_chunks() {
        let body = model::pattern_bytes(1048576, 11);
        for (length, large) in [(32768, false), (1048576, true)] {
            let bytes = BlobReqArgs {
                user_id: 42,
                nonce: 37,
                data: &body[..length],
            }
            .encode()
            .unwrap();
            let source = Observed {
                bytes: &bytes,
                reads: RefCell::new(Vec::new()),
            };
            let output = BlobReq::with_source(&source, REQUEST_BYTES, |request| {
                if large {
                    case07(request)
                } else {
                    case06(request)
                }
            })
            .unwrap();
            assert_eq!(
                stats(&output),
                (
                    length as u64,
                    model::fnv_update(model::fnv_start(37), &body[..length]),
                    0
                )
            );
            let reads = source.reads.borrow();
            assert_eq!(reads.len(), 1 + length / 4096);
            assert!(reads[1..].iter().all(|range| range.len() == 4096));
        }
        let mut rows = Vec::new();
        for row in 0..512_u64 {
            for value in [row, row * 7 + 11, row + 100, row % 4] {
                rows.extend_from_slice(&value.to_le_bytes());
            }
        }
        let args = row_args(512);
        let bytes = RowsReqArgs {
            nonce: 41,
            rows: &args,
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
        };
        let output = RowsReq::with_source(&source, REQUEST_BYTES, case13).unwrap();
        assert_eq!(
            stats(&output),
            (
                rows.len() as u64,
                model::fnv_update(model::fnv_start(41), &rows),
                model::row_amount_sum(&rows)
            )
        );
        let reads = source.reads.borrow();
        assert_eq!(reads.len(), 2 + 512);
        assert!(reads[2..].iter().all(|range| range.len() == Row::FIXED_LEN));
    }

    #[test]
    fn typed_parent_args_preserve_every_valid_packed_row_request_byte() {
        for count in [0, 1, 512, 1024, 4096] {
            let rows = row_args(count);
            for nonce in model::BOUNDARIES {
                let actual = RowsReqArgs { nonce, rows: &rows }.encode().unwrap();
                let mut expected = Vec::with_capacity(12 + 32 * count);
                expected.extend_from_slice(&nonce.to_le_bytes());
                expected.extend_from_slice(&(count as u32).to_le_bytes());
                expected.extend_from_slice(&model::input_rows(0, count as u32).rows);
                assert_eq!(actual, expected, "count={count} nonce={nonce}");
            }
        }
    }
    #[test]
    fn typed_rows_reject_inconsistent_count_stride_and_static_caps() {
        let rows = row_args(1);
        let valid = RowsReqArgs {
            nonce: 1,
            rows: &rows,
        }
        .encode()
        .unwrap();
        let mut cases = Vec::new();
        let mut invalid = valid.clone();
        invalid[8..12].copy_from_slice(&4097u32.to_le_bytes());
        cases.push(invalid);
        let mut invalid = valid.clone();
        invalid[8..12].copy_from_slice(&0u32.to_le_bytes());
        cases.push(invalid);
        cases.push(valid[..valid.len() - 1].to_vec());
        for bytes in cases {
            let source = Observed {
                bytes: &bytes,
                reads: RefCell::new(Vec::new()),
            };
            RowsReq::with_source(&source, REQUEST_BYTES, |request| {
                assert!(request.rows().is_err())
            })
            .unwrap();
            assert_eq!(source.reads.borrow().as_slice(), &[0..8, 8..12]);
        }
        let rows = row_args(4097);
        assert!(
            RowsReqArgs {
                nonce: 1,
                rows: &rows
            }
            .encoded_len()
            .is_err()
        );
    }

    #[test]
    fn text_profile_and_generated_owned_replies_match_logical_contents() {
        let text = "é🦀";
        let input = ShortTextReqArgs { value: text }.encode().unwrap();
        let output =
            ShortTextReq::with_source(&SliceSource::new(&input), REQUEST_BYTES, case04).unwrap();
        ShortTextReply::with_source(&SliceSource::new(&output), REQUEST_BYTES, |reply| {
            let mut storage = [0; 64];
            assert_eq!(reply.value().unwrap().read_into(&mut storage), Ok(text));
        })
        .unwrap();
        let bio = "é".repeat(4096);
        let input = LongTextReqArgs { value: &bio }.encode().unwrap();
        let output =
            LongTextReq::with_source(&SliceSource::new(&input), REQUEST_BYTES, case05).unwrap();
        assert_eq!(
            stats(&output),
            (
                8192,
                model::fnv_update(model::fnv_start(0), bio.as_bytes()),
                0
            )
        );

        let avatar = model::pattern_bytes(262144, 13);
        let input = ProfileReqArgs {
            user_id: 42,
            flags: 1,
            name: text,
            bio: &bio,
            avatar: &avatar,
        }
        .encode()
        .unwrap();
        let source = Observed {
            bytes: &input,
            reads: RefCell::new(Vec::new()),
        };
        let output = ProfileReq::with_source(&source, REQUEST_BYTES, case11).unwrap();
        let expected = model::profile_out(42, 1, text, &bio);
        ProfileReply::with_source(&SliceSource::new(&output), REQUEST_BYTES, |reply| {
            let mut storage = [0; 64];
            assert_eq!(reply.user_id(), expected.user_id);
            assert_eq!(reply.flags(), expected.flags);
            assert_eq!(
                reply.name().unwrap().read_into(&mut storage),
                Ok(expected.name.as_str())
            );
            assert_eq!(reply.bio_len(), expected.bio_len);
            assert_eq!(reply.checksum(), expected.checksum);
        })
        .unwrap();
        assert_eq!(source.reads.borrow().len(), 3);
        assert_eq!(
            source.reads.borrow().last(),
            Some(
                &(ProfileReq::FIXED_LEN + text.len()
                    ..ProfileReq::FIXED_LEN + text.len() + bio.len())
            )
        );

        let input = ScalarReqArgs { value: 259 }.encode().unwrap();
        let source = SliceSource::new(&input);
        for (length, output) in [
            (
                32,
                ScalarReq::with_source(&source, REQUEST_BYTES, case15).unwrap(),
            ),
            (
                65536,
                ScalarReq::with_source(&source, REQUEST_BYTES, case17).unwrap(),
            ),
            (
                1048576,
                ScalarReq::with_source(&source, REQUEST_BYTES, case18).unwrap(),
            ),
        ] {
            assert_eq!(blob(&output), model::pattern_bytes(length, 3));
        }
        let output = ScalarReq::with_source(&source, REQUEST_BYTES, case16).unwrap();
        TextReply::with_source(&SliceSource::new(&output), REQUEST_BYTES, |reply| {
            let mut storage = [0; 4096];
            assert_eq!(
                reply.value().unwrap().read_into(&mut storage),
                Ok(model::pattern_text(4096, 3).as_str())
            );
        })
        .unwrap();
    }

    #[test]
    fn whole_owned_echoes_match_model_bytes() {
        assert_eq!(BlobReply::FIXED_LEN, 0);
        assert_eq!(
            BlobReplyArgs { data: b"payload" }.encode().unwrap(),
            b"payload"
        );
        assert!(BlobReplyArgs { data: b"" }.encode().unwrap().is_empty());
        for (length, larger) in [(32768, false), (262144, true)] {
            let data = model::pattern_bytes(length, 29);
            let input = BlobReqArgs {
                user_id: 42,
                nonce: 43,
                data: &data,
            }
            .encode()
            .unwrap();
            let output =
                BlobReq::with_source(&SliceSource::new(&input), REQUEST_BYTES, |request| {
                    if larger {
                        case20(request)
                    } else {
                        case19(request)
                    }
                })
                .unwrap();
            assert_eq!(blob(&output), data);
        }
        let manifest = layout_manifest();
        let cases = manifest["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 20);
        for (index, case) in cases.iter().enumerate() {
            assert_eq!(case["method"], format!("case{:02}", index + 1));
            for direction in ["request", "response"] {
                assert_eq!(case[direction]["schema"].as_array().unwrap().len(), 16);
                let descriptor: serde_json::Value =
                    serde_json::from_str(case[direction]["descriptor"].as_str().unwrap()).unwrap();
                assert_eq!(descriptor["format"], "tripwire-compact-1");
                assert!(descriptor["fixed_len"].as_u64().unwrap() <= 2048);
            }
        }
    }
}
