//! Fixed header and direct body copy into its final transient allocation.
use crate::model;
use cdk_rsx::tripwire::BytesView;

#[cdk_rsx::tripwire::message]
pub struct Input {
    user_id: u64,
    nonce: u64,
    body: Bytes<1048576>,
}

#[cdk_rsx::tripwire::message]
pub struct Report {
    accepted: bool,
    nonce: u64,
    len: u64,
    first: u8,
    middle: u8,
    last: u8,
}

fn reply(value: model::Report) -> [u8; Report::HEADER_LEN] {
    let mut output = [0; Report::HEADER_LEN];
    ReportArgs {
        accepted: value.accepted,
        nonce: value.nonce,
        len: value.len,
        first: value.first,
        middle: value.middle,
        last: value.last,
    }
    .encode_into(&mut output)
    .expect("fixed framed report");
    output
}

/// Exactly one final body Vec; the SDK read helper supplies its allocation/copy.
pub fn fetch_full(field: BytesView<'_, 1048576>) -> Vec<u8> {
    field
        .read_in(std::alloc::Global)
        .expect("complete body copy")
}

#[cdk_rsx::update(tripwire, max_arg_bytes = 2 * 1024 * 1024)]
pub fn compute(request: Input<'_>) -> [u8; Report::HEADER_LEN] {
    let body = fetch_full(request.body().expect("selected body descriptor"));
    reply(model::sample(request.nonce(), &body))
}

#[cdk_rsx::update(tripwire, max_arg_bytes = 2 * 1024 * 1024)]
pub fn reject(request: Input<'_>) -> [u8; Report::HEADER_LEN] {
    assert_eq!(request.user_id(), 0, "reject profile requires user zero");
    reply(model::rejected(request.nonce()))
}

#[cdk_rsx::update(tripwire, max_arg_bytes = 2 * 1024 * 1024)]
pub fn prefix16(request: Input<'_>) -> [u8; Report::HEADER_LEN] {
    let field = request.body().expect("selected body descriptor");
    let mut workspace = [0; 16];
    let selected = field
        .read_range_into(0..field.len().min(16), &mut workspace)
        .expect("selected prefix");
    reply(model::sample(request.nonce(), selected))
}

#[cfg(not(target_family = "wasm"))]
pub fn layout_manifest() -> serde_json::Value {
    serde_json::json!({"format":"tripwire-path-layout-v1", "methods":["compute","reject","prefix16"],
        "request":{"schema":Input::SCHEMA,"descriptor":Input::DESCRIPTOR},
        "response":{"schema":Report::SCHEMA,"descriptor":Report::DESCRIPTOR}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx::tripwire::{Error, Source};
    use std::{cell::RefCell, ops::Range};

    struct Spy<'a> {
        bytes: &'a [u8],
        copies: RefCell<Vec<Range<usize>>>,
    }
    impl Source for Spy<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
            let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
            let bytes = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
            output.copy_from_slice(bytes);
            self.copies.borrow_mut().push(offset..end);
            Ok(())
        }
    }

    #[test]
    fn final_vec_contains_every_source_byte_with_only_one_body_range_copy() {
        for (index, length) in model::LENGTHS.into_iter().enumerate() {
            let expected = model::pattern(length, index as u8);
            let encoded = InputArgs {
                user_id: 42,
                nonce: u64::MAX,
                body: &expected,
            }
            .encode()
            .unwrap();
            let spy = Spy {
                bytes: &encoded,
                copies: RefCell::new(Vec::new()),
            };
            let actual = Input::with_source(&spy, model::LIMITS.bytes, |request| {
                fetch_full(request.body().unwrap())
            })
            .unwrap();
            assert_eq!(actual, expected, "all bytes at size {length}");
            let mut copies = vec![0..24, 24..Input::HEADER_LEN];
            if length != 0 {
                copies.push(Input::HEADER_LEN..Input::HEADER_LEN + length);
            }
            assert_eq!(*spy.copies.borrow(), copies);
        }
    }

    #[test]
    fn selected_bounds_and_header_reject_before_any_body_copy() {
        let bytes = InputArgs {
            user_id: 42,
            nonce: 7,
            body: b"abc",
        }
        .encode()
        .unwrap();
        for offset in [0, 8, 40] {
            let mut invalid = bytes.clone();
            if offset == 40 {
                invalid[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
            } else {
                invalid[offset] ^= 1;
            }
            let spy = Spy {
                bytes: &invalid,
                copies: RefCell::new(Vec::new()),
            };
            let result = Input::with_source(&spy, model::LIMITS.bytes, |request| {
                request.body().map(|_| ())
            });
            assert!(result.is_err() || result.is_ok_and(|selected| selected.is_err()));
            assert!(
                spy.copies
                    .borrow()
                    .iter()
                    .all(|range| range.end <= Input::HEADER_LEN)
            );
        }
        let spy = Spy {
            bytes: &bytes,
            copies: RefCell::new(Vec::new()),
        };
        assert!(Input::with_source(&spy, bytes.len() - 1, |_| ()).is_err());
        assert!(spy.copies.borrow().is_empty());
    }
}
