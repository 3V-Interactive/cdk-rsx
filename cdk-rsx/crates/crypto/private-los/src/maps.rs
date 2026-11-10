//! Reproducible public geometry. All maps are prefixes of the same distributed
//! 8-by-8 set of unit segments; none lies on an outer supporting boundary.

use crate::program::Wall;

/// Segment `t` uses bit-reversed Morton coordinates, so the small prefixes
/// spread through the board before filling in the intervening positions.
const fn walls<const N: usize>() -> [Wall; N] {
    let mut result = [Wall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
    }; N];
    let mut t = 0;
    while t < N {
        let i = ((t & 1) << 2) | ((t & 4) >> 1) | ((t & 16) >> 4);
        let j = ((t & 2) << 1) | ((t & 8) >> 2) | ((t & 32) >> 5);
        let x = (2 * i + 1) as u8;
        let y = (2 * j + 1) as u8;
        let parity = (i ^ (i >> 1) ^ (i >> 2) ^ j ^ (j >> 1) ^ (j >> 2)) & 1;
        result[t] = if parity == 0 {
            Wall {
                x1: x,
                y1: y,
                x2: x + 1,
                y2: y,
            }
        } else {
            Wall {
                x1: x,
                y1: y,
                x2: x,
                y2: y + 1,
            }
        };
        t += 1;
    }
    result
}

pub const WALLS_0: [Wall; 0] = walls();
pub const WALLS_4: [Wall; 4] = walls();
pub const WALLS_16: [Wall; 16] = walls();
pub const WALLS_64: [Wall; 64] = walls();
