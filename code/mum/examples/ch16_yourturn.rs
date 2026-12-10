//! Chapter 16, your turn: three exercises in Rust, which say right or
//! wrong.
//!   cargo run -q --release --example ch16_yourturn             # yours
//!   cargo run -q --release --example ch16_yourturn -- --answers
//! Answers: code/ch16-what-goes-wrong/answers/ (mum's tests check them).
//! Exercise 2 needs the Hermez 2^8 file (`sh lab/setup.sh` fetches it);
//! run from the code folder.

use mum::circuit::{Builder, clock254};
use mum::claims;
use mum::flaws;
use mum::groth16::Dice;
use mum::kzg::Setup;
use mum::plonk::transcript::{self, Hashing};
use mum::plonk::{self, Circuit, prove, verify};
use mum::ptau;
use mum::r1cs::Sum;
use mum::seeded::Seeded;
use mum::toolbox::{number, sub};
use veil::bignum::Big;

#[path = "../../ch16-what-goes-wrong/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 1: the row `is_equal` below forgot. You get the
/// builder, the difference d = x - y and the wire `out`; add the missing
/// row with `b.require(left, right, result, "what it checks")`, where
/// each of the three is a `Sum` (`Sum::wire(out)`, `d.clone()`,
/// `Sum::default()` for 0). Run the example first with nothing here: the
/// search prints a second witness, and that is your clue.
fn my_fix(b: &mut Builder, d: &Sum, out: usize) {
    let _ = (b, d, out); // your row here
}

/// YOUR CODE, exercise 2: the forger's public number. She proved the
/// cubic for x = 35 with a careless transcript, added `shift` to T, and
/// the hash then gave `xi`; the circuit has n rows. Return the public
/// number that makes the careless check pass. Tools on
/// `let k = plonk::clock();`: `k.sub`, `k.mul`, and `Big::from_u64`.
/// (Hint: section 16.6's formula, with the first public number.)
fn my_forged_number(x: &Big, shift: &Big, xi: &Big, n: u64) -> Big {
    let _ = (shift, xi, n); // your formula here
    x.clone()
}

/// YOUR CODE, exercise 3: a cheat test for chapter 5's `born_before`.
/// `w` is Leo's honest witness (born 20090302, cutoff 20081211), whose
/// last row, "date < cutoff", fails; `names[i]` is wire i's name ("d[31]"
/// is the bit of d worth 2^31). Change wires so that "date < cutoff"
/// holds and exactly one other row fails: a cheat that only that row
/// stops. Keep the cutoff and Leo's date as they are.
fn my_cheat(w: &mut [Big], names: &[String]) {
    let _ = (w, names); // your change here
}

pub type Fix = fn(&mut Builder, &Sum, usize);
pub type Forged = fn(&Big, &Big, &Big, u64) -> Big;
pub type Cheat = fn(&mut [Big], &[String]);

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

/// The circuit we provide: "out is 1 if x equals y, else 0", on the
/// 17-hour clock, from chapter 5's "is it zero?" applied to x - y. Wires:
/// x and y public; inv (1 / (x - y), or 0) and out private. One row is
/// missing: `fix` adds it.
pub fn is_equal(x: u64, y: u64, fix: Fix) -> Builder {
    let mut b = Builder::new(flaws::clock17());
    let (xw, yw) = (b.public("x", x), b.public("y", y));
    let d = b.diff(xw, yw);
    let v = b.value(&d);
    let inv = b.clock().inv(&v).unwrap_or_else(Big::zero);
    let inv = b.private_big("inv", inv);
    let out = b.private("out", v.is_zero() as u64);
    let one_minus_out = sub(&b, &number(&b, 1), &Sum::wire(out));
    b.require(
        &d,
        &Sum::wire(inv),
        &one_minus_out,
        "d times inv is 1 - out",
    );
    fix(&mut b, &d, out);
    b
}

