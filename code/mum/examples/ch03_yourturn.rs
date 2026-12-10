//! Chapter 3, your turn: three exercises that say right or wrong.
//!   cargo run -q --release --example ch03_yourturn               # all three
//!   cargo run -q --release --example ch03_yourturn -- schnorr T S
//!   cargo run -q --release --example ch03_yourturn -- rewind X
//!   cargo run -q --release --example ch03_yourturn -- --answers
//! Exercise 3 is the function `my_forgery` below: write it, then run the
//! example. Answers: code/ch03-one-message/answers/ (tests check them).

use mum::clock::{Clock, Setting};
use mum::login;
use mum::schnorr::{self, About, Hashing, Proof};
use veil::bignum::Big;

#[path = "../../ch03-one-message/answers/forgery.rs"]
pub mod answers;

/// YOUR FORGERY. Alice's y is public; her password is not, and neither is
/// her x. The careless server below makes its challenge from a hash of
/// nothing, so it is the same number at every login: `weak_c`. Return a
/// proof (t, s) that this server accepts as Alice's.
fn my_forgery(set: &Setting, y: &Big, weak_c: &Big) -> Proof {
    let _ = (set, y, weak_c); // write your forgery here
    Proof {
        t: Big::from_u64(1),
        s: Big::zero(),
    }
}

/// Exercise 1, on the 23-hour clock with g = 2: Peggy's secret x = 9,
/// her nonce r = 4, Victor's challenge c = 5. What are t and s?
pub fn check_schnorr(t: u64, s: u64) -> Result<String, String> {
    let set = Setting::tiny();
    let (x, r, c) = (Big::from_u64(9), Big::from_u64(4), Big::from_u64(5));
    let y = set.g_to(&x);
    let (tb, sb) = (Big::from_u64(t), Big::from_u64(s));
    if tb != schnorr::commit(&set, &r) {
        return Err(format!("t = {t} is not 2^4 on the 23-hour clock"));
    }
    if sb != schnorr::respond(&set, &x, &r, &c) {
        return Err(format!("s = {s} is not 4 + 5 · 9 on the 11-hour clock"));
    }
    let ok = schnorr::check(&set, &y, &tb, &c, &sb);
    let verdict = if ok { "passes" } else { "fails" };
    Ok(format!(
        "right: t = {t}, s = {s}, and Victor's check 2^{s} = {t} · 6^5 {verdict}"
    ))
}

/// Exercise 2, on the 47-hour clock with g = 2 (its walk visits 23
/// hours): y = 9; Peggy used t = 37 twice, answering c = 6 with s = 8 and
/// c = 11 with s = 14. What is x?
pub fn check_rewind(x: u64) -> Result<String, String> {
    let set = Setting {
        hours: Clock::new(Big::from_u64(47)),
        steps: Clock::new(Big::from_u64(23)),
        g: Big::from_u64(2),
    };
    let y = Big::from_u64(9);
    let t = Big::from_u64(37);
    for (c, s) in [(6, 8), (11, 14)] {
        let (c, s) = (Big::from_u64(c), Big::from_u64(s));
        assert!(schnorr::check(&set, &y, &t, &c, &s), "both answers pass");
    }
    if set.g_to(&Big::from_u64(x)) == y && x < 23 {
        Ok(format!("right: 2^{x} = 9 on the 47-hour clock; x is {x}"))
    } else {
        Err(format!("wrong: 2^{x} is not 9 on the 47-hour clock"))
    }
}

/// Exercise 3: Alice's y, the careless server's challenge, and the
/// verdicts of the careless check and the full one on a forgery.
pub fn try_forgery(forge: fn(&Setting, &Big, &Big) -> Proof) -> (bool, bool) {
    let set = Setting::ffdhe2048();
    let x = login::secret_from_password(&set, "alice", "her own password");
    let y = set.g_to(&x);
    let about = About {
        y: &y,
        who: b"alice",
        context: b"session 1",
    };
    let weak_c = schnorr::challenge(&set, Hashing::Nothing, &y, &about);
    let p = forge(&set, &y, &weak_c);
    (
        schnorr::verify(&set, Hashing::Nothing, &p, &about),
        schnorr::verify(&set, Hashing::Everything, &p, &about),
    )
}

fn report(name: &str, forge: fn(&Setting, &Big, &Big) -> Proof) {
    let (weak, full) = try_forgery(forge);
    let v = |ok| if ok { "ACCEPTED" } else { "rejected" };
    println!("{name}");
    println!("  the careless server (hashes nothing): {}", v(weak));
    println!("  the full check (hashes g, t, y, who, ...): {}", v(full));
    if weak {
        println!("  you logged in as Alice without her password");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize| -> Result<u64, String> {
        let s = args.get(i).ok_or("a number is missing")?;
        s.parse().map_err(|_| format!("not a number: {s}"))
    };
    let result = match args.first().map(String::as_str) {
        Some("schnorr") => {
            num(1).and_then(|t| num(2).and_then(|s| check_schnorr(t, s)))
        }
        Some("rewind") => num(1).and_then(check_rewind),
        Some("--answers") => {
            report("The book's answer (answers/forgery.rs)", answers::forge);
            return;
        }
        _ => {
            println!("1. On the 23-hour clock, g = 2: x = 9, r = 4, c = 5.");
            println!("   Work out t and s:          -- schnorr T S");
            println!("2. On the 47-hour clock, g = 2: y = 9, t = 37 twice,");
            println!("   (c, s) = (6, 8) and (11, 14). x?   -- rewind X");
            println!("3. Your forgery (my_forgery in this file):");
            report("Your forgery", my_forgery);
            return;
        }
    };
    match result {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("{e}");
            std::process::exit(1);
        }
    }
}
