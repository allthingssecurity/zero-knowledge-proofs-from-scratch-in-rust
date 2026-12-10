//! Chapter 13, your turn: exercise 3, which says right or wrong.
//!   cargo run -q --release --example ch13_yourturn             # yours
//!   cargo run -q --release --example ch13_yourturn -- --answers
//! Exercise 1 is for a pencil (byhand.py checks it), exercise 2 is
//! `sh ch13-plonk/prove.sh between`. Answers: code/ch13-plonk/answers/
//! (mum's tests check them). Needs the Hermez 2^8 file (`sh
//! lab/setup.sh` fetches it), and runs from the code folder.

use mum::circuit::{self, clock254};
use mum::groth16::Dice;
use mum::kzg::Setup;
use mum::plonk::gates::{self, running_product};
use mum::plonk::{self, Circuit, prove, verify};
use mum::ptau;
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch13-plonk/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 3a: the running product after the last row, from
/// the three columns, the seats and the plan, without calling
/// `gates::running_product`. Each place is value + beta·seat + gamma on
/// top and value + beta·(its seat in the plan) + gamma underneath; start
/// at 1, multiply by the tops, divide by the bottoms. Tools: `k.add`,
/// `k.mul` and `k.div(a, b)` (an Option) on `let k = plonk::clock();`.
fn my_product(
    cols: &[Vec<Big>; 3],
    seats: &[Vec<Big>; 3],
    plan: &[Vec<Big>; 3],
    beta: &Big,
    gamma: &Big,
) -> Big {
    let _ = (cols, seats, plan, beta, gamma); // your code here
    Big::zero()
}

/// YOUR CODE, exercise 3b: a cheat on the cubic. You get Peggy's true
/// columns for x = 3 (rows: the public 35, x·x = x2, x2·x = x3,
/// x3 + x + 5 = out; columns a, b, c; `cols[1][3]` is row 3's b). Change
/// them so that every row still holds but at least one copy breaks.
fn my_break(cols: &[Vec<Big>; 3]) -> [Vec<Big>; 3] {
    cols.clone() // your change here
}

pub type Product =
    fn(&[Vec<Big>; 3], &[Vec<Big>; 3], &[Vec<Big>; 3], &Big, &Big) -> Big;
pub type Break = fn(&[Vec<Big>; 3]) -> [Vec<Big>; 3];

/// The Hermez 2^8 file, through chapter 11's reader.
pub fn hermez() -> Result<Setup, String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../lab/ptau/powersOfTau28_hez_final_08.ptau"
    );
    let b = std::fs::read(path)
        .map_err(|e| format!("{path}: {e} (run `sh lab/setup.sh`)"))?;
    Setup::from_ptau(&ptau::read(&b)?)
}

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

/// Exercise 3: your running product against mum's, on Peggy's columns
/// and on yours; then your cheat: rows hold, a copy breaks, mum's prover
/// refuses, and a proof forced through anyway is refused by Victor.
pub fn check_all(product: Product, cheat: Break) -> Result<String, String> {
    let k = plonk::clock();
    let b = circuit::cubic(clock254(), 3, 35);
    let c = Circuit::new(&b.r1cs)?;
    let mut cols = c.layout.columns(&c.layout.values(&k, &b.values));
    for col in cols.iter_mut() {
        col.resize(c.domain.n, Big::zero());
    }
    let seats = gates::seats(&k, &c.domain.hours);
    let mut rng = Seeded::new(13);
    let mut dice = Dice::Seeded(Seeded::new(14));
    let (beta, gamma) = (dice.hour(&k)?, dice.hour(&k)?);
    let theirs = |cols: &[Vec<Big>; 3]| {
        let s = running_product(&k, cols, &seats, &c.plan, &beta, &gamma);
        s[s.len() - 1].after.clone()
    };
    // 3a: on Peggy's columns and on a scrambled copy
    let mut scrambled = cols.clone();
    scrambled[rng.below(3)][rng.below(4)] = n(rng.next_u64());
    for (what, cs) in
        [("Peggy's columns", &cols), ("changed columns", &scrambled)]
    {
        if product(cs, &seats, &c.plan, &beta, &gamma) != theirs(cs) {
            return Err(format!(
                "3a: your product differs from mum's on {what}"
            ));
        }
    }
    // 3b: the cheat
    let mut bad = cheat(&cols);
    for col in bad.iter_mut() {
        col.resize(c.domain.n, Big::zero());
    }
    let failing = c.layout.failing(&k, &bad, &[n(35)]);
    if let Some(r) = failing.first() {
        return Err(format!(
            "3b: row {r} no longer holds; keep every row true"
        ));
    }
    if theirs(&bad) == n(1) {
        return Err("3b: every copy still matches: break one".into());
    }
    let s = hermez()?;
    let vk = plonk::setup(&c, &s)?;
    let mut quiet = |_: String| {};
    let public = [n(35)];
    if prove::prove_columns(
        &c,
        &s,
        &vk,
        bad.clone(),
        &public,
        &mut dice,
        false,
        &mut quiet,
    )
    .is_ok()
    {
        return Err("3b: mum's prover should refuse your columns".into());
    }
    let p = prove::prove_columns(
        &c, &s, &vk, bad, &public, &mut dice, true, &mut quiet,
    )?;
    if verify::verify(&vk, &public, &p)? {
        return Err("3b: Victor accepted a broken wire".into());
    }
    Ok(
        "2 right: your running product matches mum's, and your cheat's \
        rows all hold, its product does not come back to 1, and Victor \
        refuses the proof"
            .into(),
    )
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let r = if answers {
        check_all(answers::product, answers::cheat)
    } else {
        check_all(my_product, my_break)
    };
    match r {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
