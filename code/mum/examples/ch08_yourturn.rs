//! Chapter 8, your turn: exercise 4, which says right or wrong.
//!   cargo run -q --release --example ch08_yourturn             # yours
//!   cargo run -q --release --example ch08_yourturn -- 2 3 6    # your a b c
//!   cargo run -q --release --example ch08_yourturn -- --answers
//! Exercises 1 to 3 are for a pencil (byhand.py checks them). Answers:
//! code/ch08-pairing-idea/answers/ (mum's tests check them).

use mum::toypairing::{self as toy, Pt, Toy};

#[path = "../../ch08-pairing-idea/answers/mine.rs"]
pub mod answers;

/// YOUR CODE: Victor's check. `pa`, `pb` and `pc` are Peggy's numbers a, b
/// and c, hidden as [a]P, [b]P and [c]P on the toy curve `t`. Return true
/// when c = a × b (counted on the clock of steps, r hours), without
/// knowing a, b or c. Tools: `t.pairing(x, y)` and `t.base`, the point P
/// (section 8.7).
fn my_check(t: &Toy, pa: Pt, pb: Pt, pc: Pt) -> bool {
    let _ = (t, pa, pb, pc); // your check here
    true
}

pub type Check = fn(&Toy, Pt, Pt, Pt) -> bool;

/// Every a, b and c from 0 to r - 1 on the 59-hour toy curve (125
/// claims, 25 true), then the 11- and 67-hour curves.
pub fn check_all(mine: Check) -> Result<String, String> {
    let mut count = 0;
    for p in [59, 11, 67] {
        let t = Toy::new(p).expect("a toy curve");
        let r = t.r;
        for a in 0..r {
            for b in 0..r {
                for c in 0..r {
                    let (pa, pb, pc) = (t.hide(a), t.hide(b), t.hide(c));
                    let truth = a * b % r == c;
                    if mine(&t, pa, pb, pc) != truth {
                        let what = if truth { "true" } else { "false" };
                        return Err(format!(
                            "on the {p}-hour curve, a = {a}, b = {b}, c = {c} \
                             is {what} ({a} * {b} = {} on the {r}-hour \
                             clock), but your check said the opposite",
                            a * b % r
                        ));
                    }
                    count += 1;
                }
            }
        }
    }
    Ok(format!(
        "4 right: {count} claims on the 59-, 11- and 67-hour curves, \
         every one judged correctly"
    ))
}

/// The reader's own claim, on the 59-hour curve.
fn own_claim(mine: Check, a: u64, b: u64, c: u64) {
    let t = Toy::new(59).expect("the 59-hour toy curve");
    let r = t.r;
    let (pa, pb, pc) = (t.hide(a), t.hide(b), t.hide(c));
    println!("Your claim on the 59-hour toy curve: {a} * {b} = {c}");
    println!(
        "  hidden: [a]P = {}, [b]P = {}, [c]P = {}",
        toy::show_pt(pa),
        toy::show_pt(pb),
        toy::show_pt(pc)
    );
    println!(
        "  e([a]P, [b]P) = {}, e([c]P, P) = {}",
        toy::show(t.pairing(pa, pb)),
        toy::show(t.pairing(pc, t.base))
    );
    let truth = (a % r) * (b % r) % r == c % r;
    let said = mine(&t, pa, pb, pc);
    println!(
        "  on the {r}-hour clock {} * {} = {}, and c is {}: the claim is {}",
        a % r,
        b % r,
        (a % r) * (b % r) % r,
        c % r,
        if truth { "true" } else { "false" }
    );
    println!(
        "  your check says {}: {}",
        if said { "accept" } else { "reject" },
        if said == truth { "right" } else { "not yet" }
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let answers = args.first().map(String::as_str) == Some("--answers");
    let mine: Check = if answers { answers::check } else { my_check };
    let nums: Vec<u64> = args
        .iter()
        .filter(|a| *a != "--answers")
        .filter_map(|a| a.parse().ok())
        .collect();
    if nums.len() == 3 {
        own_claim(mine, nums[0], nums[1], nums[2]);
        return;
    }
    if !(args.is_empty() || args == ["--answers"]) {
        eprintln!("usage: ch08_yourturn [--answers] [A B C]");
        std::process::exit(2);
    }
    match check_all(mine) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
