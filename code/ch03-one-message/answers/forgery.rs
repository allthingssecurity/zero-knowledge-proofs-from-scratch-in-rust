// Chapter 3, your turn, exercise 3: an answer. Paste the body into
// `my_forgery` in mum/examples/ch03_yourturn.rs, or run the example with
// `-- --answers`. mum/tests/ch03_yourturn.rs checks it.

use mum::clock::Setting;
use mum::schnorr::{self, Proof};
use veil::bignum::Big;

/// Work backwards, like the simulator of section 3.6: the challenge is
/// known before t is chosen, so pick any s and make t = g^s / y^c. Then
/// g^s = t·y^c holds by construction, and no x was needed.
pub fn forge(set: &Setting, y: &Big, weak_c: &Big) -> Proof {
    let s = Big::from_u64(2026); // any number of steps below q will do
    let t = schnorr::simulate(set, y, weak_c, &s);
    Proof { t, s }
}
