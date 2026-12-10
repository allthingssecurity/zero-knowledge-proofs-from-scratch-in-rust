//! Chapter 15, your turn: exercises 2 and 3 in Rust, which say right or
//! wrong.
//!   cargo run -q --release --example ch15_yourturn             # yours
//!   cargo run -q --release --example ch15_yourturn -- --answers
//! Exercise 1 is for a pencil (byhand.py checks it); exercise 4 and the
//! snarkjs half of exercise 2 use `mum age mine` and `mum age anatomy`.
//! Answers: code/ch15-age-proof/answers/ (mum's tests check them). To
//! stay quick, this check makes no proofs: a card whose circuit rows all
//! hold is one Mia's prover would prove (section 15.7 makes real ones).

use mum::age::{self, Credential, Door, Inputs, Screen};
use mum::eddsa;
use veil::bignum::Big;

#[path = "../../ch15-age-proof/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 2: a card for yourself, or for anyone over 18 on
/// 10 December 2026. The birth date as YYYYMMDD (20070314 is 14 March
/// 2007) and a name.
fn my_card() -> (u64, &'static str) {
    (0, "") // your birth date and name here
}

/// YOUR CODE, exercise 3: the cutoff for a door that lets in people who
/// are 21 or older on 10 December 2026 ("born before this date").
fn cutoff_over_21() -> u64 {
    0 // your cutoff here
}

pub type Card = fn() -> (u64, &'static str);
pub type Cutoff = fn() -> u64;

/// The issuer's secret, the door's nonce: fixed, so every run agrees.
fn issuer() -> Big {
    Big::from_u64(20261210)
}

/// Does a card born on `born` get through a door with `cutoff`? The
/// circuit's rows decide; then the door screens the public numbers.
pub fn at_door(born: u64, who: &str, cutoff: u64) -> Result<(), String> {
    let secret = Big::from_u64(born ^ 0x5eed);
    let card = Credential {
        birthdate: born,
        name_hash: age::name_hash(who),
        salt: Big::from_u64(born.wrapping_mul(7919)),
        holder_id: age::holder_id(&secret),
    };
    let sig = age::issue(&issuer(), &card);
    let a = eddsa::public_key(&issuer());
    let nonce = Big::from_u64(15);
    let v = Inputs {
        issuer: a.clone(),
        cutoff,
        nonce: nonce.clone(),
        m: card.message(),
        card,
        holder_secret: secret,
        sig,
    };
    let b = age::circuit(3, &v);
    if let Some(&i) = b.r1cs.failing(&b.values).first() {
        return Err(format!(
            "row {} fails, \"{}\"",
            i + 1,
            b.r1cs.rows[i].what
        ));
    }
    let door = Door {
        issuer: a.clone(),
        cutoff,
        nonce: nonce.clone(),
    };
    match door.screen(&age::public3(&a, cutoff, &nonce)) {
        Screen::Ok => Ok(()),
        s => Err(s.says().into()),
    }
}

fn valid_date(d: u64) -> bool {
    let (y, m, day) = (d / 10000, d / 100 % 100, d % 100);
    (1900..=2026).contains(&y)
        && (1..=12).contains(&m)
        && (1..=31).contains(&day)
}

pub fn check_all(card: Card, cutoff: Cutoff) -> Result<String, String> {
    let (born, who) = card();
    if !valid_date(born) || who.is_empty() {
        return Err("2: give a birth date as YYYYMMDD and a name".into());
    }
    match at_door(born, who, 20081211) {
        Ok(()) => println!("2: {who}, born {born}: let in at the over-18 door"),
        Err(e) => {
            return Err(format!("2: {who}, born {born}, is refused: {e}"));
        }
    }
    let c = cutoff();
    // born 10 December 2005 is 21 that day; born 11 December 2005 is not
    let oldest_refused = at_door(20051211, "Test", c).is_err();
    let youngest_let_in = at_door(20051210, "Test", c).is_ok();
    if !(oldest_refused && youngest_let_in) {
        return Err(format!(
            "3: cutoff {c}: born 20051210 should get in, 20051211 should not"
        ));
    }
    let yours = at_door(born, who, c);
    println!(
        "3: cutoff {c}: {who} at the over-21 door: {}",
        match &yours {
            Ok(()) => "let in".to_string(),
            Err(e) => format!("refused, {e}"),
        }
    );
    let mia = at_door(20070314, "Mia", c);
    println!(
        "3: Mia, born 20070314, at the over-21 door: {}",
        if mia.is_ok() {
            "let in (wrong!)"
        } else {
            "refused"
        }
    );
    Ok(
        "2 right: your card passes the over-18 door, and your cutoff lets in \
        exactly the people who are 21"
            .into(),
    )
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let r = if answers {
        check_all(answers::card, answers::cutoff_over_21)
    } else {
        check_all(my_card, cutoff_over_21)
    };
    match r {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
