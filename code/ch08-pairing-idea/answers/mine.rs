// The answer to chapter 8's Rust exercise (mum/examples/ch08_yourturn.rs
// includes this file; mum/tests/ch08_yourturn.rs checks it).

use mum::toypairing::{Pt, Toy};

/// Exercise 4: Victor's check for a hidden product. The pairing turns
/// [a]P and [b]P into e(P, P)^(a × b), and [c]P and P into e(P, P)^c.
/// The two hands point the same way exactly when a × b = c on the clock
/// of steps. Victor never learns a, b or c.
pub fn check(t: &Toy, pa: Pt, pb: Pt, pc: Pt) -> bool {
    t.pairing(pa, pb) == t.pairing(pc, t.base)
}
