// The answers to chapter 11's Rust exercises (mum/examples/ch11_yourturn.rs
// includes this file; mum/tests/ch11_yourturn.rs checks it).

use mum::bn254::g2;
use mum::ceremony::{self as cer, Powers, Record, Secret};
use mum::curve::Curve;
use mum::groth16::{self as g16, Dice};

/// Exercise 2: your own step. Draw three numbers from the system's random
/// bytes (never a seed: a seed anyone can read is no secret), multiply the
/// list with them, publish the record, and let the numbers go out of scope.
pub fn contribution(p: &Powers) -> (Powers, Record) {
    let k = g16::clock();
    let mut dice = Dice::System;
    let x = Secret {
        tau: dice.hour(&k).expect("random bytes"),
        alpha: dice.hour(&k).expect("random bytes"),
        beta: dice.hour(&k).expect("random bytes"),
    };
    cer::contribute(p, &x, "the reader")
}

/// Exercise 3: is [s] the same s in G1 and in G2?
///   e([s]G1, [1]G2) = e([1]G1, [s]G2)
pub fn agrees(p: &Powers) -> bool {
    let one1 = Curve::bn254().g;
    cer::same(&p.tau1[1], &g2::generator(), &one1, &p.tau2[1])
}
