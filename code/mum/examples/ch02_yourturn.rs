//! Chapter 2, "Your turn": three small exercises that say right or wrong.
//!   cargo run --example ch02_yourturn                 # the exercises
//!   cargo run --example ch02_yourturn -- open N       # which opening?
//!   cargo run --example ch02_yourturn -- rounds E N   # rounds for E borders
//!   cargo run --example ch02_yourturn -- map MAP COLOURING
//! Answers: code/ch02-envelopes/answers/ (tests/ch02_yourturn.rs checks them).

use mum::colouring::{self, Map};
use mum::commit::{self, Envelope, Salt, hex};
use mum::seeded::Seeded;

/// Exercise 1: one envelope, three claimed openings, one of them real.
pub fn open_puzzle() -> (Envelope, [(Salt, &'static str); 3]) {
    let mut coins = Seeded::new(2026);
    let (s1, s2) = (
        commit::seeded_salt(&mut coins),
        commit::seeded_salt(&mut coins),
    );
    let envelope = commit::commit(&s2, b"blue");
    (envelope, [(s1, "blue"), (s2, "red"), (s2, "blue")])
}

pub fn check_open(n: usize) -> Result<String, String> {
    let (env, openings) = open_puzzle();
    let (salt, colour) =
        openings.get(n.wrapping_sub(1)).ok_or("pick 1, 2 or 3")?;
    if commit::opens(&env, salt, colour.as_bytes()) {
        Ok(format!(
            "right: opening {n} gives the envelope, so it holds {colour}"
        ))
    } else {
        Err(format!(
            "wrong: SHA-256 of opening {n}'s salt and colour is not the envelope"
        ))
    }
}

pub fn check_rounds(borders: usize, rounds: u64) -> Result<String, String> {
    if borders < 2 {
        return Err("a map needs at least 2 borders here".into());
    }
    let need = colouring::rounds_needed(borders, 1e6);
    let left = |n: u64| (1.0 - 1.0 / borders as f64).powf(n as f64);
    match rounds.cmp(&need) {
        std::cmp::Ordering::Equal => Ok(format!(
            "right: after {rounds} rounds a one-border cheat passes with \
             probability {:.3e}, and after {} it would still be {:.3e}",
            left(rounds),
            rounds - 1,
            left(rounds - 1)
        )),
        std::cmp::Ordering::Less => Err(format!(
            "too few: after {rounds} rounds the cheat still passes with \
             probability {:.3e}, more than 1 in a million",
            left(rounds)
        )),
        std::cmp::Ordering::Greater => Err(format!(
            "enough, but not the fewest: {} rounds already leave {:.3e}",
            rounds - 1,
            left(rounds - 1)
        )),
    }
}

pub fn check_map(
    map_text: &str,
    colouring_text: &str,
) -> Result<String, String> {
    let map = Map::parse(map_text)?;
    let c = map.parse_colouring(colouring_text)?;
    let bad = map.bad_borders(&c);
    let rounds = colouring::rounds_needed(map.challenges(), 1e6);
    let (mut peggy, mut victor) = (Seeded::new(1), Seeded::new(2));
    for i in 1..=rounds {
        let r = colouring::round(&map, &c, &mut peggy, &mut victor);
        if let Err(why) = colouring::verdict(&map, &r) {
            let (x, y) = map.borders[bad[0]];
            return Err(format!(
                "caught in round {i}: {why} ({} bad border(s), the first {}-{})",
                bad.len(),
                map.names[x],
                map.names[y]
            ));
        }
    }
    Ok(format!(
        "right: {} regions, {} borders; Victor accepted all {rounds} rounds",
        map.names.len(),
        map.borders.len()
    ))
}

#[allow(dead_code)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize| -> Result<u64, String> {
        let s = args.get(i).ok_or("a number is missing")?;
        s.parse().map_err(|_| format!("not a number: {s}"))
    };
    let read = |i: usize| -> Result<String, String> {
        let p = args.get(i).ok_or("a file name is missing")?;
        std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))
    };
    let result = match args.first().map(String::as_str) {
        Some("open") => num(1).and_then(|n| check_open(n as usize)),
        Some("rounds") => num(1)
            .and_then(|e| num(2).and_then(|n| check_rounds(e as usize, n))),
        Some("map") => {
            read(1).and_then(|m| read(2).and_then(|c| check_map(&m, &c)))
        }
        _ => {
            let (env, openings) = open_puzzle();
            println!("1. Victor holds this envelope:\n   {}", hex(&env));
            println!("   Peggy's friends offer three openings (salt, colour):");
            for (i, (s, c)) in openings.iter().enumerate() {
                println!("   {}: {} {c}", i + 1, hex(s));
            }
            println!("   Which one is real?  -- open N");
            println!(
                "2. Rounds for 1 in a million on a map with E borders: -- rounds E N"
            );
            println!(
                "3. Colour a map of your own:  -- map MAP-FILE COLOURING-FILE"
            );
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
