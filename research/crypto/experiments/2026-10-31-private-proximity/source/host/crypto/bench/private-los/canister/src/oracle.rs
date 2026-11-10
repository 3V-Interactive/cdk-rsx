//! Ordinary signed-integer predicate oracles. Never timed.
use cdk_rsx_crypto_private_los::Program;
type Point = (i64, i64);
fn cross(a: Point, b: Point, c: Point) -> i64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}
fn on(a: Point, b: Point, p: Point) -> bool {
    cross(a, b, p) == 0
        && a.0.min(b.0) <= p.0
        && p.0 <= a.0.max(b.0)
        && a.1.min(b.1) <= p.1
        && p.1 <= a.1.max(b.1)
}
fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    let (p, q, r, s) = (
        cross(a, b, c),
        cross(a, b, d),
        cross(c, d, a),
        cross(c, d, b),
    );
    (p == 0 && on(a, b, c))
        || (q == 0 && on(a, b, d))
        || (r == 0 && on(c, d, a))
        || (s == 0 && on(c, d, b))
        || (((p < 0 && q > 0) || (p > 0 && q < 0)) && ((r < 0 && s > 0) || (r > 0 && s < 0)))
}
pub fn visible(program: &Program, alice: u8, bob: u8) -> bool {
    if alice == bob {
        return true;
    }
    let point = |p: u8| (2 * i64::from(p & 15) + 1, 2 * i64::from(p >> 4) + 1);
    let (a, b) = (point(alice), point(bob));
    !program.walls.iter().any(|w| {
        intersects(
            a,
            b,
            (2 * i64::from(w.x1), 2 * i64::from(w.y1)),
            (2 * i64::from(w.x2), 2 * i64::from(w.y2)),
        )
    })
}

/// Axiswise signed distance on the original unsigned 0..15 coordinates.
/// This does not evaluate gates, wrap four-bit subtraction, or inspect walls.
pub fn proximity(alice: u8, bob: u8, radius: u8) -> bool {
    let dx = (i64::from(alice & 15) - i64::from(bob & 15)).abs();
    let dy = (i64::from(alice >> 4) - i64::from(bob >> 4)).abs();
    dx <= i64::from(radius) && dy <= i64::from(radius)
}
