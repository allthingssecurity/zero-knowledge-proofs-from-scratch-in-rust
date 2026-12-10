//! Chapter 12, your turn: exercise 2, which says right or wrong.
//!   cargo run -q --release --example ch12_yourturn             # yours
//!   cargo run -q --release --example ch12_yourturn -- --answers
//! Exercises 1 and 3 are for a pencil (byhand.py checks them). Answers:
//! code/ch12-kzg/answers/ (mum's tests check them). Needs the Hermez 2^8
//! file (`sh lab/setup.sh` fetches it), and runs from the code folder.

use mum::curve::Point;
use mum::kzg::{self, Opening, Setup};
use mum::poly::{Poly, random_hour};
use mum::ptau;
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch12-kzg/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 2a: a curve of your own, lowest power first. Give
/// it at least four coefficients. Tools: `Poly::from_u64(&kzg::clock(),
/// &[...])`.
fn my_curve() -> Poly {
    Poly::from_u64(&kzg::clock(), &[1])
}

/// YOUR CODE, exercise 2b: open `f` at the hour `z` yourself: the value
/// and the receipt, without calling `kzg::open`. Tools:
/// `kzg::divide(&kzg::clock(), f, z)` gives (quotient, f(z)), and
/// `kzg::commit(setup, &q)` seals a curve.
fn my_open(setup: &Setup, f: &Poly, z: &Big) -> Opening {
    let _ = (setup, f, z); // your code here
    Opening {
        y: Big::zero(),
        w: Point::Infinity,
    }
}

/// YOUR CODE, exercise 2c: Victor's check, without calling
/// `kzg::verify`: e(C - [y]G1 + z·W, [1]G2) = e(W, [s]G2). Tools:
/// `mum::curve::Curve::bn254()` (`add`, `neg`, `mul_fast(k, p)`; the full
/// path, since `Curve` below names something else), `setup.g1[0]` is
/// [1]G1, `setup.g2` and `setup.s2` are [1]G2 and [s]G2, and
/// `mum::bn254::pairing::pairing_check(&[(a, b), (c, d)])` asks whether
/// e(a, b) · e(c, d) = 1.
fn my_check(setup: &Setup, c: &Point, z: &Big, o: &Opening) -> bool {
    let _ = (setup, c, z, o); // your check here
    true
}

pub type Curve = fn() -> Poly;
pub type Open = fn(&Setup, &Poly, &Big) -> Opening;
pub type Check = fn(&Setup, &Point, &Big, &Opening) -> bool;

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

/// Exercise 2: your curve, opened by you at three hours, each checked by
/// mum and by you; then three wrong claims your check must refuse.
pub fn check_all(
    curve: Curve,
    open: Open,
    check: Check,
) -> Result<String, String> {
    let s = hermez()?;
    let k = kzg::clock();
    let f = curve();
    if f.0.len() < 4 {
        return Err("2a: give your curve at least four coefficients".into());
    }
    let c = kzg::commit(&s, &f)?;
    let mut rng = Seeded::new(12);
    let hours: Vec<Big> = (0..3).map(|_| random_hour(&k, &mut rng)).collect();
    let mut opened = Vec::new();
    for z in &hours {
        let o = open(&s, &f, z);
        if o.y != f.eval(&k, z) {
            return Err("2b: your value is not f(z)".into());
        }
        if !kzg::verify(&s, &c, z, &o) {
            return Err("2b: the value is right, but mum refuses your \
                        receipt"
                .into());
        }
        if !check(&s, &c, z, &o) {
            return Err("2c: your check refuses a true opening".into());
        }
        opened.push(o);
    }
    let one = Big::from_u64(1);
    let wrong_value = Opening {
        y: k.add(&opened[0].y, &one),
        w: opened[0].w.clone(),
    };
    if check(&s, &c, &hours[0], &wrong_value) {
        return Err("2c: your check accepts f(z) + 1".into());
    }
    if check(&s, &c, &hours[0], &opened[1]) {
        return Err("2c: your check accepts another hour's opening".into());
    }
    let other = kzg::open(&s, &f.add(&k, &Poly::new(vec![one])), &hours[0])?;
    if check(&s, &c, &hours[0], &other) {
        return Err("2c: your check accepts an opening of another curve".into());
    }
    Ok(format!(
        "2 right: your curve of degree {} opened at three hours, and your \
         check catches three wrong claims",
        f.0.len() - 1
    ))
}

fn main() {
    let answers = std::env::args().nth(1).as_deref() == Some("--answers");
    let r = if answers {
        check_all(answers::curve, answers::open, answers::check)
    } else {
        check_all(my_curve, my_open, my_check)
    };
    match r {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
