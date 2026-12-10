//! Chapter 10, your turn: exercise 4, which says right or wrong.
//!   cargo run -q --release --example ch10_yourturn             # yours
//!   cargo run -q --release --example ch10_yourturn -- --answers
//! Exercise 1 is for a pencil (byhand.py checks it); exercises 2 and 3 use
//! prove.sh and `mum groth16 anatomy`. Answers: code/ch10-groth16/answers/
//! (mum's tests check them).

use mum::bn254::g2::G2;
use mum::circuit::{clock254, cubic};
use mum::curve::Point;
use mum::groth16::{self as g16, Dice, Proof, Waste};
use mum::r1cs::R1cs;
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch10-groth16/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 4: chapter 6's cheat has only x = 4 (her wires are
/// `cheat`; they break row 3, since 64 + 4 + 5 is 73). You hold the
/// setup's waste `w`. Return a proof Victor accepts for the public number
/// 35. Tools: `w.wires_at_s(r1cs, &k)` gives each wire's [A_j(s), B_j(s),
/// C_j(s)] and Z(s); `w.tie(&at[j], &k)`; the clock `k = g16::clock()`
/// with `add`, `sub`, `mul` and `div`; `mum::curve::Curve::bn254()` (or
/// `use mum::curve::Curve;` at the top) and its `mul_fast(n, &c.g)`;
/// `mum::bn254::g2::generator().mul_fast(n)`.
fn my_forge(w: &Waste, r1cs: &R1cs, cheat: &[Big]) -> Proof {
    let _ = (w, r1cs, cheat); // your proof here
    Proof {
        a: Point::Infinity,
        b: G2::Infinity,
        c: Point::Infinity,
    }
}

/// Exercise 4: a fresh setup of the cubic (its waste kept), your forger,
/// and Victor's check for 35.
pub fn check_forge(
    forger: fn(&Waste, &R1cs, &[Big]) -> Proof,
) -> Result<String, String> {
    let r1cs = g16::with_public_rows(&cubic(clock254(), 3, 35).r1cs);
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let waste = Waste::draw(&mut dice, r1cs.rows.len())?;
    let (pk, vk) = g16::setup(&r1cs, &waste);
    let cheat = cubic(clock254(), 4, 35).values;
    let zero = Big::zero();
    if g16::prove(&pk, &r1cs, &cheat, (&zero, &zero)).is_ok() {
        return Err("4: the prover took x = 4: that should not happen".into());
    }
    let proof = forger(&waste, &r1cs, &cheat);
    if g16::verify(&vk, &[Big::from_u64(35)], &proof)? {
        Ok(
            "4 right: Victor accepts your proof for 35, made from x = 4 \
            and the waste"
                .into(),
        )
    } else {
        Err("4: Victor rejects your proof for 35".into())
    }
}

fn main() {
    let answers = std::env::args().nth(1).as_deref() == Some("--answers");
    let forger = if answers { answers::forge } else { my_forge };
    match check_forge(forger) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
