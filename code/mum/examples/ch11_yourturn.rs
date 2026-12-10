//! Chapter 11, your turn: exercises 2 and 3, which say right or wrong.
//!   cargo run -q --release --example ch11_yourturn             # yours
//!   cargo run -q --release --example ch11_yourturn -- --answers
//! Exercise 1 is for a pencil (byhand.py checks it). Answers:
//! code/ch11-ceremony/answers/ (mum's tests check them).

use mum::ceremony::{self as cer, Powers, Record, Secret};
use mum::groth16::Dice;
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch11-ceremony/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 2: add your own step to the book's ceremony. You
/// get the list after Asha, Ben and Chen. Return the new list and your
/// record. Tools: `Dice::System` and its `hour(&clock)`, the clock
/// `mum::groth16::clock()`, `Secret { tau, alpha, beta }` and
/// `cer::contribute(p, &secret, "your name")`.
fn my_contribution(p: &Powers) -> (Powers, Record) {
    let one = Big::from_u64(1); // your numbers here: 1 changes nothing
    let x = Secret {
        tau: one.clone(),
        alpha: one.clone(),
        beta: one,
    };
    cer::contribute(p, &x, "me")
}

/// YOUR CODE, exercise 3: true when [s] is the same s in the G1 list and
/// the G2 list. Tools: `cer::same(a, b, c, d)` asks e(a, b) = e(c, d);
/// `mum::curve::Curve::bn254().g` and `mum::bn254::g2::generator()` are
/// [1]G1 and [1]G2; [s] is `p.tau1[1]` and `p.tau2[1]`.
fn my_agrees(p: &Powers) -> bool {
    let _ = p; // your check here
    true
}

/// The book's ceremony, small: Asha, Ben and Chen on 8-row powers.
pub fn book_ceremony() -> Powers {
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let k = mum::groth16::clock();
    let mut p = Powers::start(8);
    for name in ["Asha", "Ben", "Chen"] {
        let x = Secret {
            tau: dice.hour(&k).expect("seeded"),
            alpha: dice.hour(&k).expect("seeded"),
            beta: dice.hour(&k).expect("seeded"),
        };
        p = cer::contribute(&p, &x, name).0;
    }
    p
}

/// Exercise 2: your step must pass every check and change s.
pub fn check_contribution(
    mine: fn(&Powers) -> (Powers, Record),
) -> Result<String, String> {
    let old = book_ceremony();
    let (new, rec) = mine(&old);
    let mut dice = Dice::Seeded(Seeded::new(1));
    let checks = cer::check_step(&old, &new, &rec)
        .into_iter()
        .chain(cer::check_powers(&new, &mut dice)?);
    for c in checks {
        if !c.ok {
            return Err(format!("2: refused: {}", c.what));
        }
    }
    if new.tau1[1] == old.tau1[1] {
        return Err("2: every check passes, but [s] did not change: \
                    your number was 1"
            .into());
    }
    Ok(
        "2 right: your step passes every check, and s is now the product \
        of four people's numbers"
            .into(),
    )
}

/// Exercise 3: Ben's cheat multiplies the G1 list by one number and the
/// G2 list by another; your check must refuse it and pass the book's.
pub fn check_agrees(mine: fn(&Powers) -> bool) -> Result<String, String> {
    let start = Powers::start(4);
    let n = Big::from_u64;
    let ben = Secret {
        tau: n(3),
        alpha: n(5),
        beta: n(7),
    };
    let (mut cheat, _) = cer::contribute(&start, &ben, "Ben");
    let other = Secret {
        tau: n(4),
        alpha: n(5),
        beta: n(7),
    };
    cheat.tau2 = cer::contribute(&start, &other, "Ben").0.tau2;
    match (mine(&book_ceremony()), mine(&cheat)) {
        (true, false) => Ok("3 right: the book's list passes, Ben's \
                             cheat is caught"
            .into()),
        (false, _) => Err("3: your check refuses the book's list".into()),
        (true, true) => Err("3: Ben's cheat gets past your check".into()),
    }
}

fn main() {
    let answers = std::env::args().nth(1).as_deref() == Some("--answers");
    let (c, a) = if answers {
        (
            answers::contribution as fn(&Powers) -> (Powers, Record),
            answers::agrees as fn(&Powers) -> bool,
        )
    } else {
        (
            my_contribution as fn(&Powers) -> (Powers, Record),
            my_agrees as fn(&Powers) -> bool,
        )
    };
    let mut ok = true;
    for r in [check_contribution(c), check_agrees(a)] {
        match r {
            Ok(s) => println!("{s}"),
            Err(e) => {
                println!("not yet: {e}");
                ok = false;
            }
        }
    }
    if !ok {
        std::process::exit(1);
    }
}
