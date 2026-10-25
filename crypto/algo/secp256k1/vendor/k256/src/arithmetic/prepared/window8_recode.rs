// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Public width-eight wNAF for a nonnegative 128-bit GLV component.

/// Every output is overwritten. `lo`/`hi` and the sign must be public data.
/// The u16 window deliberately permits 255+1 before the even-window branch.
pub(super) fn recode(lo: u64, hi: u64, negative: bool, output: &mut [i8; 129]) {
    output.fill(0);
    let mut position = 0;
    let mut carry = 0u16;
    while position < 128 || carry != 0 {
        let bits = if position < 64 {
            (lo >> position)
                | if position > 56 {
                    hi << (64 - position)
                } else {
                    0
                }
        } else if position < 128 {
            hi >> (position - 64)
        } else {
            0
        };
        let window = (bits & 255) as u16 + carry;
        if window & 1 == 0 {
            position += 1;
            continue;
        }
        carry = u16::from(window >= 128);
        let digit = window as i16 - ((carry as i16) << 8);
        output[position] = if negative { -digit as i8 } else { digit as i8 };
        position += 8;
    }
}
