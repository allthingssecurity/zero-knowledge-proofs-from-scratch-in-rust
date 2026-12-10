// The answers to chapter 13's Rust exercise (mum/examples/ch13_yourturn.rs
// includes this file; mum/tests/ch13_yourturn.rs checks it).

use mum::plonk;
use veil::bignum::Big;

/// Exercise 3a: start at 1; for each row, multiply by its three tops and
/// divide by its three bottoms.
pub fn product(
    cols: &[Vec<Big>; 3],
    seats: &[Vec<Big>; 3],
    plan: &[Vec<Big>; 3],
    beta: &Big,
    gamma: &Big,
) -> Big {
    let k = plonk::clock();
    let card =
        |v: &Big, seat: &Big| k.add(&k.add(v, &k.mul(beta, seat)), gamma);
    let mut z = Big::from_u64(1);
    for row in 0..cols[0].len() {
        for c in 0..3 {
            let top = card(&cols[c][row], &seats[c][row]);
            let bottom = card(&cols[c][row], &plan[c][row]);
            z = k.div(&k.mul(&z, &top), &bottom).expect("not 0");
        }
    }
    z
}

/// Exercise 3b: chapter 13's cheat. x = 2 in rows 1 and 2 (x2 = 4,
/// x3 = 8), and row 3's b holds 22 so that 8 + 22 + 5 = 35. Every row
/// holds; x is 2 in three places and 22 in one.
pub fn cheat(cols: &[Vec<Big>; 3]) -> [Vec<Big>; 3] {
    let n = Big::from_u64;
    let mut c = cols.clone();
    c[0][1] = n(2);
    c[1][1] = n(2);
    c[2][1] = n(4);
    c[0][2] = n(4);
    c[1][2] = n(2);
    c[2][2] = n(8);
    c[0][3] = n(8);
    c[1][3] = n(22);
    c
}
