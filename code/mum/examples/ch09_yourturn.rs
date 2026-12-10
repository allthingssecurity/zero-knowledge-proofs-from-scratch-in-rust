//! Chapter 9, your turn: exercises 2 to 4, which say right or wrong.
//!   cargo run -q --release --example ch09_yourturn             # yours
//!   cargo run -q --release --example ch09_yourturn -- 6 35     # your a b
//!   cargo run -q --release --example ch09_yourturn -- --answers
//! Exercise 1 is for a pencil (byhand.py checks it). Answers:
//! code/ch09-real-pairing/answers/ (mum's tests check them). Run it from
//! the `code` folder: exercise 3 reads lab/vectors/bn256Pairing.json.

use mum::bn254::eip197::ecpairing;
use mum::bn254::fp12::Fp12;
use mum::bn254::g2;
use mum::bn254::pairing::pairing;
use mum::curve::Curve;
use mum::eip196::read_vectors;
use std::time::Duration;
use veil::bignum::Big;

#[path = "../../ch09-real-pairing/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 2: return the two sides of the pairing's rule for
/// a and b: e([a]G1, [b]G2), and e(G1, G2) turned a × b times. Tools:
/// `Curve::bn254()` (its `g`, `mul_fast(k, point)`), `g2::generator()`
/// and its `mul(k)`, `pairing(p, q)`, and `pow(k)` on a pairing value.
fn my_sides(a: &Big, b: &Big) -> (Fp12, Fp12) {
    let _ = (a, b); // your two sides here
    (Fp12::one(), Fp12::one())
}

/// YOUR CODE, exercise 3: return the published case's bytes with one byte
/// changed. Which byte you change decides what happens: try a few.
fn my_break(input: &[u8]) -> Vec<u8> {
    input.to_vec() // change one byte here
}

/// YOUR CODE, exercise 4: run `job` ten times; return each run's time
/// (std::time::Instant::now() and .elapsed()).
fn my_time_ten(job: &mut dyn FnMut()) -> Vec<Duration> {
    let _ = job; // ten runs here
    Vec::new()
}

pub struct Mine {
    pub sides: fn(&Big, &Big) -> (Fp12, Fp12),
    pub breaker: fn(&[u8]) -> Vec<u8>,
    pub timer: fn(&mut dyn FnMut()) -> Vec<Duration>,
}

/// Exercise 2: both sides must be the right values, and equal.
pub fn check_sides(mine: &Mine, a: u64, b: u64) -> Result<String, String> {
    let (ab, bb) = (Big::from_u64(a), Big::from_u64(b));
    let (left, right) = (mine.sides)(&ab, &bb);
    let c = Curve::bn254();
    let q = g2::generator();
    let want = pairing(&c.mul_fast(&ab, &c.g), &q.mul(&bb));
    if left != want {
        return Err(format!(
            "2: your left side for a = {a}, b = {b} is not \
                            e([a]G1, [b]G2)"
        ));
    }
    if right != want {
        return Err(format!(
            "2: your right side for a = {a}, b = {b} is not \
                            e(G1, G2)^(a * b)"
        ));
    }
    Ok(format!(
        "2 right: e([{a}]G1, [{b}]G2) = e(G1, G2)^{} = {}...",
        a as u128 * b as u128,
        &left.c0.c0.a.to_dec()[..8]
    ))
}

/// Exercise 3: exactly one byte changed, and the check no longer says 1.
pub fn check_break(mine: &Mine, input: &[u8]) -> Result<String, String> {
    let out = (mine.breaker)(input);
    let changed: Vec<usize> = (0..input.len())
        .filter(|&k| out.get(k) != Some(&input[k]))
        .collect();
    if out.len() != input.len() || changed.len() != 1 {
        return Err(format!(
            "3: change exactly one byte (you changed {} of {}, and the \
             length is {})",
            changed.len(),
            input.len(),
            out.len()
        ));
    }
    let k = changed[0];
    let part = match k % 192 {
        0..=31 => "G1 x",
        32..=63 => "G1 y",
        64..=95 => "G2 x, i part",
        96..=127 => "G2 x, plain part",
        128..=159 => "G2 y, i part",
        _ => "G2 y, plain part",
    };
    let what = match ecpairing(&out) {
        Ok(b) if b[31] == 1 => {
            return Err(format!(
                "3: byte {k} ({part}) changed, and the answer is still 1"
            ));
        }
        Ok(b) => format!("the answer is {} instead of 1", b[31]),
        Err(e) => format!("refused: {e}"),
    };
    Ok(format!(
        "3 right: byte {k} of pair {} ({part}) changed: {what}",
        k / 192
    ))
}

/// Exercise 4: ten times, and their median.
pub fn check_time(mine: &Mine) -> Result<String, String> {
    let c = Curve::bn254();
    let q = g2::generator();
    let mut job = || drop(pairing(&c.g, &q));
    let mut t = (mine.timer)(&mut job);
    if t.len() != 10 || t.iter().any(|d| d.is_zero()) {
        return Err(format!("4: expected 10 timings, got {}", t.len()));
    }
    t.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    Ok(format!(
        "4 right: ten pairings, median {:.1} ms (min {:.1}, max {:.1})",
        ms(t[5]),
        ms(t[0]),
        ms(t[9])
    ))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let answers = args.first().map(String::as_str) == Some("--answers");
    let mine = if answers {
        Mine {
            sides: answers::sides,
            breaker: answers::break_one,
            timer: answers::time_ten,
        }
    } else {
        Mine {
            sides: my_sides,
            breaker: my_break,
            timer: my_time_ten,
        }
    };
    let nums: Vec<u64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let (a, b) = match nums[..] {
        [a, b] => (a, b),
        [] => (6, 35),
        _ => {
            eprintln!("usage: ch09_yourturn [--answers] [A B]");
            std::process::exit(2);
        }
    };
    let path = "lab/vectors/bn256Pairing.json";
    let jeff1 = std::fs::read_to_string(path)
        .map_err(|e| format!("{path}: {e} (run `sh lab/setup.sh vectors`)"))
        .and_then(|t| read_vectors(&t))
        .and_then(|v| {
            v.into_iter()
                .find(|c| c.name == "jeff1")
                .ok_or("no jeff1".into())
        });
    let mut wrong = 0;
    let mut say = |r: Result<String, String>| match r {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            wrong += 1;
        }
    };
    say(check_sides(&mine, a, b));
    say(jeff1.and_then(|v| check_break(&mine, &v.input)));
    say(check_time(&mine));
    if wrong > 0 {
        std::process::exit(1);
    }
}
