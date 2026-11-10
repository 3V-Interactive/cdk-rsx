// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Signed width-8/10/12/14 NAF of a public nonnegative 128-bit GLV component.

/// Every output is overwritten. The i32 window includes max-window-plus-carry;
/// i16 digits preserve the full signed range through width14 without truncation.
pub(super) fn recode<const W: usize>(lo: u64, hi: u64, negative: bool, out: &mut [i16; 129]) {
    assert!(matches!(W, 8 | 10 | 12 | 14));
    out.fill(0);
    let mut position = 0;
    let mut carry = 0i32;
    while position < 128 || carry != 0 {
        let bits = if position < 64 {
            (lo >> position)
                | if position > 64 - W {
                    hi << (64 - position)
                } else {
                    0
                }
        } else if position < 128 {
            hi >> (position - 64)
        } else {
            0
        };
        let window = (bits & ((1 << W) - 1)) as i32 + carry;
        if window & 1 == 0 {
            position += 1;
            continue;
        }
        carry = i32::from(window >= (1 << (W - 1)));
        let digit = (window - (carry << W)) as i16;
        out[position] = if negative { -digit } else { digit };
        position += W;
    }
}
