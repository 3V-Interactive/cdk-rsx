// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Raw public 128-bit wNAF primitive, shared verbatim with boundary tests.
struct Width<const W: usize>;
impl<const W: usize> Width<W> {
    const VALID: () = assert!(W >= 3 && W <= 6);
}

/// Write nonzero digits into the caller's zeroed final row. All inputs public.
pub(super) fn recode<const W: usize>(lo: u64, hi: u64, negative: bool, output: &mut [i8; 129]) {
    let () = Width::<W>::VALID;
    debug_assert!(output.iter().all(|&digit| digit == 0));
    let mut position = 0;
    let mut carry = 0u16;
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
        let window = (bits & ((1 << W) - 1)) as u16 + carry;
        if window & 1 == 0 {
            position += 1;
            continue;
        }
        carry = u16::from(window >= 1 << (W - 1));
        let digit = window as i16 - ((carry as i16) << W);
        output[position] = if negative { -digit as i8 } else { digit as i8 };
        position += W;
    }
}