/// Exercise 1: the second-witness search over every x, y, inv and out on
/// the 17-hour clock. Right when every (x, y) has a witness and every
/// witness's out says whether x equals y. (When x equals y, d is 0 and
/// inv may be anything: that is fine, inv is only a helper. What must
/// never be free is the answer.)
pub fn check_fix(fix: Fix) -> Result<String, String> {
    for x in 0..17 {
        for y in 0..17 {
            let b = is_equal(x, y, fix);
            let found = flaws::witnesses(&b.r1cs, &[n(x), n(y)])?;
            let want = n((x == y) as u64);
            if found.is_empty() {
                return Err(format!("1: x = {x}, y = {y} has no witness"));
            }
            if let Some(w) = found.iter().find(|w| w[4] != want) {
                return Err(format!(
                    "1: x = {x}, y = {y} has {} witnesses, among them \
                     inv = {}, out = {}",
                    found.len(),
                    w[3].to_dec(),
                    w[4].to_dec()
                ));
            }
        }
    }
    Ok(
        "1 right: for every x and y, every witness's out is the true answer"
            .into(),
    )
}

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

/// Exercise 2: the forgery against the careless check, with your number.
pub fn check_forged(forged: Forged) -> Result<String, String> {
    let b = mum::circuit::cubic(clock254(), 3, 35);
    let c = Circuit::new(&b.r1cs)?;
    let s = hermez()?;
    let vk = plonk::setup(&c, &s)?;
    let mut dice = Dice::Seeded(Seeded::new(16));
    let shift = n(5);
    let mut quiet = |_: String| {};
    let (p, _) = prove::forge_weak(
        &c, &s, &vk, &b.values, &mut dice, &shift, 0, &mut quiet,
    )?;
    // xi does not depend on the public number: no hash saw it
    let xi = transcript::challenges_with(
        Hashing::LeavesOutPublic,
        &vk,
        &[n(35)],
        &p,
    )
    .xi;
    let yours = forged(&n(35), &shift, &xi, c.domain.n as u64);
    if yours == n(35) {
        return Err("2: 35 is the true number: the forger wants another".into());
    }
    if !verify::verify_with(
        Hashing::LeavesOutPublic,
        &vk,
        std::slice::from_ref(&yours),
        &p,
    )? {
        return Err("2: the careless check refuses your number".into());
    }
    if verify::verify(&vk, &[yours], &p)? {
        return Err("2: the real check accepted it: impossible".into());
    }
    Ok(
        "2 right: the careless check accepts your number, the real one \
        refuses it"
            .into(),
    )
}

/// Exercise 3: your cheat against `born_before`, and against the same
/// circuit with the one row your cheat breaks forgotten.
pub fn check_cheat(cheat: Cheat) -> Result<String, String> {
    let (cutoff, leo) = (20081211, 20090302);
    let b = claims::born_before(cutoff, n(leo), true);
    let r = &b.r1cs;
    let mut w = b.values.clone();
    cheat(&mut w, &r.names);
    if w[1] != n(cutoff) || w[2] != n(leo) {
        return Err("3: keep the cutoff and Leo's date as they are".into());
    }
    let failing = r.failing(&w);
    let last = r.rows.len() - 1;
    if failing.contains(&last) {
        return Err("3: \"date < cutoff\" still fails: flip the answer".into());
    }
    if failing.len() != 1 {
        return Err(format!(
            "3: {} rows fail; make exactly one row stop your cheat",
            failing.len()
        ));
    }
    let what = r.rows[failing[0]].what.clone();
    let mut forgetful = b.clone();
    flaws::forget(&mut forgetful, &what);
    if !forgetful.r1cs.failing(&w).is_empty() {
        return Err("3: without that row your cheat should pass".into());
    }
    Ok(format!(
        "3 right: Leo's \"date < cutoff\" holds, only row {} (\"{what}\") \
         stops him, and a circuit without it lets him in",
        failing[0] + 1
    ))
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let results = if answers {
        [
            check_fix(answers::fix),
            check_forged(answers::forged_number),
            check_cheat(answers::cheat),
        ]
    } else {
        [
            check_fix(my_fix),
            check_forged(my_forged_number),
            check_cheat(my_cheat),
        ]
    };
    let mut wrong = false;
    for r in results {
        match r {
            Ok(s) => println!("{s}"),
            Err(e) => {
                println!("not yet: {e}");
                wrong = true;
            }
        }
    }
    if wrong {
        std::process::exit(1);
    }
}
