//! Chapter 6, your turn: exercise 4, which says right or wrong.
//!   cargo run -q --release --example ch06_yourturn             # yours
//!   cargo run -q --release --example ch06_yourturn -- --answers
//! Exercises 1 to 3 are for a pencil (byhand.py checks them). Answers:
//! code/ch06-polynomials/answers/ (mum's tests check them).

use mum::circuit::clock254;
use mum::claims::between;
use mum::poly::random_hour;
use mum::qap::Qap;
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch06-polynomials/answers/mine.rs"]
pub mod answers;

/// YOUR CODE for 4: Victor's one-point check for chapter 5's "my secret
/// number is between 18 and 120", with Peggy's number x and Victor's hour
/// s. Build the circuit, its QAP and Peggy's curves A, B, C and H, then
/// check A(s) * B(s) - C(s) = H(s) * Z(s). Return Victor's verdict.
/// Tools: `Qap::new`, `Qap::totals`, `mum::poly::interpolate`, and
/// `Poly`'s `mul`, `sub`, `divrem` and `eval` (section 6.9).
fn my_check(x: u64, s: &Big) -> bool {
    let b = between(18, 120, Big::from_u64(x));
    let _ = (b, s); // your QAP and your check here
    false
}

pub type Check = fn(u64, &Big) -> bool;

/// Peggy's numbers that must pass, and cheats' numbers that must not,
/// each at 5 of Victor's random hours.
pub fn check(mine: Check) -> Result<String, String> {
    let clock = clock254();
    let mut rng = Seeded::new(20261210);
    for x in [19, 18, 120, 77] {
        for _ in 0..5 {
            if !mine(x, &random_hour(&clock, &mut rng)) {
                return Err(format!("4: Peggy's x = {x} is rejected"));
            }
        }
    }
    for x in [17, 121, 0, 127] {
        for _ in 0..5 {
            if mine(x, &random_hour(&clock, &mut rng)) {
                return Err(format!("4: a cheat with x = {x} is accepted"));
            }
        }
    }
    Ok(
        "4 right: x = 19, 18, 120 and 77 pass at 5 random hours each;\n  \
         17, 121, 0 and 127 are caught at every one"
            .to_string(),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mine: Check = if args.is_empty() {
        my_check
    } else if args == ["--answers"] {
        answers::check
    } else {
        eprintln!("usage: ch06_yourturn [--answers]");
        std::process::exit(2);
    };
    let b = between(18, 120, Big::from_u64(19));
    let q = Qap::new(&b.r1cs);
    println!(
        "4. \"between 18 and 120\": {} rows at the hours 1 to {}; Z has \
         degree {}",
        q.rows(),
        q.rows(),
        q.z.degree().unwrap_or(0)
    );
    match check(mine) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
