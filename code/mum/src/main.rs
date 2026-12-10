//! The `mum` command: each chapter adds a subcommand.
//!   mum cave  [--rounds N] [--trials N] [--seed S]
//!   mum cards [--trials N] [--seed S]
//!   mum envelope
//!   mum colour [--trials N] [--fake N] [--seed S]
//!   mum sudoku [--repeat N] [--seed S]
//!   mum clock
//!   mum schnorr [--seed S]
//!   mum forge [--seed S]
//!   mum login [--seed S]
//!   mum proof [--repeat N] [--seed S] [--save FILE]
//!   mum circuit cubic|sudoku|wrong|anatomy
//!   mum circuit input cubic|4|9 FILE.json
//!   mum circuit compare cubic|4|9 PATH (circom's PATH.r1cs, .wtns, .sym)
//!   mum circuit toolbox|claims|lie|between
//!   mum circuit referee bits8|lessthan32|iszero|select|factor|cubic|between
//!     PATH (circom's files for chapter 5's circuits)
//!   mum poly
//!   mum qap cubic|wall
//!   mum qap sudoku [--trials N] [--seed S] [--save FILE]
//!   mum curve tiny|hide|bn254|anatomy
//!   mum curve vectors DIR (go-ethereum's bn256Add.json, bn256ScalarMul.json)
//!   mum pairing tiny [--p 11|23|59|67] [--a A --b B]
//!   mum pairing check|all|anatomy|wall
//!   mum pairing table 11|23|59|67 (every e([a]P, [b]P), for byhand.py)
//!   mum bn254 floors|pairing|anatomy|dark
//!   mum bn254 vectors DIR (go-ethereum's bn256Pairing.json)
//!   mum groth16 tiny|masks|setup|prove|verify|forge|anatomy (chapter 10;
//!     `mum groth16` alone prints the details)
//!   mum ceremony hand|run (chapter 11; `mum ceremony` alone prints the
//!     details)
//!   mum ptau show|check FILE.ptau
//!   mum kzg hand (chapter 12; `mum kzg` alone prints the details)
//!   mum kzg run|times|sudoku FILE.ptau
//!   mum age vectors|rows|run|anatomy|mine (chapter 15; `mum age` alone
//!     prints the details)
//!   mum flaws search|sudoku|leo|leak|weak (chapter 16; `mum flaws` alone
//!     prints the details)

mod age_cmd;
mod ceremony_cmd;
mod flaws_cmd;
mod groth16_cmd;
mod kzg_cmd;
mod plonk_cmd;
mod poll_cmd;

use mum::bn254;
use mum::bn254::fp::Fp;
use mum::bn254::fp2::Fp2;
use mum::bn254::fp6::Fp6;
use mum::bn254::fp12::Fp12;
use mum::bn254::g2::G2;
use mum::cards::{self, Layout};
use mum::cave;
use mum::circom;
use mum::circuit::{self, Builder};
use mum::clock::{self, Clock, Setting};
use mum::colouring::{self, Challenge, Map, Round};
use mum::commit::{self, hex};
use mum::curve::{Curve, Point};
use mum::login::{self, Server};
use mum::poly::{self, Poly};
use mum::qap::{Curves, Qap};
use mum::r1cs::{R1cs, Row, Sum};
use mum::schnorr::{self, About, Hashing, Proof};
use mum::seeded::Seeded;
use mum::sudoku::{Grid, units_of};
use mum::toypairing::{self as toy, Pt, Toy, Two};
use std::process::exit;
use std::time::Instant;
use veil::bignum::Big;

// The book's runs use this seed, so your output matches the book's.
const SEED: u64 = 20261210;

const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
const PEGGY: &str = include_str!("../../ch01-cave/peggy.txt");
const STUCK: &str = include_str!("../../ch01-cave/stuck.txt");
const SPLIT: &str = include_str!("../../ch01-cave/split.txt");
const AUSTRALIA: &str = include_str!("../../ch02-envelopes/australia.txt");
const AUSTRALIA_PEGGY: &str =
    include_str!("../../ch02-envelopes/australia-peggy.txt");
const NEVADA: &str = include_str!("../../ch02-envelopes/nevada.txt");
const NEVADA_CHEAT: &str =
    include_str!("../../ch02-envelopes/nevada-cheat.txt");
const MINI: &str = include_str!("../../ch02-envelopes/mini.txt");
const MINI_PEGGY: &str = include_str!("../../ch02-envelopes/mini-peggy.txt");
const SWAPPED: &str = include_str!("../../ch04-circuits/swapped.txt");
const UNFINISHED: &str = include_str!("../../ch04-circuits/unfinished.txt");

struct Opts {
    rounds: usize,
    trials: Option<u64>,
    fake: Option<u64>,
    repeat: u64,
    seed: u64,
    save: Option<String>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--version") => {
            println!("mum {}", mum::VERSION);
            Ok(())
        }
        Some("cave") => opts(&args[1..]).map(|o| cave_cmd(&o)),
        Some("cards") => opts(&args[1..]).and_then(|o| cards_cmd(&o)),
        Some("envelope") => envelope_cmd(),
        Some("colour") => opts(&args[1..]).and_then(|o| colour_cmd(&o)),
        Some("sudoku") => opts(&args[1..]).and_then(|o| sudoku_cmd(&o)),
        Some("clock") => clock_cmd(),
        Some("schnorr") => opts(&args[1..]).map(|o| schnorr_cmd(&o)),
        Some("forge") => opts(&args[1..]).map(|o| forge_cmd(&o)),
        Some("login") => opts(&args[1..]).map(|o| login_cmd(&o)),
        Some("proof") => opts(&args[1..]).and_then(|o| proof_cmd(&o)),
        Some("circuit") => circuit_cmd(&args[1..]),
        Some("poly") => {
            poly_cmd();
            Ok(())
        }
        Some("qap") => qap_cmd(&args[1..]),
        Some("curve") => curve_cmd(&args[1..]),
        Some("pairing") => pairing_cmd(&args[1..]),
        Some("bn254") => bn254_pairing_cmd(&args[1..]),
        Some("groth16") => groth16_cmd::run(&args[1..]),
        Some("ceremony") => ceremony_cmd::run(&args[1..]),
        Some("ptau") => ceremony_cmd::run_ptau(&args[1..]),
        Some("kzg") => kzg_cmd::run(&args[1..]),
        Some("plonk") => plonk_cmd::run(&args[1..]),
        Some("poll") => poll_cmd::run(&args[1..]),
        Some("age") => age_cmd::run(&args[1..]),
        Some("flaws") => flaws_cmd::run(&args[1..]),
        _ => Err("usage: mum cave|cards|envelope|colour|sudoku|clock|\
                  schnorr|forge|login|proof|circuit|poly|qap|curve|pairing|\
                  bn254|groth16|ceremony|ptau|kzg|plonk|poll|age|flaws \
                  [--rounds N] \
                  [--trials N] \
                  [--fake N] [--repeat N] [--seed S] [--save FILE]"
            .to_string()),
    };
    if let Err(e) = result {
        eprintln!("mum: error: {e}");
        exit(1);
    }
}

fn opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        rounds: 20,
        trials: None,
        fake: None,
        repeat: 1,
        seed: SEED,
        save: None,
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        if flag == "--save" {
            o.save = Some(value.clone());
            continue;
        }
        let n: u64 = value
            .replace('_', "")
            .parse()
            .map_err(|_| format!("{flag}: not a number: {value}"))?;
        match flag.as_str() {
            "--rounds" => o.rounds = n as usize,
            "--trials" => o.trials = Some(n),
            "--seed" => o.seed = n,
            "--fake" => o.fake = Some(n),
            "--repeat" => o.repeat = n.max(1),
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    Ok(o)
}

/// 1048576 -> "1,048,576"
fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn cave_cmd(o: &Opts) {
    // Each person flips their own coins.
    let mut victor = Seeded::new(o.seed);
    let mut peggy = Seeded::new(o.seed + 1);
    if let Some(trials) = o.trials {
        return cave_trials(o, trials, &mut peggy, &mut victor);
    }
    println!("The cave, up to {} rounds, seed {}", o.rounds, o.seed);
    for knows in [true, false] {
        let who = if knows { "knows" } else { "does not know" };
        println!("\nPeggy {who} the word");
        println!("round  Peggy goes in  Victor calls  Peggy comes out");
        let game = cave::game(knows, o.rounds, &mut peggy, &mut victor);
        for (i, r) in game.iter().enumerate() {
            let verdict = if r.passed() { "pass" } else { "CAUGHT" };
            println!(
                "{:>5}  {:<13}  {:<12}  {:<6} {verdict}",
                i + 1,
                r.went_in.name(),
                r.called.name(),
                r.came_out.name(),
            );
        }
        let passed = game.iter().filter(|r| r.passed()).count();
        println!("passed {passed} of {} rounds", o.rounds);
    }
}

fn cave_trials(o: &Opts, trials: u64, peggy: &mut Seeded, victor: &mut Seeded) {
    let mut caught = vec![0u64; o.rounds + 1];
    let mut survived = 0u64;
    for _ in 0..trials {
        match cave::caught_in(o.rounds, peggy, victor) {
            Some(r) => caught[r] += 1,
            None => survived += 1,
        }
    }
    println!(
        "A cheating Peggy plays {} games of {} rounds, seed {}",
        commas(trials),
        o.rounds,
        o.seed
    );
    for (r, n) in caught.iter().enumerate().skip(1) {
        println!("caught in round {r:>2}: {:>11}", commas(*n));
    }
    println!("survived all {:>2}:  {:>11}", o.rounds, commas(survived));
    let odds = 1u64 << o.rounds;
    if survived > 0 {
        let one_in = (trials as f64 / survived as f64).round() as u64;
        println!("measured: 1 in {}", commas(one_in));
    }
    println!(
        "theory:   1 in 2^{} = 1 in {}, about {} survivors expected",
        o.rounds,
        commas(odds),
        commas((trials as f64 / odds as f64).round() as u64)
    );
}

fn unit_name(u: usize) -> String {
    let kind = ["row", "column", "box"][u / 9];
    format!("{kind} {}", u % 9 + 1)
}

const WORDS: [&str; 10] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight",
    "nine",
];

/// "two 7s, no 2" for a packet that does not hold 1 to 9.
fn what_is_wrong(packet: &[u8; 9]) -> String {
    let mut count = [0; 10];
    for &d in packet {
        count[d as usize] += 1;
    }
    let mut parts = Vec::new();
    for (d, n) in count.iter().enumerate().skip(1) {
        match *n {
            0 => parts.push(format!("no {d}")),
            1 => {}
            n => parts.insert(0, format!("{} {d}s", WORDS[n])),
        }
    }
    parts.join(", ")
}

fn show(label: &str, layout: &Layout, peggy: &mut Seeded, victor: &mut Seeded) {
    println!("\n{label}");
    let run = cards::run(layout, victor, peggy);
    let bad = cards::failed(&run);
    // The cells where Peggy's three cards are not all the same.
    for cell in 0..81 {
        let c = layout.cards[cell];
        if c[0] != c[1] || c[1] != c[2] {
            let [r, col, b] = run.dealt[cell];
            let [ur, uc, ub] = units_of(cell).map(unit_name);
            println!(
                "  cell r{}c{}: cards {} {} {}; Victor deals {r} to {ur}, \
                 {col} to {uc}, {b} to {ub}",
                cell / 9 + 1,
                cell % 9 + 1,
                c[0],
                c[1],
                c[2]
            );
        }
    }
    for (u, p) in run.packets.iter().enumerate() {
        let shown = bad.contains(&u) || (bad.is_empty() && u % 9 < 2);
        if shown {
            let digits: Vec<String> = p.iter().map(|d| d.to_string()).collect();
            let verdict = if bad.contains(&u) {
                what_is_wrong(p)
            } else {
                "1 to 9".into()
            };
            println!("  {:<9} {}   {verdict}", unit_name(u), digits.join(" "));
        } else if bad.is_empty() && u % 9 == 2 {
            println!("  ...");
        }
    }
    if bad.is_empty() {
        println!("Victor accepts: all 27 packets hold 1 to 9");
    } else {
        println!("Victor rejects: {} of 27 packets fail", bad.len());
    }
}

fn cards_cmd(o: &Opts) -> Result<(), String> {
    let puzzle = Grid::parse(PUZZLE)?;
    let peggy_grid = Layout::parse(&puzzle, PEGGY)?;
    let stuck = Layout::parse(&puzzle, STUCK)?;
    let split = Layout::parse(&puzzle, SPLIT)?;
    let mut victor = Seeded::new(o.seed);
    let mut peggy = Seeded::new(o.seed + 1);
    if let Some(trials) = o.trials {
        println!(
            "{} runs of the card protocol, seed {}",
            commas(trials),
            o.seed
        );
        for (name, layout) in [("stuck grid", &stuck), ("split cards", &split)]
        {
            let passed = (0..trials)
                .filter(|_| {
                    let run = cards::run(layout, &mut victor, &mut peggy);
                    cards::failed(&run).is_empty()
                })
                .count() as u64;
            print!("{name:<12} passed {:>9} times", commas(passed));
            if passed > 0 {
                print!(" = 1 in {:.3}", trials as f64 / passed as f64);
            }
            println!();
        }
        println!(
            "theory: stuck grid never; split cards 1 in 9, about {} passes",
            commas((trials as f64 / 9.0).round() as u64)
        );
        return Ok(());
    }
    let given = puzzle.givens();
    println!(
        "Peggy's puzzle: {given} cells face up, {} face down, {} cards, seed {}",
        81 - given,
        3 * 81,
        o.seed
    );
    let mut p = peggy;
    let mut v = victor;
    show("Peggy lays out her solution", &peggy_grid, &mut p, &mut v);
    show("A cheat lays out her stuck grid", &stuck, &mut p, &mut v);
    show("The cheat splits her cards", &split, &mut p, &mut v);
    Ok(())
}

// ---- Chapter 2: sealed envelopes and map colouring ----

/// How many leading bits two fingerprints share.
fn same_leading_bits(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    let mut bits = 0;
    for (x, y) in a.iter().zip(b) {
        let d = x ^ y;
        bits += d.leading_zeros();
        if d != 0 {
            break;
        }
    }
    bits
}

fn envelope_cmd() -> Result<(), String> {
    println!("SHA-256: any bytes in, 32 bytes out");
    for text in ["abc", "abd", "green"] {
        println!(
            "  {:<9} {}",
            format!("\"{text}\""),
            hex(&commit::fingerprint(text.as_bytes()))
        );
    }
    println!(
        "  {:<9} {}",
        "puzzle",
        hex(&commit::fingerprint(PUZZLE.as_bytes()))
    );
    println!("  (the puzzle file: {} bytes in, 32 out)", PUZZLE.len());

    println!("\nAttempt: Peggy seals her colour as its plain fingerprint");
    let sent = commit::fingerprint(b"green");
    println!("  sent      {}", hex(&sent));
    for guess in ["red", "green", "blue"] {
        let hit = commit::fingerprint(guess.as_bytes()) == sent;
        let verdict = if hit {
            "MATCH: Victor has peeked"
        } else {
            "no"
        };
        println!("  Victor tries {guess:<6} {verdict}");
    }

    println!("\nThe fix: a salt, then the colour");
    let mut coins = Seeded::new(SEED);
    let salt = commit::seeded_salt(&mut coins);
    let env = commit::commit(&salt, b"green");
    println!("  salt      {}", hex(&salt));
    println!("  sent      {}", hex(&env));
    for guess in ["red", "green", "blue"] {
        let hit = commit::fingerprint(guess.as_bytes()) == env;
        println!(
            "  Victor tries {guess:<6} {}",
            if hit { "MATCH" } else { "no" }
        );
    }
    let ok = commit::opens(&env, &salt, b"green");
    println!(
        "  Peggy opens: salt + green -> {}",
        if ok { "matches" } else { "no" }
    );
    let tries = 1_000_000u32;
    let mut found = 0;
    let mut closest = 0;
    for _ in 0..tries {
        let other = commit::seeded_salt(&mut coins);
        let e = commit::commit(&other, b"blue");
        found += u32::from(e == env);
        closest = closest.max(same_leading_bits(&e, &env));
    }
    println!(
        "  Peggy tries to open it as blue: {} salts, {found} match\n  \
         (closest: the first {closest} of 256 bits equal)",
        commas(tries as u64)
    );
    Ok(())
}

fn load_map(text: &str, colouring: &str) -> Result<(Map, Vec<u8>), String> {
    let map = Map::parse(text)?;
    let c = map.parse_colouring(colouring)?;
    Ok((map, c))
}

fn border_name(map: &Map, b: usize) -> String {
    let (x, y) = map.borders[b];
    format!("{}-{}", map.names[x], map.names[y])
}

fn opened_text(map: &Map, r: &Round) -> String {
    let parts: Vec<String> = r
        .opened
        .iter()
        .map(|o| {
            format!(
                "{} {}",
                map.names[o.region], map.colour_names[o.colour as usize]
            )
        })
        .collect();
    parts.join(", ")
}

fn challenge_name(map: &Map, c: Challenge) -> String {
    match c {
        Challenge::Border(b) => border_name(map, b),
        Challenge::Printed => "the givens".into(),
    }
}

fn colour_cmd(o: &Opts) -> Result<(), String> {
    if let Some(trials) = o.trials {
        return colour_trials(o, trials);
    }
    if let Some(n) = o.fake {
        return colour_fake(o, n);
    }
    let (map, c) = load_map(AUSTRALIA, AUSTRALIA_PEGGY)?;
    let rounds = colouring::rounds_needed(map.challenges(), 1e6);
    let mut victor = Seeded::new(o.seed);
    let mut peggy = Seeded::new(o.seed + 1);
    println!(
        "Australia: {} regions, {} borders, {} colours, seed {}",
        map.names.len(),
        map.borders.len(),
        map.colours(),
        o.seed
    );
    println!("\nPeggy colours the map, {rounds} rounds");
    let first = colouring::round(&map, &c, &mut peggy, &mut victor);
    println!("round 1: Peggy shuffles the colour names and sends");
    for (i, e) in first.envelopes.iter().enumerate() {
        println!("  {:<4} {}", map.names[i], hex(e));
    }
    println!(
        "  Victor picks the border {}",
        challenge_name(&map, first.challenge)
    );
    for op in &first.opened {
        println!(
            "  Peggy opens {}: {}\n    salt {}",
            map.names[op.region],
            map.colour_names[op.colour as usize],
            hex(&op.salt)
        );
    }
    println!(
        "  Victor: {} ({} bytes: {} envelopes · 32 + 4 + {} openings · 33)",
        if colouring::check(&map, &first) {
            "pass"
        } else {
            "CAUGHT"
        },
        first.size(),
        first.envelopes.len(),
        first.opened.len()
    );
    tamper(&map, &first);
    let mut passed = u64::from(colouring::check(&map, &first));
    for i in 2..=rounds {
        let r = colouring::round(&map, &c, &mut peggy, &mut victor);
        let ok = colouring::check(&map, &r);
        passed += u64::from(ok);
        if i <= 4 || i == rounds {
            println!(
                "round {i}: Victor picks {:<8} opened {:<17} {}",
                challenge_name(&map, r.challenge),
                opened_text(&map, &r),
                if ok { "pass" } else { "CAUGHT" }
            );
        } else if i == 5 {
            println!("...");
        }
    }
    println!("passed {passed} of {rounds} rounds");

    let (nevada, cheat) = load_map(NEVADA, NEVADA_CHEAT)?;
    let bad = nevada.bad_borders(&cheat);
    println!(
        "\nA cheat colours Nevada and its neighbours ({} borders, bad: {})",
        nevada.borders.len(),
        border_name(&nevada, bad[0])
    );
    for i in 1..=rounds {
        let r = colouring::round(&nevada, &cheat, &mut peggy, &mut victor);
        let ok = colouring::check(&nevada, &r);
        println!(
            "round {i}: Victor picks {:<6} opened {:<16} {}",
            challenge_name(&nevada, r.challenge),
            opened_text(&nevada, &r),
            if ok { "pass" } else { "CAUGHT" }
        );
        if !ok {
            break;
        }
    }

    println!("\nPeggy forgets to shuffle the colour names");
    let same: Vec<u8> = (0..map.colours() as u8).collect();
    let mut known: Vec<Option<u8>> = vec![None; map.names.len()];
    for i in 1..=rounds {
        let sealed = colouring::seal_renamed(&c, &same, &mut peggy);
        let ch = colouring::pick(&map, &mut victor);
        for op in sealed.open(&map.to_open(ch)) {
            known[op.region] = Some(op.colour);
        }
        let n = known.iter().flatten().count();
        if n == map.names.len() - 1 {
            let list: Vec<String> = known
                .iter()
                .enumerate()
                .filter_map(|(r, k)| {
                    k.map(|k| {
                        format!(
                            "{} {}",
                            map.names[r], map.colour_names[k as usize]
                        )
                    })
                })
                .collect();
            println!(
                "after round {i} Victor knows {n} of {}:",
                map.names.len()
            );
            println!("  {}", list.join(", "));
            break;
        }
    }
    Ok(())
}

/// Change one part of a round and show which of Victor's checks fails.
fn tamper(map: &Map, r: &Round) {
    let say = |label: &str, t: &Round| {
        let v = colouring::verdict(map, t);
        println!("  {label:<34} {}", v.err().unwrap_or("pass"));
    };
    println!("  change one part of round 1, and Victor says:");
    let copy = |r: &Round| Round {
        envelopes: r.envelopes.clone(),
        challenge: r.challenge,
        opened: r.opened.clone(),
    };
    let mut t = copy(r);
    t.opened[0].salt[0] ^= 1;
    say("one bit of the first salt", &t);
    let mut t = copy(r);
    t.opened[0].colour = (t.opened[0].colour + 1) % 3;
    say("the first opened colour", &t);
    let mut t = copy(r);
    let x = t.opened[0].region;
    t.envelopes[x][31] ^= 1;
    say("one bit of that region's envelope", &t);
    let mut t = copy(r);
    let opened: Vec<usize> = t.opened.iter().map(|o| o.region).collect();
    let other = (0..map.names.len()).find(|i| !opened.contains(i)).unwrap();
    t.envelopes[other][0] ^= 1;
    say("an envelope Victor did not open", &t);
}

fn colour_trials(o: &Opts, trials: u64) -> Result<(), String> {
    let (map, cheat) = load_map(NEVADA, NEVADA_CHEAT)?;
    let rounds = colouring::rounds_needed(map.challenges(), 1e6);
    let mut victor = Seeded::new(o.seed);
    let mut peggy = Seeded::new(o.seed + 1);
    let mut caught = vec![0u64; rounds as usize + 1];
    let mut survived = 0u64;
    let mut sum = 0u64;
    for _ in 0..trials {
        let mut at = None;
        for i in 1..=rounds {
            let r = colouring::round(&map, &cheat, &mut peggy, &mut victor);
            if !colouring::check(&map, &r) {
                at = Some(i);
                break;
            }
        }
        match at {
            Some(i) => {
                caught[i as usize] += 1;
                sum += i;
            }
            None => survived += 1,
        }
    }
    println!(
        "A cheat on the Nevada map: {} games of up to {rounds} rounds, seed {}",
        commas(trials),
        o.seed
    );
    let mut expect = trials as f64 / 10.0;
    for (i, n) in caught.iter().enumerate().skip(1) {
        if i <= 5 || i == 10 || i == 20 || i == 50 {
            println!(
                "caught in round {i:>3}: {:>7}   expected {:>9.1}",
                commas(*n),
                expect
            );
        } else if i == 6 || i == 11 || i == 21 {
            println!("...");
        }
        expect *= 0.9;
    }
    println!(
        "survived all {rounds}:  {:>7}   expected {:>9.1}",
        commas(survived),
        trials as f64 * 0.9f64.powi(rounds as i32)
    );
    let one = caught[1] as f64 / trials as f64;
    println!("caught in round 1: {:.4} of games (theory 1/10)", one);
    let done = trials - survived;
    if done > 0 {
        println!(
            "average round caught: {:.2} (theory 10)",
            sum as f64 / done as f64
        );
    }
    Ok(())
}

fn colour_fake(o: &Opts, n: u64) -> Result<(), String> {
    let (map, c) = load_map(AUSTRALIA, AUSTRALIA_PEGGY)?;
    let mut victor = Seeded::new(o.seed);
    let mut peggy = Seeded::new(o.seed + 1);
    let mut faker = Seeded::new(o.seed + 22);
    let k = map.colours();
    let e = map.borders.len();
    // [real, fake] counts: by border, by opened colour pair, bits set
    let mut border = vec![[0u64; 2]; e];
    let mut pair = vec![[0u64; 2]; k * k];
    let mut accepted = [0u64; 2];
    let mut ones = [0u64; 2];
    let mut bits = [0u64; 2];
    for _ in 0..n {
        let real = colouring::round(&map, &c, &mut peggy, &mut victor);
        let fake = colouring::fake(&map, &mut victor, &mut faker);
        for (w, r) in [real, fake].iter().enumerate() {
            accepted[w] += u64::from(colouring::check(&map, r));
            if let Challenge::Border(b) = r.challenge {
                border[b][w] += 1;
            }
            let (a, b) =
                (r.opened[0].colour as usize, r.opened[1].colour as usize);
            pair[a * k + b][w] += 1;
            let opened: Vec<usize> =
                r.opened.iter().map(|o| o.region).collect();
            for (i, env) in r.envelopes.iter().enumerate() {
                if !opened.contains(&i) {
                    ones[w] +=
                        env.iter().map(|x| x.count_ones() as u64).sum::<u64>();
                    bits[w] += 256;
                }
            }
        }
    }
    println!(
        "{} real rounds (Peggy, with her colouring)\n\
         {} fakes (Victor alone, no colouring), seed {}",
        commas(n),
        commas(n),
        o.seed
    );
    println!(
        "Victor's check accepts: real {} of {}, fake {} of {}",
        commas(accepted[0]),
        commas(n),
        commas(accepted[1]),
        commas(n)
    );
    println!(
        "\nborder picked      real     fake   expected {}",
        commas(n / e as u64)
    );
    for (b, [r, f]) in border.iter().enumerate() {
        println!(
            "  {:<12} {:>8} {:>8}",
            border_name(&map, b),
            commas(*r),
            commas(*f)
        );
    }
    let pairs = (k * (k - 1)) as u64;
    println!(
        "\ncolours opened     real     fake   expected {}",
        commas(n / pairs)
    );
    for a in 0..k {
        for b in 0..k {
            let [r, f] = pair[a * k + b];
            if a != b || r + f > 0 {
                let name =
                    format!("{}, {}", map.colour_names[a], map.colour_names[b]);
                println!("  {name:<12} {:>8} {:>8}", commas(r), commas(f));
            }
        }
    }
    println!(
        "\nunopened envelopes: bits set real {:.2}%, fake {:.2}%",
        100.0 * ones[0] as f64 / bits[0] as f64,
        100.0 * ones[1] as f64 / bits[1] as f64
    );
    Ok(())
}

struct Proved {
    rounds: u64,
    passed: u64,
    givens_checks: u64,
    bytes: u64,
    seconds: f64,
}

fn prove_all(map: &Map, c: &[u8], rounds: u64, seed: u64) -> Proved {
    let mut victor = Seeded::new(seed);
    let mut peggy = Seeded::new(seed + 1);
    let start = std::time::Instant::now();
    let mut p = Proved {
        rounds,
        passed: 0,
        givens_checks: 0,
        bytes: 0,
        seconds: 0.0,
    };
    for _ in 0..rounds {
        let r = colouring::round(map, c, &mut peggy, &mut victor);
        p.passed += u64::from(colouring::check(map, &r));
        p.givens_checks += u64::from(r.challenge == Challenge::Printed);
        p.bytes += r.size() as u64;
    }
    p.seconds = start.elapsed().as_secs_f64();
    p
}

fn mib(bytes: f64) -> String {
    format!("{:.1} MiB", bytes / (1u64 << 20) as f64)
}

fn sudoku_cmd(o: &Opts) -> Result<(), String> {
    let odds = 2f64.powi(40);
    for (name, n, puzzle, solution) in [
        ("mini Sudoku (mini.txt)", 4, MINI, MINI_PEGGY),
        ("Sudoku (sudoku.txt)", 9, PUZZLE, PEGGY),
    ] {
        let map = Map::sudoku(n, puzzle)?;
        let c = colouring::grid_colouring(n, solution)?;
        let rounds = colouring::rounds_needed(map.challenges(), odds);
        println!(
            "Peggy's {name}: {} cells, {} borders, {} givens, {n} colours",
            map.names.len(),
            commas(map.borders.len() as u64),
            map.printed.len()
        );
        println!(
            "  {} challenges ({} borders + the givens check); \
             rounds for 1 in 2^40: {}",
            commas(map.challenges() as u64),
            commas(map.borders.len() as u64),
            commas(rounds)
        );
        let p = prove_all(&map, &c, rounds, o.seed);
        println!(
            "  passed {} of {} rounds ({} were givens checks)",
            commas(p.passed),
            commas(p.rounds),
            commas(p.givens_checks)
        );
        println!(
            "  transcript {} bytes ({}), {:.3} s",
            commas(p.bytes),
            mib(p.bytes as f64),
            p.seconds
        );
        if n == 9 {
            let commits = rounds * map.names.len() as u64;
            println!(
                "  {} envelopes sealed: {:.0} ns per envelope",
                commas(commits),
                p.seconds * 1e9 / commits as f64
            );
            let mut times = vec![p.seconds];
            for _ in 1..o.repeat {
                times.push(prove_all(&map, &c, rounds, o.seed).seconds);
            }
            if o.repeat > 1 {
                times.sort_by(f64::total_cmp);
                let shown: Vec<String> =
                    times.iter().map(|t| format!("{t:.3}")).collect();
                println!(
                    "  {} runs: {} s; median {:.3} s",
                    times.len(),
                    shown.join(" "),
                    times[times.len() / 2]
                );
            }
            // Chapter 1's stuck grid: two rows with a repeated digit.
            let stuck = colouring::grid_colouring(9, STUCK)?;
            let bad = map.bad_borders(&stuck);
            let mut victor = Seeded::new(o.seed);
            let mut peggy = Seeded::new(o.seed + 1);
            let mut at = 0;
            for i in 1..=rounds {
                let r = colouring::round(&map, &stuck, &mut peggy, &mut victor);
                if !colouring::check(&map, &r) {
                    at = i;
                    println!(
                        "  chapter 1's stuck grid, {} bad borders: {}\n  \
                         caught in round {} on {}",
                        bad.len(),
                        bad.iter()
                            .map(|&b| border_name(&map, b))
                            .collect::<Vec<_>>()
                            .join(", "),
                        commas(i),
                        challenge_name(&map, r.challenge)
                    );
                    break;
                }
            }
            if at == 0 {
                println!("  the stuck grid survived every round");
            }
            // The textbook route through 3 colours (research/facts.md, 8):
            // 38,397 regions and 87,834 borders for this 9 × 9 grid.
            let (v, e) = (38_397u64, 87_834usize);
            let big = colouring::rounds_needed(e, odds);
            let per_round = 32 * v + 4 + 2 * 33;
            let secs = p.seconds / commits as f64 * (v * big) as f64;
            println!(
                "as a 3-colour map: {} regions, {} borders, {} rounds",
                commas(v),
                commas(e as u64),
                commas(big)
            );
            println!(
                "  transcript {} bytes ({:.1} TiB)\n  \
                 sealing alone, at this speed: {:.1} hours",
                commas(per_round * big),
                (per_round * big) as f64 / (1u64 << 40) as f64,
                secs / 3600.0
            );
        }
    }
    Ok(())
}

// ---- Chapter 3: one message instead of a conversation ----------------

/// The first and last `k` hex digits of a long number.
fn short(bytes: &[u8], k: usize) -> String {
    let h = hex(bytes);
    if h.len() <= 2 * k {
        return h;
    }
    format!("{}...{}", &h[..k], &h[h.len() - k..])
}

fn big_hex(set: &Setting, a: &Big, k: usize) -> String {
    short(&set.hour_bytes(a), k)
}

/// Median, min and max of some timings, in milliseconds.
fn spread(mut ms: Vec<f64>) -> String {
    ms.sort_by(f64::total_cmp);
    format!(
        "median {:.1} ms (min {:.1}, max {:.1}, {} runs)",
        ms[ms.len() / 2],
        ms[0],
        ms[ms.len() - 1],
        ms.len()
    )
}

/// Safe primes p = 2q + 1 just below 2^16, 2^20, ... 2^32, each with
/// p = 7 more than a multiple of 8, so that 2's walk visits q hours (as on
/// the 23-hour clock and RFC 7919's). byhand.py checks each one.
const WALKS: [(u32, u64); 4] = [
    (16, 65_063),
    (20, 1_048_343),
    (24, 16_774_679),
    (28, 268_434_263),
];

fn clock_cmd() -> Result<(), String> {
    println!("Going backward by walking: g = 2, y = the last hour before 1");
    println!("  bits  hours (p)          steps walked       time   steps/s");
    let mut rate = 0.0;
    for (bits, p) in WALKS {
        let q = (p - 1) / 2;
        // the hour 2's walk reaches one step before it is back at 1:
        // q + 1, because 2 × (q + 1) = p + 1, one hour past 0
        let y = q + 1;
        let start = Instant::now();
        let x = clock::steps_to(2, y, p).ok_or("y is not on 2's walk")?;
        let secs = start.elapsed().as_secs_f64();
        if x != q - 1 {
            return Err(format!("expected {} steps, walked {x}", q - 1));
        }
        rate = x as f64 / secs;
        println!(
            "  {bits:>4}  {:<17}  {:<15}  {secs:>7.3} s  {rate:.2e}",
            commas(p),
            commas(x)
        );
    }
    let years = |log2_steps: f64| {
        let log10 = log2_steps * 2f64.log10() - rate.log10();
        log10 - (365.25 * 24.0 * 3600.0f64).log10()
    };
    println!("At {rate:.2e} steps per second (the 28-bit run):");
    println!(
        "  a 64-bit clock, about 2^63 steps: {:.0} years",
        10f64.powf(years(63.0))
    );
    println!(
        "  RFC 7919's 2048-bit clock, about 2^2047 steps: \
         10^{:.0} years",
        years(2047.0)
    );
    println!(
        "  RFC 7919's own estimate with the best known methods, \
         2^103 steps: {:.1e} years",
        10f64.powf(years(103.0))
    );
    Ok(())
}

fn schnorr_cmd(o: &Opts) {
    let set = Setting::ffdhe2048();
    let (p, q) = (&set.hours.n, &set.steps.n);
    println!("RFC 7919's 2048-bit clock (ffdhe2048, appendix A.1)");
    println!("  p = {} ({} bits)", big_hex(&set, p, 16), p.bits());
    let same = clock::ffdhe2048_from_formula() == *p;
    println!(
        "  p rebuilt from the RFC's formula with e = 2.71828...: {}",
        if same { "the same" } else { "DIFFERENT" }
    );
    let one = Big::from_u64(1);
    let half = p.sub(&one).and_then(|m| m.divrem(&Big::from_u64(2)));
    let q_ok = half.map(|(h, _)| h == *q).unwrap_or(false);
    println!(
        "  q = (p - 1) / 2 = {} : {}",
        short(&set.step_bytes(q), 16),
        if q_ok { "the RFC's q" } else { "DIFFERENT" }
    );
    let back = set.g_to(q) == one;
    println!(
        "  g = 2, g^q = {}: 2's walk visits q hours and returns to 1",
        if back { "1" } else { "NOT 1" }
    );
    let p1 = p.sub(&one).expect("p > 1");
    let q1 = q.sub(&one).expect("q > 1");
    let f1 = set.hours.pow(&Big::from_u64(3), &p1) == one;
    let f2 = set.steps.pow(&Big::from_u64(3), &q1) == one;
    println!(
        "  Fermat's check, 3^(p-1) = 1 and 3^(q-1) = 1: {}",
        if f1 && f2 { "both 1" } else { "FAILED" }
    );

    // Each person flips their own coins, seeded apart from other runs.
    let mut peggy = Seeded::new(o.seed + 21);
    let mut victor = Seeded::new(o.seed + 20);
    let x = schnorr::seeded_nonce(&set, &mut peggy);
    let y = set.g_to(&x);
    println!(
        "Peggy's secret x ({} bits): {}",
        x.bits(),
        big_hex(&set, &x, 8)
    );
    println!("  y = g^x, public: {}", big_hex(&set, &y, 8));

    println!("One conversation, three moves");
    let r = schnorr::seeded_nonce(&set, &mut peggy);
    let t = schnorr::commit(&set, &r);
    let coins = |v: &mut Seeded| {
        Big::from_limbs((0..4).map(|_| v.next_u64()).collect())
    };
    let c = coins(&mut victor);
    let s = schnorr::respond(&set, &x, &r, &c);
    println!("  Peggy:  t = g^r      {}", big_hex(&set, &t, 8));
    println!(
        "  Victor: c            {}... ({} bits)",
        &c.to_hex()[..16],
        c.bits()
    );
    println!("  Peggy:  s = r + c·x  {}", big_hex(&set, &s, 8));
    let ok = schnorr::check(&set, &y, &t, &c, &s);
    println!("  Victor: g^s = t·y^c?  {}", yes(ok));

    println!("Rewinding: the same t, a second challenge");
    let c2 = coins(&mut victor);
    let s2 = schnorr::respond(&set, &x, &r, &c2);
    println!("  Victor: c'           {}...", &c2.to_hex()[..16]);
    println!("  Peggy:  s'           {}", big_hex(&set, &s2, 8));
    let got = schnorr::extract(&set, (&c2, &s2), (&c, &s));
    let hit = got.as_ref() == Some(&x);
    println!(
        "  (s' - s) / (c' - c) = {}: {}",
        got.map(|g| big_hex(&set, &g, 8)).unwrap_or_default(),
        if hit { "Peggy's x" } else { "not x" }
    );

    println!("The simulator: c and s first, then t = g^s / y^c");
    let mut faker = Seeded::new(o.seed + 22);
    let fc = coins(&mut faker);
    let fs = schnorr::seeded_nonce(&set, &mut faker);
    let ft = schnorr::simulate(&set, &y, &fc, &fs);
    println!("  t {}  c {}...", big_hex(&set, &ft, 8), &fc.to_hex()[..8]);
    println!(
        "  Victor's check: {}, and no x was used",
        yes(schnorr::check(&set, &y, &ft, &fc, &fs))
    );
}

fn yes(ok: bool) -> &'static str {
    if ok { "yes" } else { "no" }
}

fn verdict(ok: bool) -> &'static str {
    if ok { "ACCEPTED" } else { "rejected" }
}

fn forge_cmd(o: &Opts) {
    let set = Setting::ffdhe2048();
    let x = login::secret_from_password(&set, "alice", "her own password");
    let y = set.g_to(&x);
    let alice = About {
        y: &y,
        who: b"alice",
        context: b"no session",
    };
    let mut cheat = Seeded::new(o.seed + 30);
    println!("Alice's y, public: {}", big_hex(&set, &y, 8));

    println!("1. A hash of nothing: c = SHA-256 of no bytes");
    let c = schnorr::challenge(&set, Hashing::Nothing, &y, &alice);
    let s = schnorr::seeded_nonce(&set, &mut cheat);
    let t = schnorr::simulate(&set, &y, &c, &s);
    let forged = Proof { t, s };
    println!("  c = {}...  known before any move", &c.to_hex()[..16]);
    println!("  the cheat picks s, then t = g^s / y^c, for Alice's y");
    for how in [Hashing::Nothing, Hashing::Everything] {
        let ok = schnorr::verify(&set, how, &forged, &alice);
        println!("  {:<34} {}", check_name(how), verdict(ok));
    }

    println!("2. A hash of t alone: c = SHA-256(t)");
    // A t nobody knows the steps to: a hash, squared onto 2's walk.
    let h = Big::from_be_bytes(&commit::fingerprint(b"nothing up my sleeve"));
    let t = set.hours.mul(&h, &h);
    let none = About {
        y: &t,
        who: b"",
        context: b"",
    };
    let c = schnorr::challenge(&set, Hashing::OnlyT, &t, &none);
    let s = schnorr::seeded_nonce(&set, &mut cheat);
    // g^s = t·y^c, so y^c = g^s / t and y = (g^s / t)^(1/c).
    let g_s_over_t = schnorr::simulate(&set, &t, &Big::from_u64(1), &s);
    let one_over_c = set.steps.inv(&c).expect("c is not 0");
    let y2 = set.hours.pow(&g_s_over_t, &one_over_c);
    let made = About {
        y: &y2,
        who: b"mallory",
        context: b"no session",
    };
    let forged = Proof { t, s };
    println!("  t = SHA-256(\"nothing up my sleeve\")^2, steps unknown");
    println!("  the cheat picks s, then y' = (g^s / t)^(1/c)");
    println!("  y' = {}", big_hex(&set, &y2, 8));
    for how in [Hashing::OnlyT, Hashing::Everything] {
        let ok = schnorr::verify(&set, how, &forged, &made);
        println!("  {:<34} {}", check_name(how), verdict(ok));
    }
    println!("  (an accepted proof that someone knows the steps to y')");

    println!("3. The full hash on the 23-hour clock: only 11 challenges");
    let tiny = Setting::tiny();
    let y = tiny.g_to(&Big::from_u64(7));
    let peggy = About {
        y: &y,
        who: b"peggy",
        context: b"no session",
    };
    let guess = Big::from_u64(3);
    for k in 0u64.. {
        // aim at c = 3: pick s, make t, hope the hash says 3
        let s = tiny.steps.hour(&Big::from_u64(k));
        let t = schnorr::simulate(&tiny, &y, &guess, &s);
        let c = schnorr::challenge(&tiny, Hashing::Everything, &t, &peggy);
        println!(
            "  try {}: s = {}, t = {}, hash says c = {}",
            k + 1,
            s.to_dec(),
            t.to_dec(),
            c.to_dec()
        );
        if c == guess {
            let p = Proof { t, s };
            let ok = schnorr::verify(&tiny, Hashing::Everything, &p, &peggy);
            println!(
                "  {:<34} {}",
                check_name(Hashing::Everything),
                verdict(ok)
            );
            break;
        }
    }
    println!("  on RFC 7919's clock each try hits with 1 chance in 2^256");
}

fn check_name(how: Hashing) -> &'static str {
    match how {
        Hashing::Nothing => "check that hashes nothing:",
        Hashing::OnlyT => "check that hashes t alone:",
        Hashing::Everything => "check that hashes g, t, y, who, ...:",
    }
}

/// The book's login: Peggy registers, the server sends a session number,
/// Peggy proves. Returns the server and what crossed the wire.
fn book_login(seed: u64) -> (Server, Vec<u8>, Vec<u8>, Big) {
    let set = Setting::ffdhe2048();
    let mut server = Server::new(set.clone());
    let mut server_coins = Seeded::new(seed + 10);
    let mut client_coins = Seeded::new(seed + 11);
    let x = login::secret_from_password(&set, "peggy", "open sesame");
    let y = set.hour_bytes(&set.g_to(&x));
    server.register("peggy", &y).expect("y is on the walk");
    let session = server.start("peggy", &mut server_coins);
    let r = schnorr::seeded_nonce(&set, &mut client_coins);
    let proof = login::client_proof(&set, "peggy", "open sesame", &session, &r);
    (server, session, proof, x)
}

fn login_cmd(o: &Opts) {
    let (mut server, session, proof, x) = book_login(o.seed);
    let set = server.set.clone();
    println!("Registration, once");
    println!("  client: user peggy, password \"open sesame\" (stays here)");
    println!("  client: x from the password: {}...", &x.to_hex()[..16]);
    println!("  client -> server: \"peggy\" and y = g^x (256 bytes)");
    println!("Login");
    println!("  server -> client: session number {}", short(&session, 8));
    println!("  client -> server: \"peggy\" and the proof (t, s), 512 bytes");
    let ok = server.finish("peggy", &session, &proof);
    println!(
        "  server: {}",
        if ok {
            "accepted, welcome peggy"
        } else {
            "rejected"
        }
    );

    let mut coins = Seeded::new(o.seed + 12);
    let s2 = server.start("peggy", &mut coins);
    let r = schnorr::seeded_nonce(&set, &mut coins);
    let wrong = login::client_proof(&set, "peggy", "open sesam", &s2, &r);
    let ok = server.finish("peggy", &s2, &wrong);
    println!("A typo, \"open sesam\": {}", verdict(ok));
    let s3 = server.start("peggy", &mut coins);
    let ok = server.finish("peggy", &s3, &proof);
    println!(
        "Someone replays the first proof at a new login: {}",
        verdict(ok)
    );

    let dir = "lab/out/ch03";
    let path = format!("{dir}/server.log");
    let text = server.log.join("\n") + "\n";
    let saved = std::fs::create_dir_all(dir)
        .and_then(|_| std::fs::write(&path, &text))
        .is_ok();
    println!(
        "The server's log ({} lines, {} bytes{})",
        server.log.len(),
        commas(text.len() as u64),
        if saved {
            format!(", in code/{path}")
        } else {
            String::new()
        }
    );
    for line in &server.log {
        let shown: Vec<String> = line
            .split(' ')
            .map(|w| match w.split_once('=') {
                Some((k, v)) if v.len() > 20 => {
                    format!("{k}={}...", &v[..12])
                }
                _ => w.to_string(),
            })
            .collect();
        println!("  {}", shown.join(" "));
    }
    let x_hex = hex(&set.step_bytes(&x));
    for (what, needle) in [
        ("the password", "open sesame".to_string()),
        ("the password in hex", hex(b"open sesame")),
        ("x in hex", x_hex[x_hex.len() - 64..].to_string()),
    ] {
        let found = text.contains(&needle);
        println!(
            "  search the log for {what}: {}",
            if found { "FOUND" } else { "not there" }
        );
    }
}

fn proof_cmd(o: &Opts) -> Result<(), String> {
    let (server, session, bytes, x) = book_login(o.seed);
    let set = server.set;
    let y = set.g_to(&x);
    let about = About {
        y: &y,
        who: b"peggy",
        context: &session,
    };
    let proof = Proof::from_bytes(&set, &bytes).ok_or("bad proof length")?;
    let c = schnorr::challenge(&set, Hashing::Everything, &proof.t, &about);
    println!("Peggy's login proof, piece by piece");
    println!(
        "  t  {} bytes  {}",
        set.hour_bytes(&proof.t).len(),
        short(&set.hour_bytes(&proof.t), 8)
    );
    println!(
        "  s  {} bytes  {}",
        set.step_bytes(&proof.s).len(),
        short(&set.step_bytes(&proof.s), 8)
    );
    println!("  the proof: {} bytes", bytes.len());
    println!(
        "  c, recomputed by the server (32 bytes):\n    {}",
        c.to_hex()
    );
    if let Some(file) = &o.save {
        let text = format!(
            "# Peggy's login proof from `mum proof` (seed {}).\n\
             # byhand.py checks it with Python's own whole numbers.\n\
             user peggy\nsession {}\ny {}\nt {}\ns {}\n",
            o.seed,
            hex(&session),
            hex(&set.hour_bytes(&y)),
            hex(&set.hour_bytes(&proof.t)),
            hex(&set.step_bytes(&proof.s)),
        );
        std::fs::write(file, text).map_err(|e| format!("{file}: {e}"))?;
    }

    println!("Change one part, and the server says:");
    let flip = |b: &Big| {
        let mut v = set.hour_bytes(b);
        let last = v.len() - 1;
        v[last] ^= 1; // the lowest bit
        Big::from_be_bytes(&v)
    };
    let mut session2 = session.clone();
    session2[31] ^= 1;
    let other = set.g_to(&login::secret_from_password(&set, "peggy", "x"));
    let bad_t = Proof {
        t: flip(&proof.t),
        ..proof.clone()
    };
    let bad_s = Proof {
        s: flip(&proof.s),
        ..proof.clone()
    };
    let changes = [
        ("nothing changed", &proof, &y, b"peggy".as_slice(), &session),
        ("one bit of t", &bad_t, &y, b"peggy", &session),
        ("one bit of s", &bad_s, &y, b"peggy", &session),
        ("the user name, as victor", &proof, &y, b"victor", &session),
        (
            "one bit of the session number",
            &proof,
            &y,
            b"peggy",
            &session2,
        ),
        ("y, as another user's", &proof, &other, b"peggy", &session),
    ];
    for (what, p, yy, who, sess) in changes {
        let a = About {
            y: yy,
            who,
            context: sess,
        };
        let ok = schnorr::verify(&set, Hashing::Everything, p, &a);
        println!("  {what:<31} {}", verdict(ok));
    }
    let ok = schnorr::verify_short(&set, &c, &proof.s, &about);
    println!(
        "The short form (c, s): 32 + 256 = 288 bytes: {}",
        verdict(ok)
    );

    let runs = o.repeat.max(1);
    let mut coins = Seeded::new(o.seed + 13);
    let (mut prove_ms, mut verify_ms, mut short_ms) = (vec![], vec![], vec![]);
    for _ in 0..runs {
        let r = schnorr::seeded_nonce(&set, &mut coins);
        let start = Instant::now();
        let p = schnorr::prove(&set, &x, &r, &about);
        prove_ms.push(start.elapsed().as_secs_f64() * 1e3);
        let start = Instant::now();
        let ok = schnorr::verify(&set, Hashing::Everything, &p, &about);
        verify_ms.push(start.elapsed().as_secs_f64() * 1e3);
        let c = schnorr::challenge(&set, Hashing::Everything, &p.t, &about);
        let start = Instant::now();
        let ok2 = schnorr::verify_short(&set, &c, &p.s, &about);
        short_ms.push(start.elapsed().as_secs_f64() * 1e3);
        if !(ok && ok2) {
            return Err("a timed proof did not verify".into());
        }
    }
    println!("Time on this machine (release build):");
    println!("  prove         {}", spread(prove_ms));
    println!("  verify        {}", spread(verify_ms));
    println!("  verify short  {}", spread(short_ms));
    Ok(())
}

// ---- Chapter 4: circuits ----

fn circuit_cmd(args: &[String]) -> Result<(), String> {
    let arg = |i: usize| args.get(i).map(String::as_str);
    match (arg(0), arg(1), arg(2)) {
        (Some("cubic"), None, None) => {
            cubic_cmd();
            Ok(())
        }
        (Some("sudoku"), None, None) => sudoku_circuit_cmd(),
        (Some("wrong"), None, None) => wrong_cmd(),
        (Some("anatomy"), None, None) => anatomy_cmd(),
        (Some("input"), Some(which), Some(file)) => input_cmd(which, file),
        (Some("compare"), Some(which), Some(path)) => compare_cmd(which, path),
        (Some("toolbox"), None, None) => {
            toolbox_cmd();
            Ok(())
        }
        (Some("claims"), None, None) => {
            claims_cmd();
            Ok(())
        }
        (Some("lie"), None, None) => {
            lie_cmd();
            Ok(())
        }
        (Some("between"), None, None) => {
            between_cmd();
            Ok(())
        }
        (Some("referee"), Some(which), Some(path)) => referee_cmd(which, path),
        _ => Err("usage: mum circuit cubic|sudoku|wrong|anatomy, \
                  mum circuit input cubic|4|9 FILE, \
                  mum circuit compare cubic|4|9 PATH, \
                  mum circuit toolbox|claims|lie|between, \
                  mum circuit referee NAME PATH"
            .to_string()),
    }
}

/// An hour, as a person would write it: on the 254-bit clock, an hour
/// just below the top is a negative number (r - 6 is -6), and a long
/// number is cut to its first 8 digits.
fn num(clock: &clock::Clock, v: &Big) -> String {
    let n = &clock.n;
    let (minus, v) = if n.bits() > 64 && v.add(v) > *n {
        ("-", n.sub(v).expect("v is an hour"))
    } else {
        ("", v.clone())
    };
    let d = v.to_dec();
    if d.len() > 20 {
        format!("{minus}{}...", &d[..8])
    } else {
        format!("{minus}{d}")
    }
}

/// A sum as text: "x3 + x + 5", "cell[0] - 1", "0".
fn sum_text(r: &R1cs, s: &Sum) -> String {
    let mut out = String::new();
    for (w, weight) in &s.0 {
        let k = num(&r.clock, weight);
        let (neg, k) = match k.strip_prefix('-') {
            Some(k) => (true, k.to_string()),
            None => (false, k),
        };
        let term = match (*w, k.as_str()) {
            (0, _) => k.clone(),
            (_, "1") => r.names[*w].clone(),
            _ => format!("{k} {}", r.names[*w]),
        };
        if out.is_empty() {
            out = if neg { format!("-{term}") } else { term };
        } else {
            out += &format!(" {} {term}", if neg { "-" } else { "+" });
        }
    }
    if out.is_empty() { "0".to_string() } else { out }
}

fn row_text(r: &R1cs, row: &Row) -> String {
    format!(
        "({}) * ({}) = ({})",
        sum_text(r, &row.a),
        sum_text(r, &row.b),
        sum_text(r, &row.c)
    )
}

/// "3 x 3 = 9  holds", or "73 x 1 = 73, not 35  FAILS".
fn row_check(r: &R1cs, row: &Row, w: &[Big]) -> String {
    let [a, b, c] = r.sides(row, w);
    let prod = r.clock.mul(&a, &b);
    let n = |v: &Big| num(&r.clock, v);
    if prod == c {
        format!("{} * {} = {}  holds", n(&a), n(&b), n(&prod))
    } else {
        let (a, b, p, c) = (n(&a), n(&b), n(&prod), n(&c));
        format!("{a} * {b} = {p}, not {c}  FAILS")
    }
}

fn show_wires(b: &Builder) {
    let r = &b.r1cs;
    let vals: Vec<String> = b.values.iter().map(|v| num(&r.clock, v)).collect();
    let widths: Vec<usize> = (0..r.wires())
        .map(|i| r.names[i].len().max(vals[i].len()))
        .collect();
    let line = |cells: &[String]| {
        let parts: Vec<String> = cells
            .iter()
            .zip(&widths)
            .map(|(c, w)| format!("{c:>w$}"))
            .collect();
        parts.join("  ")
    };
    println!("  wires   {}", line(&r.names));
    println!("  values  {}", line(&vals));
}

fn show_rows(b: &Builder) {
    let r = &b.r1cs;
    let texts: Vec<String> =
        r.rows.iter().map(|row| row_text(r, row)).collect();
    let w = texts.iter().map(String::len).max().unwrap_or(0);
    for (i, (row, t)) in r.rows.iter().zip(&texts).enumerate() {
        println!("  row {}  {t:<w$}  {}", i + 1, row_check(r, row, &b.values));
    }
}

fn cubic_cmd() {
    println!("x^3 + x + 5 = 35, and Peggy's x is 3");
    println!("On the 23-hour clock (35 = 23 + 12, so 35 is hour 12 there)");
    let b = circuit::cubic(clock::Clock::new(Big::from_u64(23)), 3, 35);
    show_wires(&b);
    show_rows(&b);
    println!("On the 254-bit clock (nothing wraps)");
    let b = circuit::cubic(circuit::clock254(), 3, 35);
    show_wires(&b);
    show_rows(&b);
    println!("A cheat who does not know x tries x = 4");
    let mut b = circuit::cubic(circuit::clock254(), 4, 35);
    show_wires(&b);
    show_rows(&b);
    println!("She writes 27 into x3 to rescue row 3");
    b.values[4] = Big::from_u64(27);
    show_wires(&b);
    show_rows(&b);
}

fn grid_of(text: &str, n: usize) -> Result<Vec<u8>, String> {
    circuit::read_grid(text, n)
}

/// The book's two Sudoku circuits with Peggy's grids.
fn book_sudoku(n: usize) -> Result<Builder, String> {
    let (puzzle, peggy) = if n == 4 {
        (MINI, MINI_PEGGY)
    } else {
        (PUZZLE, PEGGY)
    };
    Ok(circuit::sudoku(
        n,
        &grid_of(puzzle, n)?,
        &grid_of(peggy, n)?,
    ))
}

fn sudoku_circuit_cmd() -> Result<(), String> {
    for (n, files) in [
        (4, "mini.txt, Peggy's mini-peggy.txt"),
        (9, "sudoku.txt, Peggy's peggy.txt"),
    ] {
        let b = book_sudoku(n)?;
        let r = &b.r1cs;
        let cells = n * n;
        let pairs = n * (n - 1) / 2;
        println!("The {n}-by-{n} Sudoku circuit ({files})");
        let line = |what: &str, how: String, count: usize| {
            println!("  {what:<15}{how:<26}= {:>5}", commas(count as u64));
        };
        line(
            "range checks",
            format!("{cells} cells * {} rows", n - 1),
            cells * (n - 1),
        );
        line(
            "all different",
            format!("{} groups * {pairs} pairs", 3 * n),
            3 * n * pairs,
        );
        line("givens", format!("{cells} cells * 1 row"), cells);
        let private = r.wires() - 1 - r.public;
        println!(
            "  rows: {}   wires: {} (1 one, {} public, {} private)",
            commas(r.rows.len() as u64),
            commas(r.wires() as u64),
            r.public,
            commas(private as u64)
        );
        if n == 4 {
            println!("  one row of each kind, as mum wrote them:");
            let pick = [0, 3 * cells, r.rows.len() - cells];
            for i in pick {
                let row = &r.rows[i];
                println!("    row {:>3}  {}", i + 1, row_text(r, row));
                println!("             {}", row.what);
            }
        }
        let bad = r.failing(&b.values);
        println!(
            "  Peggy's grid: {} of {} rows hold",
            commas((r.rows.len() - bad.len()) as u64),
            commas(r.rows.len() as u64)
        );
    }
    Ok(())
}

fn show_failing(b: &Builder) {
    let r = &b.r1cs;
    let bad = r.failing(&b.values);
    println!(
        "  {} of {} rows hold; {} {}:",
        commas((r.rows.len() - bad.len()) as u64),
        commas(r.rows.len() as u64),
        bad.len(),
        if bad.len() == 1 { "fails" } else { "fail" }
    );
    for i in bad {
        let row = &r.rows[i];
        println!("  row {:<5} {}", commas(i as u64 + 1), row.what);
        println!("            {}", row_text(r, row));
        println!("            {}", row_check(r, row, &b.values));
    }
}

fn wrong_cmd() -> Result<(), String> {
    let puzzle = grid_of(PUZZLE, 9)?;
    for (title, text) in [
        ("1. Chapter 1's stuck grid (ch01-cave/stuck.txt)", STUCK),
        (
            "2. A solved grid for another puzzle: every 1 and 2 swapped \
             (ch04-circuits/swapped.txt)",
            SWAPPED,
        ),
        (
            "3. Peggy's grid with r5c5 left empty \
             (ch04-circuits/unfinished.txt)",
            UNFINISHED,
        ),
    ] {
        println!("{title}");
        show_failing(&circuit::sudoku(9, &puzzle, &grid_of(text, 9)?));
    }
    Ok(())
}

/// How many rows fail after one wire value is changed.
fn fails_after(b: &Builder, wire: usize, value: Big) -> usize {
    let mut w = b.values.clone();
    w[wire] = value;
    b.r1cs.failing(&w).len()
}

fn anatomy_cmd() -> Result<(), String> {
    let b = book_sudoku(9)?;
    let r = &b.r1cs;
    let count =
        |prefix: &str| r.names.iter().filter(|n| n.starts_with(prefix)).count();
    let (puzzle, cells) = (count("puzzle["), count("cell["));
    let (helpers, inverses) = (count("t["), count("inv["));
    let bytes = r.clock.n.bits().div_ceil(8);
    println!("The 9-by-9 Sudoku circuit, laid out");
    println!(
        "  rows  {}  (weights that are not 0: {})",
        commas(r.rows.len() as u64),
        commas(r.weights() as u64)
    );
    println!("  wires {}", commas(r.wires() as u64));
    let line = |what: &str, k: usize, who: &str| {
        println!("    {what:<28}{:>5}  {who}", commas(k as u64));
    };
    line("wire 0, the number 1", 1, "public");
    line("the puzzle (0 = empty)", puzzle, "public");
    line("Peggy's digits", cells, "private");
    line("range-check helpers", helpers, "private");
    line("inverses", inverses, "private");
    println!(
        "  each value: an hour below r ({} bits), {bytes} bytes",
        r.clock.n.bits()
    );
    let total = r.wires() * bytes;
    let public = (1 + r.public) * bytes;
    println!(
        "  the witness: {} * {bytes} = {} bytes ({:.1} KiB)",
        commas(r.wires() as u64),
        commas(total as u64),
        total as f64 / 1024.0
    );
    println!(
        "    Victor knows {} * {bytes} = {} bytes; Peggy's alone: {} * {bytes} = {} bytes",
        1 + r.public,
        commas(public as u64),
        commas((r.wires() - 1 - r.public) as u64),
        commas((total - public) as u64)
    );
    let biggest = |prefix: &str| {
        (0..r.wires())
            .filter(|&i| r.names[i].starts_with(prefix))
            .map(|i| b.values[i].bits())
            .max()
            .unwrap_or(0)
    };
    println!(
        "  the largest value, in bits: digits {}, helpers {}, inverses {}",
        biggest("cell["),
        biggest("t["),
        biggest("inv[")
    );
    let at = |name: &str| r.names.iter().position(|n| n == name).expect("wire");
    let two = r.clock.inv(&Big::from_u64(2)).expect("2 has an inverse");
    println!("    (1/2 on this clock is {})", two.to_dec());
    println!("Change one value, and Victor's check says:");
    let n = |v: u64| Big::from_u64(v);
    let r1c1 = at("cell[0]");
    for (what, wire, value) in [
        ("nothing changed", 0, n(1)),
        ("Peggy's r1c1, 7 -> 8", r1c1, n(8)),
        ("one range helper, t[0][0]", at("t[0][0]"), n(1)),
        ("one inverse, inv[0][0]", at("inv[0][0]"), n(1)),
        ("a given, puzzle[2], 3 -> 4", at("puzzle[2]"), n(4)),
        ("wire 0, the 1, -> 2", 0, n(2)),
    ] {
        let k = fails_after(&b, wire, value);
        let rows = if k == 1 { "row fails" } else { "rows fail" };
        println!("  {what:<30} {} {rows}", commas(k as u64));
    }
    Ok(())
}

/// mum's circuit for `which` (cubic, 4 or 9) with Peggy's input.
fn book_circuit(which: &str) -> Result<Builder, String> {
    match which {
        "cubic" => Ok(circuit::cubic(circuit::clock254(), 3, 35)),
        "4" => book_sudoku(4),
        "9" => book_sudoku(9),
        _ => Err(format!("{which}: expected cubic, 4 or 9")),
    }
}

/// circom's input file for Peggy's witness: every input signal by name.
fn input_cmd(which: &str, file: &str) -> Result<(), String> {
    let b = book_circuit(which)?;
    let r = &b.r1cs;
    let text = if which == "cubic" {
        "{\"x\": \"3\"}\n".to_string()
    } else {
        let list = |p: &str| {
            let v: Vec<String> = (0..r.wires())
                .filter(|&i| r.names[i].starts_with(p))
                .map(|i| format!("\"{}\"", b.values[i].to_dec()))
                .collect();
            v.join(", ")
        };
        format!(
            "{{\"puzzle\": [{}],\n \"cell\": [{}]}}\n",
            list("puzzle["),
            list("cell[")
        )
    };
    std::fs::write(file, text).map_err(|e| format!("{file}: {e}"))
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn compare_cmd(which: &str, path: &str) -> Result<(), String> {
    let b = book_circuit(which)?;
    let mine = &b.r1cs;
    let base = path.rsplit('/').next().unwrap_or(path);
    let theirs = circom::read_r1cs(&read(&format!("{path}.r1cs"))?, base)?;
    let (prime, witness) =
        circom::read_wtns(&read(&format!("{path}.wtns"))?, base)?;
    let sym = read(&format!("{path}.sym"))?;
    let names = circom::read_sym(&String::from_utf8_lossy(&sym))?;
    println!("circom's {base}.r1cs and mum's circuit");
    let same = |ok: bool| if ok { "the same" } else { "DIFFERENT" };
    println!(
        "  prime:          {}",
        same(theirs.prime == mine.clock.n && prime == mine.clock.n)
    );
    let row = |what: &str, c: usize, m: usize| {
        let mark = if c == m { "" } else { "  DIFFERENT" };
        println!(
            "  {what:<15} circom {:>5}   mum {:>5}{mark}",
            commas(c as u64),
            commas(m as u64)
        );
    };
    row("rows:", theirs.r1cs.rows.len(), mine.rows.len());
    row("wires:", theirs.wires, mine.wires());
    row(
        "public:",
        theirs.public_outputs + theirs.public_inputs,
        mine.public,
    );
    // circom's witness, put in mum's wire order by name
    let mut by_name = vec![Big::from_u64(1)];
    for name in &mine.names[1..] {
        let w = names
            .get(name)
            .ok_or(format!("circom has no wire {name}"))?;
        by_name.push(witness.get(*w).ok_or("witness too short")?.clone());
    }
    let equal = (0..mine.wires())
        .filter(|&i| by_name[i] == b.values[i])
        .count();
    let in_order = witness.len() == b.values.len() && witness == b.values;
    println!("circom's witness ({base}.wtns) for Peggy's input");
    println!(
        "  {} values; by name, equal to mum's: {} of {}{}",
        commas(witness.len() as u64),
        commas(equal as u64),
        commas(mine.wires() as u64),
        if in_order {
            " (and in the same order)"
        } else {
            ""
        }
    );
    let verdict = |bad: Vec<usize>, total: usize| {
        if bad.is_empty() {
            format!("all {} hold", commas(total as u64))
        } else {
            format!("{} of {} FAIL", bad.len(), commas(total as u64))
        }
    };
    println!(
        "  mum's rows on circom's witness:   {}",
        verdict(mine.failing(&by_name), mine.rows.len())
    );
    // mum's witness, put in circom's wire order by name
    let mut theirs_order = vec![Big::zero(); theirs.wires];
    theirs_order[0] = Big::from_u64(1);
    for (i, name) in mine.names.iter().enumerate().skip(1) {
        theirs_order[names[name]] = b.values[i].clone();
    }
    let n = theirs.r1cs.rows.len();
    println!(
        "  circom's rows on mum's witness:   {}",
        verdict(theirs.r1cs.failing(&theirs_order), n)
    );
    if equal != mine.wires()
        || !mine.failing(&by_name).is_empty()
        || !theirs.r1cs.failing(&theirs_order).is_empty()
        || theirs.r1cs.rows.len() != mine.rows.len()
    {
        return Err("circom and mum disagree".into());
    }
    Ok(())
}

// ---- Chapter 5: your own circuits ----

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

/// The hour k below the top of the 254-bit clock: -k, as a number.
fn minus(k: u64) -> Big {
    circuit::clock254().sub(&Big::zero(), &n(k))
}

/// "13 of 14 rows hold" and, for each failing row, what it checks.
fn verdict_line(label: &str, b: &Builder) {
    let r = &b.r1cs;
    let bad = r.failing(&b.values);
    let total = commas(r.rows.len() as u64);
    let held = commas((r.rows.len() - bad.len()) as u64);
    println!("  {label}: {held} of {total} rows hold");
    for i in bad {
        let row = &r.rows[i];
        println!("    fails, row {}: {}", i + 1, row.what);
        println!("      {}", row_check(r, row, &b.values));
    }
}

/// A sum's value as a person would write it.
fn val(b: &Builder, s: &Sum) -> String {
    num(b.clock(), &b.value(s))
}

/// The rows whose text says `what` left out: a circuit with missing
/// equations, as a careless writer might leave it.
fn without(mut b: Builder, what: &str) -> Builder {
    b.r1cs.rows.retain(|row| !row.what.contains(what));
    b
}

fn toolbox_cmd() {
    use mum::toolbox::{bits, is_bit, is_zero, less_than, number, select};
    println!("1. \"x is 0 or 1\": the row (x) * (x - 1) = (0)");
    for v in [0, 1, 2, 13] {
        let mut b = Builder::new(circuit::clock254());
        let x = b.private("x", v);
        is_bit(&mut b, &Sum::wire(x), "x is 0 or 1");
        let row = &b.r1cs.rows[0];
        println!("  x = {v:<3} {}", row_check(&b.r1cs, row, &b.values));
    }
    println!("2. \"x fits in 4 bits\", x = 13");
    let mut b = Builder::new(circuit::clock254());
    let x = b.private("x", 13);
    bits(&mut b, &Sum::wire(x), 4, "x");
    show_wires(&b);
    show_rows(&b);
    println!("  A cheat writes 13 into x[0] and 0 into the other bits");
    let mut cheat = b.values.clone();
    cheat[2..6].clone_from_slice(&[n(13), n(0), n(0), n(0)]);
    for (i, row) in b.r1cs.rows.iter().enumerate() {
        if !b.r1cs.holds(row, &cheat) {
            let check = row_check(&b.r1cs, row, &cheat);
            println!("    fails, row {}: {}", i + 1, row.what);
            println!("      {check}");
        }
    }
    let mut b = Builder::new(circuit::clock254());
    let x = b.private("x", 20);
    bits(&mut b, &Sum::wire(x), 4, "x");
    verdict_line("x = 20, with the bits of 20 written in", &b);
    println!("3. \"x < y\" for 3-bit numbers: the bits of d = x + 8 - y,");
    println!(
        "   lowest first, worth 1 2 4 8; the top bit 1 means \"not less\""
    );
    for (xv, yv) in [(3, 6), (6, 3), (5, 5)] {
        let mut b = Builder::new(circuit::clock254());
        let (x, y) = (b.private("x", xv), b.private("y", yv));
        let (xs, ys) = (Sum::wire(x), Sum::wire(y));
        let lt = less_than(&mut b, &xs, &ys, 3, "d");
        let d: Vec<String> = (3..7).map(|i| val(&b, &Sum::wire(i))).collect();
        let held = b.r1cs.rows.len() - b.r1cs.failing(&b.values).len();
        println!(
            "  {xv} < {yv}: d = {xv} + 8 - {yv} = {:<2}  bits {}  \
             answer {}  ({held} of {} rows hold)",
            xv + 8 - yv,
            d.join(" "),
            val(&b, &lt),
            b.r1cs.rows.len()
        );
    }
    println!("4. Mia's door: born before 20081211? (dates of 32 bits)");
    let cut = 20081211;
    let b = mum::claims::born_before(cut, n(20080314), true);
    println!("  rows: {}  wires: {}", b.r1cs.rows.len(), b.r1cs.wires());
    verdict_line("born 20080314", &b);
    let b = mum::claims::born_before(cut, n(20090101), true);
    verdict_line("born 20090101", &b);
    let b = mum::claims::born_before(cut, minus(1), true);
    verdict_line("born -1 (the hour just below the top)", &b);
    let b = mum::claims::born_before(cut, minus(1), false);
    let d: Vec<String> = (3..36).map(|i| val(&b, &Sum::wire(i))).collect();
    println!("  the same, without the 33 rows that check the date:");
    let clock = circuit::clock254();
    let d_value = clock.sub(&clock.add(&minus(1), &n(1 << 32)), &n(cut));
    println!("    d = -1 + 2^32 - 20081211 = {}", num(&clock, &d_value));
    println!("    d's bits, lowest first: {}", d.join(""));
    verdict_line("born -1", &b);
    println!(
        "5. \"Is x zero?\": (x) * (inv) = (1 - out) and (x) * (out) = (0)"
    );
    for v in [5, 0] {
        let mut b = Builder::new(circuit::clock254());
        let x = b.private("x", v);
        let out = is_zero(&mut b, &Sum::wire(x), "z");
        println!(
            "  x = {v}: inv = {}, out = {}",
            val(&b, &Sum::wire(out - 1)),
            val(&b, &Sum::wire(out))
        );
        show_rows(&b);
        let mut cheat = b.values.clone();
        let (lie_inv, lie_out) = if v == 0 { (0, 0) } else { (0, 1) };
        cheat[2..4].clone_from_slice(&[n(lie_inv), n(lie_out)]);
        println!("  A cheat says out = {lie_out} (helper {lie_inv})");
        for (i, row) in b.r1cs.rows.iter().enumerate() {
            let check = row_check(&b.r1cs, row, &cheat);
            println!("    row {}  {check}", i + 1);
        }
    }
    println!("6. \"If admin then 1000, else 50\": out = c * (1000 - 50) + 50");
    for (v, checked) in [(1, true), (0, true), (2, false), (2, true)] {
        let mut b = Builder::new(circuit::clock254());
        let c = b.private("c", v);
        if checked {
            is_bit(&mut b, &Sum::wire(c), "c is 0 or 1");
        }
        let (hi, lo) = (number(&b, 1000), number(&b, 50));
        let out = select(&mut b, &Sum::wire(c), &hi, &lo, "limit");
        let label = format!(
            "c = {v}, limit = {}{}",
            val(&b, &Sum::wire(out)),
            if checked { "" } else { ", no bit row for c" }
        );
        verdict_line(&label, &b);
    }
}

fn claims_cmd() {
    use mum::claims::{between, cubic, factor};
    let sizes = |b: &Builder| {
        let r = &b.r1cs;
        println!(
            "  rows: {}   wires: {} (1 one, {} public, {} private)",
            r.rows.len(),
            r.wires(),
            r.public,
            r.wires() - 1 - r.public
        );
    };
    println!(
        "1. \"I know two numbers whose product is 91, neither of them 1\""
    );
    sizes(&factor(91, n(7), n(13)));
    verdict_line("x = 7, y = 13", &factor(91, n(7), n(13)));
    verdict_line("x = 1, y = 91", &factor(91, n(1), n(91)));
    let clock = circuit::clock254();
    let half = clock.mul(&n(91), &clock.inv(&n(2)).expect("2 is not 0"));
    println!("  x = 2, y = 91 / 2 on the clock = {}", half.to_dec());
    let b = factor(91, n(2), half.clone());
    verdict_line("  without the 7-bit checks", &without(b, "bits"));
    verdict_line("  with them", &factor(91, n(2), half));
    println!("2. \"I know x with x^3 + x + 5 = 35\"");
    sizes(&cubic(3));
    verdict_line("x = 3", &cubic(3));
    verdict_line("x = 4", &cubic(4));
    println!("3. \"My secret number is between 18 and 120\"");
    sizes(&between(18, 120, n(19)));
    for x in [19, 18, 120, 17, 121] {
        verdict_line(&format!("x = {x}"), &between(18, 120, n(x)));
    }
}

/// "x < y" for public 8-bit x and y, asserted: the rows of less_than and
/// one row saying its answer is 1.
fn claim_less(x: u64, y: u64) -> Builder {
    use mum::toolbox::{equal, less_than, number};
    let mut b = Builder::new(circuit::clock254());
    let (x, y) = (b.public("x", x), b.public("y", y));
    let lt = less_than(&mut b, &Sum::wire(x), &Sum::wire(y), 8, "d");
    let one = number(&b, 1);
    equal(&mut b, &lt, &one, "x < y");
    b
}

fn lie_cmd() {
    println!("The claim \"200 < 100\", 8-bit numbers, both public");
    println!("  d = 200 + 256 - 100 = 356 = 256 + 100: top bit 1, not less");
    let b = claim_less(200, 100);
    println!(
        "  rows: {} (9 bits of d, 1 sum, 1 \"x < y\")",
        b.r1cs.rows.len()
    );
    verdict_line("the true bits of 356", &b);
    // The cheat: no top bit; bit 7 counts twice, 2 * 128 = 256.
    let lie: Vec<u64> = vec![0, 0, 1, 0, 0, 1, 1, 2, 0];
    let mut cheat = b.clone();
    for (i, &v) in lie.iter().enumerate() {
        cheat.values[3 + i] = n(v);
    }
    let text: Vec<String> = lie.iter().map(u64::to_string).collect();
    println!("  A cheat's bits, lowest first: {}", text.join(" "));
    println!(
        "    4 + 32 + 64 + 2 * 128 = {}, and the top bit is 0",
        4 + 32 + 64 + 256
    );
    verdict_line("the full circuit", &cheat);
    let one_gone = without(cheat.clone(), "d[7] is 0 or 1");
    verdict_line("without the row \"d[7] is 0 or 1\"", &one_gone);
    let all_gone = without(cheat, "is 0 or 1");
    verdict_line("without any bit row", &all_gone);
}

fn between_cmd() {
    let b = mum::claims::between(18, 120, n(19));
    let r = &b.r1cs;
    println!("\"My secret number is between 18 and 120\", Peggy's x = 19");
    println!("  wires: {}", r.wires());
    let group = |prefix: &str| -> Vec<usize> {
        (0..r.wires())
            .filter(|&i| r.names[i].starts_with(prefix))
            .collect()
    };
    for i in 0..4 {
        let who = if i <= r.public { "public" } else { "private" };
        let v = val(&b, &Sum::wire(i));
        println!("    {:<13}{v:<4} {who}", r.names[i]);
    }
    for (prefix, note) in [
        ("xbits[", "19 = 1 + 2 + 16"),
        ("above[", "d = 17 + 128 - 19 = 126"),
        ("below[", "d = 19 + 128 - 121 = 26"),
    ] {
        let w = group(prefix);
        let bits: Vec<String> =
            w.iter().map(|&i| val(&b, &Sum::wire(i))).collect();
        let name = format!("{prefix}0..{}]", w.len() - 1);
        println!("    {name:<13}{}  private", bits.join(" "));
        println!("    {:<13}({note})", "");
    }
    println!("  rows: {}", r.rows.len());
    for (i, row) in r.rows.iter().enumerate() {
        let check = row_check(r, row, &b.values);
        println!("    {:>2}  {:<34}{check}", i + 1, row.what);
    }
    let bytes = r.clock.n.bits().div_ceil(8);
    let public = 1 + r.public;
    println!(
        "  the witness: {} * {bytes} = {} bytes",
        r.wires(),
        r.wires() * bytes
    );
    println!(
        "    Victor knows {public} * {bytes} = {} (one, lo, hi); \
         Peggy's alone: {} * {bytes} = {}",
        public * bytes,
        r.wires() - public,
        (r.wires() - public) * bytes
    );
}

/// Wire names that differ: (mum's name starts with, circom's instead).
type Renames = Vec<(&'static str, &'static str)>;

/// mum's circuit for one of circom.sh's files, with the names circom
/// gives the same wires.
fn referee_circuit(which: &str) -> Result<(Builder, Renames), String> {
    use mum::claims;
    use mum::toolbox::{bits, is_zero, less_than, select};
    let mut b = Builder::new(circuit::clock254());
    let renames = match which {
        "bits8" => {
            let x = b.private("in", 200);
            bits(&mut b, &Sum::wire(x), 8, "out");
            vec![]
        }
        "lessthan32" => {
            let x = Sum::wire(b.private("in[0]", 20080314));
            let y = Sum::wire(b.private("in[1]", 20081211));
            less_than(&mut b, &x, &y, 32, "n2b");
            vec![("n2b[", "n2b.out[")]
        }
        "iszero" => {
            let x = b.private("in", 5);
            is_zero(&mut b, &Sum::wire(x), "z");
            vec![("z.", "")]
        }
        "select" => {
            let c0 = Sum::wire(b.private("c[0]", 50));
            let c1 = Sum::wire(b.private("c[1]", 1000));
            let s = Sum::wire(b.private("s", 1));
            select(&mut b, &s, &c1, &c0, "out");
            vec![]
        }
        "factor" => {
            b = claims::factor(91, n(7), n(13));
            vec![("xbits[", "xbits.out["), ("ybits[", "ybits.out[")]
        }
        "cubic" => {
            b = claims::cubic(3);
            vec![]
        }
        "between" => {
            b = claims::between(18, 120, n(19));
            vec![
                ("xbits[", "xbits.out["),
                ("above[", "above.n2b.out["),
                ("below[", "below.n2b.out["),
            ]
        }
        _ => return Err(format!("{which}: no such circuit")),
    };
    Ok((b, renames))
}

/// A row is linear when one of its two multiplied sums is a plain
/// number (only the wire one, or nothing): circom counts those apart.
fn linear(row: &Row) -> bool {
    let plain = |s: &Sum| s.0.iter().all(|(w, _)| *w == 0);
    plain(&row.a) || plain(&row.b)
}

fn referee_cmd(which: &str, path: &str) -> Result<(), String> {
    let (b, renames) = referee_circuit(which)?;
    let mine = &b.r1cs;
    let base = path.rsplit('/').next().unwrap_or(path);
    let theirs = circom::read_r1cs(&read(&format!("{path}.r1cs"))?, base)?;
    let (prime, witness) =
        circom::read_wtns(&read(&format!("{path}.wtns"))?, base)?;
    let sym = read(&format!("{path}.sym"))?;
    let names = circom::read_sym(&String::from_utf8_lossy(&sym))?;
    let rows = &theirs.r1cs.rows;
    let lin = rows.iter().filter(|r| linear(r)).count();
    let my_lin = mine.rows.iter().filter(|r| linear(r)).count();
    let same = theirs.prime == mine.clock.n && prime == mine.clock.n;
    println!("circom's {base}.r1cs and mum's circuit");
    println!("  prime: {}", if same { "the same" } else { "DIFFERENT" });
    println!(
        "  rows:  circom {:>2} ({:>2} non-linear + {lin} linear)",
        rows.len(),
        rows.len() - lin,
    );
    println!(
        "         mum    {:>2} ({:>2} non-linear + {my_lin} linear)",
        mine.rows.len(),
        mine.rows.len() - my_lin,
    );
    println!(
        "  wires: circom {:>2}   mum {:>2}",
        theirs.wires,
        mine.wires()
    );
    if mine.public > 0 {
        println!(
            "  public inputs: circom {}   mum {}",
            theirs.public_inputs + theirs.public_outputs,
            mine.public
        );
    }
    let theirs_ok = theirs.r1cs.failing(&witness).is_empty();
    println!(
        "  circom's rows on circom's witness, checked by mum: {}",
        if theirs_ok { "all hold" } else { "SOME FAIL" }
    );
    // mum's wires in circom's witness, found by name
    let mut by_name = vec![n(1)];
    for name in &mine.names[1..] {
        let mut theirs_name = name.clone();
        for (from, to) in &renames {
            if let Some(rest) = name.strip_prefix(from) {
                theirs_name = format!("{to}{rest}");
            }
        }
        let w = names
            .get(&theirs_name)
            .ok_or(format!("circom has no wire {theirs_name}"))?;
        by_name.push(witness.get(*w).ok_or("witness too short")?.clone());
    }
    let equal = (0..mine.wires())
        .filter(|&i| by_name[i] == b.values[i])
        .count();
    println!(
        "  mum's {} wires found in circom's witness by name: {equal} equal",
        mine.wires()
    );
    let mine_ok = mine.failing(&by_name).is_empty();
    println!(
        "  mum's rows on circom's values: {}",
        if mine_ok { "all hold" } else { "SOME FAIL" }
    );
    if !same || !theirs_ok || !mine_ok || equal != mine.wires() {
        return Err("circom and mum disagree".into());
    }
    Ok(())
}

// ---- Chapter 6: polynomials, thousands of checks in one ---------------

fn c17() -> clock::Clock {
    clock::Clock::new(n(17))
}

fn hours_of(v: &[u64]) -> Vec<Big> {
    v.iter().map(|&k| n(k)).collect()
}

/// A long hour as its first 8 decimal digits: "12345678...".
fn dec8(v: &Big) -> String {
    let d = v.to_dec();
    if d.len() > 12 {
        format!("{}...", &d[..8])
    } else {
        d
    }
}

/// One line of a table over the hours 0 to 16: a label, then a value per
/// hour, 3 characters each.
fn hour_line(label: &str, cells: &[String]) {
    let cells: Vec<String> = cells.iter().map(|c| format!("{c:>3}")).collect();
    println!("  {label:<7}{}", cells.join("").trim_end());
}

fn values_at(c: &clock::Clock, p: &Poly, hours: &[u64]) -> Vec<String> {
    hours.iter().map(|&h| p.eval(c, &n(h)).to_dec()).collect()
}

/// r / d as "6.4e72": how many hours of the clock per hour where two
/// curves of degree d can agree.
fn one_in(r: &Big, d: u64) -> String {
    let q = r.divrem(&n(d)).expect("d is not 0").0.to_dec();
    format!("{}.{}e{}", &q[..1], &q[1..2], q.len() - 1)
}

fn poly_cmd() {
    let c = c17();
    let all: Vec<u64> = (0..17).collect();
    let head: Vec<String> = all.iter().map(u64::to_string).collect();
    println!("On the 17-hour clock: the line through (1, 2) and (2, 5)");
    let line = poly::interpolate(&c, &hours_of(&[1, 2]), &hours_of(&[2, 5]));
    println!(
        "  {}   (3x - 1, written on the clock: -1 is 16)",
        line.text(&c)
    );
    hour_line("hour", &head);
    hour_line("line", &values_at(&c, &line, &all));

    println!("A bend through (1, 2), (2, 5) and (3, 10): a helper per hour");
    let xs = hours_of(&[1, 2, 3]);
    let helpers: Vec<Poly> = (0..3).map(|j| poly::helper(&c, &xs, j)).collect();
    for (j, h) in helpers.iter().enumerate() {
        let at = values_at(&c, h, &[1, 2, 3]).join(" ");
        println!(
            "  helper {} = {:<16}  at the hours 1, 2, 3: {at}",
            j + 1,
            h.text(&c)
        );
    }
    let mut bend = Poly::default();
    for (h, y) in helpers.iter().zip([2, 5, 10]) {
        bend = bend.add(&c, &h.scale(&c, &n(y)));
    }
    println!(
        "  2 * helper 1 + 5 * helper 2 + 10 * helper 3 = {}",
        bend.text(&c)
    );
    hour_line("hour", &head);
    hour_line("x^2+1", &values_at(&c, &bend, &all));
    let roots: Vec<String> = all
        .iter()
        .filter(|&&h| bend.eval(&c, &n(h)).is_zero())
        .map(u64::to_string)
        .collect();
    println!("  where x^2 + 1 is 0 on this clock: {}", roots.join(" "));

    println!("Two lists that differ in one place: 2 5 10 and 2 5 11");
    let q = poly::interpolate(&c, &xs, &hours_of(&[2, 5, 11]));
    println!("  P = {}", bend.text(&c));
    println!("  Q = {}", q.text(&c));
    hour_line("hour", &head);
    hour_line("P", &values_at(&c, &bend, &all));
    hour_line("Q", &values_at(&c, &q, &all));
    let same: Vec<u64> = all
        .iter()
        .copied()
        .filter(|&h| bend.eval(&c, &n(h)) == q.eval(&c, &n(h)))
        .collect();
    let marks: Vec<String> = all
        .iter()
        .map(|h| if same.contains(h) { "=" } else { "" }.to_string())
        .collect();
    hour_line("same", &marks);
    let list: Vec<String> = same.iter().map(u64::to_string).collect();
    println!(
        "  they agree at {} of 17 hours: {}",
        same.len(),
        list.join(" ")
    );
    let diff = q.sub(&c, &bend);
    println!("  Q - P = {}, which is helper 3", diff.text(&c));

    // Peggy's row 1, and a cheat's with one cell changed
    let grid = grid_of(PEGGY, 9).expect("the book's grid");
    let row: Vec<u64> = grid[..9].iter().map(|&d| d as u64).collect();
    let mut cheat = row.clone();
    cheat[1] = 7;
    let text =
        |r: &[u64]| r.iter().map(u64::to_string).collect::<Vec<_>>().join(" ");
    println!(
        "Peggy's row 1, {}, at the hours 1 to 9 (degree 8),",
        text(&row)
    );
    println!("and a cheat's, {}: r1c2 changed from 5 to 7", text(&cheat));
    let nine = hours_of(&(1..=9).collect::<Vec<u64>>());
    let agree = |k: &clock::Clock, hours: &[Big]| {
        let p = poly::interpolate(k, &nine, &hours_of(&row));
        let q = poly::interpolate(k, &nine, &hours_of(&cheat));
        hours
            .iter()
            .filter(|h| p.eval(k, h) == q.eval(k, h))
            .map(|h| h.to_dec())
            .collect::<Vec<String>>()
    };
    let on17 = agree(&c, &hours_of(&all));
    println!(
        "  on the 17-hour clock they agree at {} of 17 hours: {}",
        on17.len(),
        on17.join(" ")
    );
    let big = circuit::clock254();
    let mut rng = Seeded::new(SEED);
    let tries = 100_000;
    let random: Vec<Big> = (0..tries)
        .map(|_| poly::random_hour(&big, &mut rng))
        .collect();
    let hits = agree(&big, &random).len();
    let at_rows = agree(&big, &nine);
    println!(
        "  on the 254-bit clock: at {} of the hours 1 to 9 ({}),",
        at_rows.len(),
        at_rows.join(" ")
    );
    println!(
        "    and at {hits} of {} random hours (seed {SEED})",
        commas(tries)
    );

    println!("A random hour lands where two different curves agree");
    println!("with a chance of at most (degree) / (hours on the clock):");
    println!("  degree 2, the 17-hour clock:      2 in 17");
    let r = &big.n;
    println!("  degree 8, the 254-bit clock:      1 in {}", one_in(r, 8));
    println!(
        "  degree 3,400, the 254-bit clock:  1 in {}",
        one_in(r, 3400)
    );
}

fn qap_cmd(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("cubic") if args.len() == 1 => {
            qap_cubic_cmd();
            Ok(())
        }
        Some("sudoku") => qap_sudoku_cmd(&opts(&args[1..])?),
        Some("wall") => qap_wall_cmd(&opts(&args[1..])?),
        _ => Err("usage: mum qap cubic|wall, mum qap sudoku [--trials N] \
                  [--seed S] [--save FILE]"
            .to_string()),
    }
}

/// The three totals of every row, printed as three lines over the hours.
fn show_totals(q: &Qap, b: &Builder, p: &Curves) {
    let k = &q.clock;
    let [ta, tb, tc] = Qap::totals(&b.r1cs, &b.values);
    let line = |name: &str, t: &[Big], c: &Poly, letter: &str| {
        let vals: Vec<String> =
            t.iter().map(|v| format!("{:>3}", v.to_dec())).collect();
        println!("  {name:<7}{}   -> {letter} = {}", vals.join(""), c.text(k));
    };
    println!("  hour     1  2  3");
    line("first", &ta, &p.a, "A");
    line("second", &tb, &p.b, "B");
    line("third", &tc, &p.c, "C");
}

fn qap_cubic_cmd() {
    let c = c17();
    let all: Vec<u64> = (0..17).collect();
    let b = circuit::cubic(c.clone(), 3, 35);
    println!("x^3 + x + 5 = 35 on the 17-hour clock (35 is hour 1), x = 3");
    show_wires(&b);
    show_rows(&b);
    let q = Qap::new(&b.r1cs);
    let p = q.curves(&b.r1cs, &b.values);
    println!("Row j sits at the hour j; its three totals become three curves");
    show_totals(&q, &b, &p);
    let top = p.a.mul(&c, &p.b).sub(&c, &p.c);
    println!("  A * B = {}", p.a.mul(&c, &p.b).text(&c));
    println!("  A * B - C = {}", top.text(&c));
    println!(
        "    at the hours 1, 2, 3: {}",
        values_at(&c, &top, &[1, 2, 3]).join(" ")
    );
    println!("Z = (x - 1)(x - 2)(x - 3) = {}", q.z.text(&c));
    println!(
        "(A * B - C) / Z: H = {}, remainder {}",
        p.h.text(&c),
        p.rest.text(&c)
    );
    let pass = |p: &Curves| -> Vec<u64> {
        all.iter()
            .copied()
            .filter(|&s| q.check_at(p, &n(s)))
            .collect()
    };
    println!("Victor checks A(s) * B(s) - C(s) = H(s) * Z(s) at every hour s");
    println!("  Peggy passes at {} of 17 hours", pass(&p).len());

    let cb = circuit::cubic(c.clone(), 4, 35);
    let failing = cb.r1cs.failing(&cb.values);
    let row = &cb.r1cs.rows[failing[0]];
    println!(
        "A cheat with x = 4: row {} fails, {}",
        failing[0] + 1,
        row_check(&cb.r1cs, row, &cb.values)
    );
    show_wires(&cb);
    let cq = q.curves(&cb.r1cs, &cb.values);
    show_totals(&q, &cb, &cq);
    println!(
        "  (A * B - C) / Z: H = {}, remainder {}",
        cq.h.text(&c),
        cq.rest.text(&c)
    );
    let hours: Vec<String> = pass(&cq).iter().map(u64::to_string).collect();
    println!(
        "  she passes at {} of 17 hours: {}",
        hours.len(),
        hours.join(" ")
    );
    let mut rng = Seeded::new(SEED);
    let tries = 17_000;
    let caught = (0..tries)
        .filter(|_| !q.check_at(&cq, &n(rng.below(17) as u64)))
        .count();
    println!(
        "  {} random hours: caught {} times = {:.3} (15/17 = {:.3})",
        commas(tries),
        commas(caught as u64),
        caught as f64 / tries as f64,
        15.0 / 17.0
    );

    println!("The QAP of this circuit: each wire's own curves (any witness)");
    println!("  wire  first             second          third");
    let r = &b.r1cs;
    for i in 0..r.wires() {
        let [wa, wb, wc] = q.wire_curves(r, i);
        println!(
            "  {:<4}  {:<16}  {:<14}  {}",
            r.names[i],
            wa.text(&c),
            wb.text(&c),
            wc.text(&c)
        );
    }
    let per: Vec<Poly> = (0..r.wires())
        .map(|i| q.wire_curves(r, i)[0].clone())
        .collect();
    println!(
        "  1 * one + 1 * out + 3 * x + 9 * x2 + 10 * x3, first curves: {}",
        q.combine(&per, &b.values).text(&c)
    );
}

/// Median, min and max of timings in microseconds, as "12.3 us (min ...".
fn spread_us(mut us: Vec<f64>) -> String {
    us.sort_by(f64::total_cmp);
    let f = |v: f64| {
        if v >= 100.0 {
            format!("{v:.0}")
        } else {
            format!("{v:.2}")
        }
    };
    format!(
        "{} us (min {}, max {}, {} runs)",
        f(us[us.len() / 2]),
        f(us[0]),
        f(us[us.len() - 1]),
        us.len()
    )
}

/// Times one job 11 times, `reps` repetitions each: microseconds per
/// repetition.
fn time_us(reps: u32, mut job: impl FnMut()) -> String {
    let runs: Vec<f64> = (0..11)
        .map(|_| {
            let t = Instant::now();
            for _ in 0..reps {
                job();
            }
            t.elapsed().as_secs_f64() * 1e6 / reps as f64
        })
        .collect();
    spread_us(runs)
}

fn secs(t: Instant) -> String {
    format!("{:.2} s", t.elapsed().as_secs_f64())
}

fn deg(p: &Poly) -> String {
    p.degree()
        .map_or("none (the curve 0)".to_string(), |d| commas(d as u64))
}

fn save_qap(
    path: &str,
    q: &Qap,
    b: &Builder,
    p: &Curves,
) -> Result<(), String> {
    let k = &q.clock;
    let [ta, tb, tc] = Qap::totals(&b.r1cs, &b.values);
    let mut out = format!(
        "# Peggy's Sudoku as curves, written by mum {} (chapter 6)\n\
         clock {}\nrows {}\n",
        mum::VERSION,
        k.n.to_dec(),
        q.rows()
    );
    for j in 0..q.rows() {
        out += &format!(
            "{} {} {}\n",
            ta[j].to_hex(),
            tb[j].to_hex(),
            tc[j].to_hex()
        );
    }
    for (name, c) in [("A", &p.a), ("B", &p.b), ("C", &p.c), ("H", &p.h)] {
        out += &format!("{name} {}\n", c.0.len());
        for v in &c.0 {
            out += &v.to_hex();
            out.push('\n');
        }
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{path}: {e}"))?;
    }
    std::fs::write(path, out).map_err(|e| format!("{path}: {e}"))
}

fn qap_sudoku_cmd(o: &Opts) -> Result<(), String> {
    let b = book_sudoku(9)?;
    let r = &b.r1cs;
    let k = &r.clock;
    let rows = r.rows.len() as u64;
    println!(
        "Peggy's Sudoku: {} rows at the hours 1 to {}, on the 254-bit clock",
        commas(rows),
        commas(rows)
    );
    let t = Instant::now();
    let q = Qap::new(r);
    println!(
        "  Z = (x - 1)(x - 2)...(x - {}): degree {}, {}",
        rows,
        deg(&q.z),
        secs(t)
    );
    println!("Peggy's curves (release build, one run each)");
    let t = Instant::now();
    let [a, bb, cc] = q.abc(r, &b.values);
    println!(
        "  A, B, C through the row totals: degree {}, {}, {}; {}",
        deg(&a),
        deg(&bb),
        deg(&cc),
        secs(t)
    );
    let t = Instant::now();
    let top = a.mul(k, &bb).sub(k, &cc);
    println!("  A * B - C: degree {}; {}", deg(&top), secs(t));
    let t = Instant::now();
    let (h, rest) = top.divrem(k, &q.z).expect("Z is not 0");
    println!(
        "  divided by Z: H of degree {}, remainder {}; {}",
        deg(&h),
        rest.text(k),
        secs(t)
    );
    let p = Curves {
        a,
        b: bb,
        c: cc,
        h,
        rest,
    };
    let mut rng = Seeded::new(o.seed);
    let s = poly::random_hour(k, &mut rng);
    println!(
        "Victor picks a random hour s = {} (seed {})",
        dec8(&s),
        o.seed
    );
    let (left, right) = q.sides_at(&p, &s);
    println!("  A(s) * B(s) - C(s) = {}", dec8(&left));
    println!("  H(s) * Z(s)        = {}", dec8(&right));
    println!(
        "  equal, degrees within bounds: {}",
        if q.check_at(&p, &s) {
            "Victor accepts"
        } else {
            "REJECTED"
        }
    );
    let five = [&p.a, &p.b, &p.c, &p.h, &q.z].map(|c| c.eval(k, &s));
    println!("Victor's time on this machine (release build):");
    println!(
        "  the 5 curves at s:        {}",
        time_us(1, || {
            let _ = q.sides_at(&p, &s);
        })
    );
    println!(
        "  the check on 5 numbers:   {}",
        time_us(10_000, || {
            let l = k.sub(&k.mul(&five[0], &five[1]), &five[2]);
            assert_eq!(l, k.mul(&five[3], &five[4]));
        })
    );
    println!(
        "  the 1,701 rows one by one: {}",
        time_us(1, || assert!(r.failing(&b.values).is_empty()))
    );
    if let Some(path) = &o.save {
        save_qap(path, &q, &b, &p)?;
        println!("Saved for the referee: {path}");
    }

    let puzzle = grid_of(PUZZLE, 9)?;
    let stuck = circuit::sudoku(9, &puzzle, &grid_of(STUCK, 9)?);
    let failing = stuck.r1cs.failing(&stuck.values);
    println!(
        "Chapter 1's stuck grid: {} rows fail ({})",
        failing.len(),
        failing
            .iter()
            .map(|f| format!("row {}", commas(*f as u64 + 1)))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let cp = q.curves(&stuck.r1cs, &stuck.values);
    println!(
        "  (A * B - C) / Z leaves a remainder of degree {}",
        deg(&cp.rest)
    );
    let tries = o.trials.unwrap_or(1000);
    let caught = (0..tries)
        .filter(|_| !q.check_at(&cp, &poly::random_hour(k, &mut rng)))
        .count() as u64;
    println!(
        "  Victor's random hours: caught at {} of {}",
        commas(caught),
        commas(tries)
    );
    let at_rows = (1..=rows).filter(|&j| q.check_at(&cp, &n(j))).count();
    println!(
        "  at the row hours she passes {} of {}: the rows that hold",
        commas(at_rows as u64),
        commas(rows)
    );

    println!("The QAP, counted (each hour is 32 bytes)");
    let coeffs = |c: &Poly| c.0.len() as u64;
    println!(
        "  Z: degree {}, {} coefficients, {} bytes (every 9-by-9 puzzle)",
        deg(&q.z),
        commas(coeffs(&q.z)),
        commas(coeffs(&q.z) * 32)
    );
    let [na, nb, nc] = Qap::nonzero_wire_curves(r);
    let total = (na + nb + nc) as u64;
    println!(
        "  the circuit's own curves: {} wires * 3 = {}",
        commas(r.wires() as u64),
        commas(3 * r.wires() as u64),
    );
    println!(
        "    not 0: {} first + {} second + {} third = {}",
        commas(na as u64),
        commas(nb as u64),
        commas(nc as u64),
        commas(total)
    );
    println!(
        "    each {} coefficients: {} * {} * 32 = {} bytes",
        commas(rows),
        commas(total),
        commas(rows),
        commas(total * rows * 32)
    );
    let peggy = coeffs(&p.a) + coeffs(&p.b) + coeffs(&p.c) + coeffs(&p.h);
    println!(
        "  Peggy's A, B, C, H: {} + {} + {} + {} = {} coefficients",
        commas(coeffs(&p.a)),
        commas(coeffs(&p.b)),
        commas(coeffs(&p.c)),
        commas(coeffs(&p.h)),
        commas(peggy),
    );
    println!("    {} * 32 = {} bytes", commas(peggy), commas(peggy * 32));
    println!(
        "  her witness, for comparison: {} * 32 = {} bytes",
        commas(r.wires() as u64),
        commas(r.wires() as u64 * 32)
    );
    if caught != tries || !p.rest.is_zero() {
        return Err("the one-point check misbehaved".into());
    }
    Ok(())
}

fn qap_wall_cmd(o: &Opts) -> Result<(), String> {
    let puzzle = grid_of(PUZZLE, 9)?;
    let stuck = circuit::sudoku(9, &puzzle, &grid_of(STUCK, 9)?);
    let r = &stuck.r1cs;
    let k = &r.clock;
    let q = Qap::new(r);
    let mut rng = Seeded::new(o.seed);
    let s = poly::random_hour(k, &mut rng);
    println!(
        "1. A cheat who knows Victor's hour s = {} in advance",
        dec8(&s)
    );
    println!("  her grid: chapter 1's stuck grid, 2 rows fail");
    let [a, b, c] = q.abc(r, &stuck.values);
    let top = a.mul(k, &b).sub(k, &c);
    let (_, rest) = top.divrem(k, &q.z).expect("Z is not 0");
    println!(
        "  A * B - C divided by Z leaves a remainder of degree {}",
        deg(&rest)
    );
    let at = |p: &Poly| p.eval(k, &s);
    let want = k.sub(&k.mul(&at(&a), &at(&b)), &at(&c));
    let one_number = k.div(&want, &at(&q.z)).expect("Z(s) is not 0");
    println!("  she sends H = (A(s) * B(s) - C(s)) / Z(s), one number:");
    println!("    H = {}, a curve of degree 0", dec8(&one_number));
    let forged = Curves {
        a,
        b,
        c,
        h: Poly::new(vec![one_number]),
        rest: Poly::default(),
    };
    println!(
        "  Victor checks at s: {}",
        if q.check_at(&forged, &s) {
            "accepted"
        } else {
            "rejected"
        }
    );
    let tries = o.trials.unwrap_or(1000);
    let caught = (0..tries)
        .filter(|_| !q.check_at(&forged, &poly::random_hour(k, &mut rng)))
        .count() as u64;
    println!(
        "  at {} other random hours: caught {} times",
        commas(tries),
        commas(caught)
    );

    println!("2. Victor, holding Peggy's curve A, reads her grid off it");
    let b = book_sudoku(9)?;
    let [ta, _, _] = Qap::totals(&b.r1cs, &b.values);
    let a = poly::interpolate(k, &q.hours, &ta);
    println!("  cell i's first range row is row 8i + 1; its first total is");
    println!("  (digit - 1), so the digit is A(8i + 1) + 1:");
    let peggy = grid_of(PEGGY, 9)?;
    let mut right = 0;
    for row in 0..9 {
        let digits: Vec<String> = (0..9)
            .map(|col| {
                let i = (row * 9 + col) as u64;
                let d = k.add(&a.eval(k, &n(8 * i + 1)), &n(1));
                if d == n(peggy[row * 9 + col] as u64) {
                    right += 1;
                }
                d.to_dec()
            })
            .collect();
        println!("    {}", digits.join(" "));
    }
    println!("  {right} of 81 digits equal Peggy's grid");
    Ok(())
}

// ---- Chapter 7: hiding numbers on a curve ---------------------------

fn curve_cmd(args: &[String]) -> Result<(), String> {
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("tiny"), None) => tiny_curve_cmd(),
        (Some("hide"), None) => hide_cmd(),
        (Some("bn254"), None) => bn254_cmd(),
        (Some("vectors"), Some(dir)) => return vectors_cmd(dir),
        (Some("anatomy"), None) => point_anatomy_cmd(),
        _ => {
            return Err("usage: mum curve tiny|hide|bn254|anatomy, \
                        mum curve vectors DIR"
                .to_string());
        }
    }
    Ok(())
}

/// A whole number as an hour on the tiny curve's 7-hour clock.
fn h7(v: i64) -> i64 {
    v.rem_euclid(7)
}

/// "34 -> 6" when the number wraps, "6" when it does not.
fn wrap7(v: i64) -> String {
    if v == h7(v) {
        v.to_string()
    } else {
        format!("{v} -> {}", h7(v))
    }
}

/// A point of the tiny curve, as small numbers.
fn xy7(p: &Point) -> Option<(i64, i64)> {
    match p {
        Point::Infinity => None,
        Point::At(x, y) => Some((x.limbs()[0] as i64, y.limbs()[0] as i64)),
    }
}

fn show7(p: &Point) -> String {
    match xy7(p) {
        None => "O".to_string(),
        Some((x, y)) => format!("({x}, {y})"),
    }
}

/// a / b on the 7-hour clock, every step printed: "= a / b = a * (1/b)".
fn div7(top: i64, bottom: i64) -> (i64, String) {
    let (t, b) = (h7(top), h7(bottom));
    let inv = (1..7).find(|i| b * i % 7 == 1).expect("b is not 0");
    let mut s = format!("{top} / {bottom}");
    if (t, b) != (top, bottom) {
        s += &format!(" = {t} / {b}");
    }
    s += &format!(
        "\n      1/{b} is {inv} ({b} * {inv} = {} -> 1), so m = {t} * {inv} = {}",
        b * inv,
        wrap7(t * inv)
    );
    (h7(t * inv), s)
}

/// P + Q on the tiny curve, the way the chapter works it by hand.
fn tiny_add_by_hand(t: &Curve, p: &Point, q: &Point, name: &str) -> Point {
    let ((x1, y1), (x2, y2)) = (xy7(p).unwrap(), xy7(q).unwrap());
    let (s, line) = if p == q {
        println!(
            "  {name} = {} + {}: the tangent at {}",
            show7(p),
            show7(q),
            show7(p)
        );
        let (s, how) = div7(3 * x1 * x1, 2 * y1);
        (s, format!("3 * {x1}^2 / (2 * {y1}) = {how}"))
    } else {
        println!(
            "  {name} = {} + {}: the line through both",
            show7(p),
            show7(q)
        );
        let (s, how) = div7(y2 - y1, x2 - x1);
        (s, format!("({y2} - {y1}) / ({x2} - {x1}) = {how}"))
    };
    println!("    slope m = {line}");
    let x3 = s * s - x1 - x2;
    println!(
        "    x = m^2 - {x1} - {x2} = {} - {x1} - {x2} = {}",
        s * s,
        wrap7(x3)
    );
    let y3 = s * (x1 - h7(x3)) - y1;
    println!("    y = m * ({x1} - {}) - {y1} = {}", h7(x3), wrap7(y3));
    let r = t.add(p, q);
    assert_eq!(xy7(&r), Some((h7(x3), h7(y3))));
    let (x, y) = (h7(x3), h7(y3));
    println!(
        "    {name} = ({x}, {y}); on the curve: {y}^2 = {} -> {}, \
              {x}^3 + 3 = {} -> {}",
        y * y,
        h7(y * y),
        x * x * x + 3,
        h7(x * x * x + 3)
    );
    r
}

fn tiny_curve_cmd() {
    let t = Curve::tiny();
    println!("The tiny curve: y^2 = x^3 + 3 on the 7-hour clock");
    let sq: Vec<String> = (0..7).map(|y| format!("{:>2}", h7(y * y))).collect();
    println!("  squares   y    0  1  2  3  4  5  6");
    println!("            y^2 {}", sq.join(" "));
    let rhs: Vec<String> = (0..7)
        .map(|x| format!("{:>4}", h7(x * x * x + 3)))
        .collect();
    let ys: Vec<String> = (0..7)
        .map(|x| {
            let r = h7(x * x * x + 3);
            let ys: Vec<String> = (0..7)
                .filter(|y| h7(y * y) == r)
                .map(|y| y.to_string())
                .collect();
            let s = if ys.is_empty() {
                "-".into()
            } else {
                ys.join(",")
            };
            format!("{s:>4}")
        })
        .collect();
    println!(
        "  x          {}",
        (0..7)
            .map(|x| format!("{x:>4}"))
            .collect::<Vec<_>>()
            .join("")
    );
    println!("  x^3 + 3    {}", rhs.join(""));
    println!("  y          {}", ys.join(""));
    let pts = t.points();
    let list: Vec<String> = pts[..pts.len() - 1].iter().map(show7).collect();
    println!("  {} points and O, {} in all:", pts.len() - 1, pts.len());
    println!("    {}", list[..6].join(" "));
    println!("    {}", list[6..].join(" "));

    println!("Adding by hand (G = (1, 2))");
    let g = t.g.clone();
    let g2 = tiny_add_by_hand(&t, &g, &g, "[2]G");
    let g3 = tiny_add_by_hand(&t, &g, &g2, "[3]G");
    tiny_add_by_hand(&t, &g2, &g3, "[2]G + [3]G");

    println!("G's walk: G, [2]G, [3]G, ... adding G at every step");
    let mut at = Point::Infinity;
    let mut row = Vec::new();
    for k in 1..=13u64 {
        at = t.add(&at, &g);
        row.push(format!("[{k}]G {}", show7(&at)));
        if k % 4 == 0 || k == 13 {
            println!("  {}", row.join("  "));
            row.clear();
        }
    }
    println!("  back at O after 13 steps; [13 - k]G is [k]G's mirror image");

    println!("Double-and-add: [11]G, 11 = 1011 in binary (8 + 2 + 1)");
    let mut acc = Point::Infinity;
    let mut k = 0;
    for bit in [1, 0, 1, 1] {
        if k > 0 {
            acc = t.add(&acc, &acc);
            k *= 2;
            print!("  bit {bit}: double -> [{k}]G = {}", show7(&acc));
        } else {
            print!("  bit {bit}: start");
        }
        if bit == 1 {
            acc = t.add(&acc, &g);
            k += 1;
            print!(", add G -> [{k}]G = {}", show7(&acc));
        }
        println!();
    }
    println!("  3 doublings and 2 additions, against 10 additions one by one");

    let target = Point::xy(3, 4);
    let steps = t.steps_to(&target).expect("(3, 4) is on G's walk");
    println!("Going back: which k gives [k]G = (3, 4)?");
    println!("  walk G, [2]G, [3]G, ...: met after {steps} steps, k = {steps}");
}

/// A BN254 point, both numbers cut to 8 digits.
fn show_big(p: &Point) -> String {
    match p {
        Point::Infinity => "O".to_string(),
        Point::At(x, y) => format!("({}, {})", dec8(x), dec8(y)),
    }
}

fn n64(v: u64) -> Big {
    Big::from_u64(v)
}

/// Which [k]G a tiny point is, by walking (fine on 13 points).
fn k_of(t: &Curve, p: &Point) -> u64 {
    t.steps_to(p).expect("on G's walk")
}

fn hide_cmd() {
    let t = Curve::tiny();
    let h = |k: u64| t.hide(&n64(k));
    let named = |p: &Point| format!("{} = [{}]G", show7(p), k_of(&t, p));
    println!("Hidden numbers on the tiny curve: k becomes [k]G");
    println!("  (G's walk has 13 steps, so k counts on the 13-hour clock)");
    println!(
        "  hide 2: [2]G = {}    hide 3: [3]G = {}",
        show7(&h(2)),
        show7(&h(3))
    );
    println!(
        "  [2]G + [3]G = {}: the hidden 2 + 3",
        named(&t.add(&h(2), &h(3)))
    );
    println!(
        "  [8]G + [9]G = {}: 8 + 9 = 17 -> 4 on the 13-hour clock",
        named(&t.add(&h(8), &h(9)))
    );
    println!(
        "  4 * [3]G = {}: a public 4 times a hidden 3",
        named(&t.mul(&n64(4), &h(3)))
    );

    println!("Peggy hides her curve A(x) = 3x^2 + 2x + 5");
    let (c0, c1, c2) = (h(5), h(2), h(3));
    println!(
        "  hidden coefficients: [5]G = {}, [2]G = {}, [3]G = {}",
        show7(&c0),
        show7(&c1),
        show7(&c2)
    );
    println!("  anyone, at the public hour 4: [5]G + 4 * [2]G + 16 * [3]G");
    let a = t.mul(&n64(4), &c1);
    let b = t.mul(&n64(16), &c2);
    println!("    4 * [2]G = {}   16 * [3]G = {}", named(&a), named(&b));
    let v = t.add(&t.add(&c0, &a), &b);
    println!("    sum: {}   (5 + 8 + 9 = 22 -> 9)", named(&v));
    println!(
        "  Peggy's own A(4) = 3 * 16 + 2 * 4 + 5 = 61 -> 9: [9]G = {}",
        show7(&h(9))
    );
    println!("Victor hides the hour 4 instead: [1]G, [4]G, [16]G");
    let (s0, s1, s2) = (h(1), h(4), h(16));
    println!("  = {}, {}, {}", show7(&s0), show7(&s1), show7(&s2));
    let w = t.add(
        &t.add(&t.mul(&n64(5), &s0), &t.mul(&n64(2), &s1)),
        &t.mul(&n64(3), &s2),
    );
    println!("  Peggy: 5 * [1]G + 2 * [4]G + 3 * [16]G = {}", named(&w));
    println!(
        "The wall: Victor holds [2]G and [3]G and wants [6]G = {}",
        show7(&h(6))
    );
    println!("  add them:              {}", named(&t.add(&h(2), &h(3))));
    let ((x1, y1), (x2, y2)) = (xy7(&h(2)).unwrap(), xy7(&h(3)).unwrap());
    let (x, y) = (h7(x1 * x2), h7(y1 * y2));
    let prod = Point::xy(x as u64, y as u64);
    println!(
        "  multiply x by x, y by y: ({x1} * {x2}, {y1} * {y2}) = ({x}, {y}); \
              on the curve: {}",
        t.on_curve(&prod)
    );
    println!(
        "  2 * [3]G = {}, but that needs the 2 itself",
        named(&t.mul(&n64(2), &h(3)))
    );
    println!(
        "  the 2, found by walking: [2]G is met after {} steps",
        k_of(&t, &h(2))
    );

    let c = Curve::bn254();
    let r = &c.r;
    let k = Clock::new(r.clone());
    println!("At real size: BN254 (k counts on the 254-bit clock of r hours)");
    let (c0, c1, c2) = (c.hide(&n64(5)), c.hide(&n64(2)), c.hide(&n64(3)));
    println!("  Peggy's hidden 5, 2, 3:");
    for (name, p) in [("[5]G", &c0), ("[2]G", &c1), ("[3]G", &c2)] {
        println!("    {name} = {}", show_big(p));
    }
    let v = c.add(&c.add(&c0, &c.mul(&n64(4), &c1)), &c.mul(&n64(16), &c2));
    println!("  at the public hour 4: {}", show_big(&v));
    println!(
        "  [61]G               = {}: the same point, A(4) = 61",
        show_big(&c.hide(&n64(61)))
    );
    let mut seeded = Seeded::new(SEED);
    let s = k.hour(&Big::from_limbs(
        (0..4).map(|_| seeded.next_u64()).collect(),
    ));
    println!("  Victor's secret hour s = {} (seed {SEED})", dec8(&s));
    let pw = [c.hide(&n64(1)), c.hide(&s), c.hide(&k.mul(&s, &s))];
    println!("  he publishes [1]G, [s]G, [s^2]G:");
    for (name, p) in ["[1]G", "[s]G", "[s^2]G"].iter().zip(&pw) {
        println!("    {name:<7} {}", show_big(p));
    }
    let peggy = c.add(
        &c.add(&c.mul(&n64(5), &pw[0]), &c.mul(&n64(2), &pw[1])),
        &c.mul(&n64(3), &pw[2]),
    );
    let ps = k.add(
        &k.add(&k.mul(&n64(3), &k.mul(&s, &s)), &k.mul(&n64(2), &s)),
        &n64(5),
    );
    println!("  Peggy, without s: 5 * [1]G + 2 * [s]G + 3 * [s^2]G");
    println!("    = {}", show_big(&peggy));
    println!("  [A(s)]G, made by someone who knows s:");
    println!(
        "    = {} {}",
        show_big(&c.hide(&ps)),
        if c.hide(&ps) == peggy {
            "equal"
        } else {
            "DIFFERENT"
        }
    );
    let (two, three) = (&c1, &c2);
    let six = c.hide(&n64(6));
    println!(
        "  the wall again: [2]G + [3]G = [5]G: {}",
        c.add(two, three) == c0
    );
    if let (Point::At(x1, y1), Point::At(x2, y2)) = (two, three) {
        let pc = &c.clock;
        let prod = Point::At(pc.mul(x1, x2), pc.mul(y1, y2));
        println!(
            "    x times x, y times y: on the curve: {}, [6]G: {}",
            c.on_curve(&prod),
            prod == six
        );
    }
}

/// Median, min and max of timings given in microseconds, in ms.
fn spread_ms(us: Vec<f64>) -> String {
    let mut ms: Vec<f64> = us.iter().map(|u| u / 1000.0).collect();
    ms.sort_by(f64::total_cmp);
    format!(
        "{:.2} ms (min {:.2}, max {:.2}, {} runs)",
        ms[ms.len() / 2],
        ms[0],
        ms[ms.len() - 1],
        ms.len()
    )
}

/// 7.2e64 as "7 * 10^64".
fn power_of_ten(v: f64) -> String {
    let e = v.log10().floor();
    format!("{:.0} * 10^{e:.0}", v / 10f64.powf(e))
}

fn median(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn bn254_cmd() {
    let c = Curve::bn254();
    let (p, r) = (&c.clock.n, &c.r);
    println!("BN254's points: y^2 = x^3 + 3 on a clock of p hours");
    println!("  p ({} bits):", p.bits());
    println!("  {}", p.to_dec());
    println!(
        "  G = (1, 2): 2^2 = 4 = 1^3 + 3, on the curve: {}",
        c.on_curve(&c.g)
    );
    println!(
        "  r ({} bits), the number of points, chapter 4's clock:",
        r.bits()
    );
    println!("  {}", r.to_dec());
    println!("  p - r = {}", p.sub(r).expect("p > r").to_dec());
    println!(
        "  [r]G = {}: G's walk is back at O after r steps",
        show_big(&c.hide(r))
    );
    let minus = c.hide(&r.sub(&n64(1)).expect("r > 1"));
    println!(
        "  [r - 1]G = {}, G's mirror image: {}",
        show_big(&minus),
        minus == c.neg(&c.g)
    );
    println!("  [2]G = {}", show_big(&c.hide(&n64(2))));

    let mut seeded = Seeded::new(SEED);
    let k = Clock::new(r.clone()).hour(&Big::from_limbs(
        (0..4).map(|_| seeded.next_u64()).collect(),
    ));
    let ones = (0..k.bits()).filter(|&i| k.bit(i)).count();
    println!(
        "Time on this machine (release build), k = {} (seed {SEED})",
        dec8(&k)
    );
    println!(
        "  k has {} bits, {ones} of them 1: {} doublings and {ones} \
              additions",
        k.bits(),
        k.bits()
    );
    let g2 = c.hide(&n64(2));
    let mut adds = Vec::new();
    for _ in 0..11 {
        let t = Instant::now();
        for _ in 0..200 {
            std::hint::black_box(c.add(&g2, &c.g));
        }
        adds.push(t.elapsed().as_secs_f64() * 1e6 / 200.0);
    }
    let add_us = median(&adds);
    let add_s = spread_us(adds);
    println!("  one addition, P + Q:     {add_s}");
    let mut muls = Vec::new();
    let mut want = Point::Infinity;
    for _ in 0..11 {
        let t = Instant::now();
        want = c.mul(&k, &c.g);
        muls.push(t.elapsed().as_secs_f64() * 1e6);
    }
    let mul_s = spread_ms(muls);
    println!("  [k]G, double-and-add:    {mul_s}");
    let mut fast = Vec::new();
    for _ in 0..11 {
        let t = Instant::now();
        let got = c.mul_fast(&k, &c.g);
        fast.push(t.elapsed().as_secs_f64() * 1e6);
        assert_eq!(got, want);
    }
    let fast_s = spread_ms(fast);
    println!("  [k]G, divisions put off: {fast_s} (same point)");
    let per_s = 1e6 / add_us;
    let year = 365.25 * 24.0 * 3600.0;
    let r_f = r.bits() as f64;
    println!("Going back, by walking G, [2]G, [3]G, ... ({per_s:.0} steps/s)");
    println!(
        "  half of r, about 2^{:.0} steps: {} years",
        r_f - 1.0,
        power_of_ten(2f64.powf(r_f - 1.0) / per_s / year)
    );
    println!(
        "  the best known way for a curve in general, about 2^127 \
              steps:"
    );
    println!("    {} years", power_of_ten(2f64.powi(127) / per_s / year));
}

fn vectors_cmd(dir: &str) -> Result<(), String> {
    use mum::eip196::{ecadd, ecmul, read_vectors};
    let read = |f: &str| {
        let path = format!("{dir}/{f}");
        let text = std::fs::read_to_string(&path).map_err(|e| {
            format!("{path}: {e} (run `sh lab/setup.sh vectors` once)")
        })?;
        read_vectors(&text).map_err(|e| format!("{path}: {e}"))
    };
    println!(
        "The published test values (the EIP-196 set, go-ethereum's \
              files)"
    );
    let c = Curve::bn254();
    type Op = fn(&[u8]) -> Result<[u8; 64], String>;
    let ops: [(&str, Op, usize, &str); 2] = [
        ("bn256Add.json", ecadd, 128, "additions"),
        ("bn256ScalarMul.json", ecmul, 96, "multiplications"),
    ];
    for (file, op, len, name) in ops {
        let cases = read(file)?;
        let mut same = 0;
        let (mut short, mut long, mut zero) = (0, 0, 0);
        for v in &cases {
            short += (v.input.len() < len) as usize;
            long += (v.input.len() > len) as usize;
            let got = op(&v.input);
            let ok = matches!(&got, Ok(b) if b[..] == v.expected[..]);
            same += ok as usize;
            if v.expected.iter().all(|&b| b == 0) {
                zero += 1;
            }
            if !ok {
                println!("  {file} {}: DIFFERENT {got:?}", v.name);
            }
        }
        println!(
            "  {file}: {} cases, {name} equal: {same} of {}",
            cases.len(),
            cases.len()
        );
        println!(
            "    inputs shorter than {len} bytes: {short}, longer: \
                  {long}; answers that are O: {zero}"
        );
        let bad = cases
            .iter()
            .filter(|v| {
                let mut b = v.input.clone();
                b.resize(len, 0);
                (0..len / 64).take(if len == 96 { 1 } else { 2 }).any(|i| {
                    let pt: [u8; 64] =
                        b[64 * i..64 * i + 64].try_into().unwrap();
                    c.decode(&pt).is_err()
                })
            })
            .count();
        println!("    inputs with a point that is not on the curve: {bad}");
    }
    println!("Inputs that must be refused (EIP-196), made here:");
    let g = c.encode(&c.g);
    let mut off = g;
    off[63] = 3; // (1, 3): 3^2 = 9 is not 1^3 + 3 = 4
    let mut big = g;
    let p1 = c.clock.n.add(&n64(1)).to_be_bytes(32).expect("p + 1 fits");
    big[..32].copy_from_slice(&p1); // (p + 1, 2): the hour 1, written wrong
    let mut k2 = [0u8; 32];
    k2[31] = 2;
    let cases: [(&str, Vec<u8>, bool); 4] = [
        ("G + G (a valid one, for comparison)", [g, g].concat(), true),
        ("(1, 3) + G", [off, g].concat(), true),
        ("(p + 1, 2) + G", [big, g].concat(), true),
        ("2 * (1, 3)", [&off[..], &k2[..]].concat(), false),
    ];
    for (what, input, is_add) in cases {
        let got = if is_add { ecadd(&input) } else { ecmul(&input) };
        match got {
            Ok(b) => println!("  {what:<36} accepted: {}...", &hex(&b)[..16]),
            Err(e) => println!("  {what:<36} refused: {e}"),
        }
    }
    Ok(())
}

fn point_anatomy_cmd() {
    let c = Curve::bn254();
    let five = c.hide(&n64(5));
    let bytes = c.encode(&five);
    println!("The number 5, and the number 5 hidden as [5]G");
    println!(
        "  5 as 32 bytes:  {}",
        hex(&n64(5).to_be_bytes(32).unwrap())
    );
    println!("  [5]G, 64 bytes:");
    println!("    x  bytes  0-31  {}", hex(&bytes[..32]));
    println!("    y  bytes 32-63  {}", hex(&bytes[32..]));
    for k in [6u64, 0] {
        let b = c.encode(&c.hide(&n64(k)));
        println!(
            "  [{k}]G: x starts {}..., y starts {}...",
            hex(&b[..8]),
            hex(&b[32..40])
        );
    }
    let same: usize = c
        .encode(&c.hide(&n64(6)))
        .iter()
        .zip(&bytes)
        .map(|(a, b)| (a ^ b).count_ones() as usize)
        .sum();
    println!("  [5]G and [6]G differ in {same} of 512 bits");
    println!("Change one part, and decoding says:");
    let mut tries: Vec<(String, [u8; 64])> = Vec::new();
    tries.push(("nothing changed".into(), bytes));
    let mut b = bytes;
    b[63] ^= 1;
    tries.push(("the last bit of y".into(), b));
    let mut b = bytes;
    b[0] ^= 0x80;
    tries.push(("the top bit of x".into(), b));
    if let Point::At(x, y) = &five {
        let my = c.clock.sub(&Big::zero(), y);
        let mut b = [0u8; 64];
        b[..32].copy_from_slice(&x.to_be_bytes(32).unwrap());
        b[32..].copy_from_slice(&my.to_be_bytes(32).unwrap());
        tries.push(("y replaced by p - y".into(), b));
    }
    tries.push(("all 64 bytes zero".into(), [0u8; 64]));
    for (what, b) in tries {
        let said = match c.decode(&b) {
            Err(e) => format!("refused: {e}"),
            Ok(p) if p == five => "[5]G".to_string(),
            Ok(Point::Infinity) => "O, the hidden 0".to_string(),
            Ok(p) if p == c.hide(&c.r.sub(&n64(5)).unwrap()) => {
                "[r - 5]G, the hidden -5".to_string()
            }
            Ok(p) => format!("another point {}", show_big(&p)),
        };
        println!("  {what:<22} {said}");
    }
}

// ---- Chapter 8: the toy pairing ----

fn pairing_cmd(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("tiny") => {
            let (mut p, mut a, mut b) = (11, None, None);
            let mut it = args[1..].iter();
            while let Some(flag) = it.next() {
                let v: u64 = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or(format!("{flag} needs a number"))?;
                match flag.as_str() {
                    "--p" => p = v,
                    "--a" => a = Some(v),
                    "--b" => b = Some(v),
                    _ => return Err(format!("unknown option {flag}")),
                }
            }
            let t = toy_curve(p)?;
            tiny_pairing_cmd(&t);
            match (a, b) {
                (Some(a), Some(b)) => play_cmd(&t, a, b),
                (None, None) => {}
                _ => return Err("--a and --b go together".into()),
            }
            Ok(())
        }
        Some("check") if args.len() == 1 => {
            hidden_product_cmd();
            Ok(())
        }
        Some("all") if args.len() == 1 => all_pairings_cmd(),
        Some("table") if args.len() == 2 => {
            let t = toy_curve(args[1].parse().map_err(|_| "a prime p")?)?;
            for a in 0..t.r {
                for b in 0..t.r {
                    let e = t.pairing(t.hide(a), t.hide(b));
                    println!("{} {a} {b} {} {}", t.p, e.a, e.b);
                }
            }
            Ok(())
        }
        Some("anatomy") if args.len() == 1 => {
            pairing_anatomy_cmd();
            Ok(())
        }
        Some("wall") if args.len() == 1 => {
            pairing_wall_cmd();
            Ok(())
        }
        _ => Err("usage: mum pairing tiny [--p P] [--a A --b B], \
                  mum pairing check|all|anatomy|wall, \
                  mum pairing table P (P = 11, 23, 59 or 67)"
            .to_string()),
    }
}

fn toy_curve(p: u64) -> Result<Toy, String> {
    Toy::new(p).ok_or(format!("p = {p}: the toy curves are 11, 23, 59, 67"))
}

/// "71 -> 5" when a whole number wraps on the p-hour clock, "5" if not.
fn wrap_p(v: i64, p: u64) -> String {
    let h = v.rem_euclid(p as i64);
    if v == h {
        v.to_string()
    } else {
        format!("{v} -> {h}")
    }
}

fn xy(q: Pt) -> (i64, i64) {
    match q {
        Pt::At(x, y) => (x as i64, y as i64),
        Pt::O => panic!("O has no numbers"),
    }
}

/// The toy curve's squares, its x^3 + x, and its points.
fn toy_points_cmd(t: &Toy) {
    let p = t.p;
    println!("The toy curve: y^2 = x^3 + x on the {p}-hour clock");
    let pts = t.points();
    if p <= 11 {
        let row = |f: &dyn Fn(u64) -> u64| -> String {
            (0..p).map(|v| format!("{:>3}", f(v))).collect()
        };
        println!("  y      {}", row(&|v| v));
        println!("  y^2    {}", row(&|v| v * v % p));
        println!("  x      {}", row(&|v| v));
        println!("  x^3+x  {}", row(&|v| t.rhs(v)));
        println!("  {} points and O, {} in all:", pts.len() - 1, pts.len());
        let names: Vec<String> = pts[..pts.len() - 1]
            .iter()
            .map(|&q| toy::show_pt(q))
            .collect();
        for line in names.chunks(6) {
            println!("    {}", line.join(" "));
        }
    } else {
        println!("  {} points and O, {} in all", pts.len() - 1, pts.len());
    }
}

/// [2]P worked the way the chapter does it by hand.
fn toy_double_by_hand(t: &Toy) {
    let p = t.p;
    let (x, y) = xy(t.base);
    println!("  [2]P = P + P: the tangent at {}", toy::show_pt(t.base));
    let top = 3 * x * x + 1;
    let (th, bh) = (top.rem_euclid(p as i64), (2 * y).rem_euclid(p as i64));
    let inv = toy::inv_hour(bh as u64, p).unwrap() as i64;
    let m = (th * inv).rem_euclid(p as i64);
    println!(
        "    slope m = (3 * {x}^2 + 1) / (2 * {y}) = {top} / {} = {th} / {bh}",
        2 * y
    );
    println!(
        "      1/{bh} is {inv} ({bh} * {inv} = {} -> 1), so m = {th} * {inv} \
         = {}",
        bh * inv,
        wrap_p(th * inv, p)
    );
    assert_eq!(t.slope(t.base, t.base), Some(m as u64));
    let x3 = m * m - 2 * x;
    let h3 = x3.rem_euclid(p as i64);
    println!(
        "    x = m^2 - {x} - {x} = {} - {x} - {x} = {}",
        m * m,
        wrap_p(x3, p)
    );
    let y3 = m * (x - h3) - y;
    println!("    y = m * ({x} - {h3}) - {y} = {}", wrap_p(y3, p));
    let two = t.hide(2);
    assert_eq!(xy(two), (h3, y3.rem_euclid(p as i64)));
    let mirror = if two == t.neg(t.base) {
        ", P's mirror image"
    } else {
        ""
    };
    println!("    [2]P = {}{mirror}", toy::show_pt(two));
}

fn tiny_pairing_cmd(t: &Toy) {
    let p = t.p;
    toy_points_cmd(t);
    println!("P = {} and its walk", toy::show_pt(t.base));
    if p == 11 {
        toy_double_by_hand(t);
        println!(
            "  [3]P = {} + {}: an upright line, so O",
            toy::show_pt(t.base),
            toy::show_pt(t.hide(2))
        );
    }
    let walk: Vec<String> = (1..=t.r)
        .map(|k| format!("[{k}]P {}", toy::show_pt(t.hide(k))))
        .collect();
    println!("  {}: r = {} steps", walk.join(", "), t.r);
    let g = t.pairing(t.base, t.base);
    let fp = t.final_power();
    if p == 11 {
        pairing_by_hand(t);
    } else {
        println!(
            "e(P, P) = {} (the final power: ({p} * {p} - 1) / {} = {fp})",
            toy::show(g),
            t.r
        );
    }
    let hand: Vec<String> = (0..=t.r)
        .map(|k| format!("k = {k}: {}", toy::show(g.pow(k, p))))
        .collect();
    println!("The hand: e(P, P)^k, k counted on the {}-hour clock", t.r);
    for line in hand.chunks(4) {
        println!("  {}", line.join("   "));
    }
    pairing_table(t);
}

fn pairing_by_hand(t: &Toy) {
    let p = t.p;
    let (x, y) = xy(t.base);
    let ((sx, _), (_, sy)) = {
        let s = t.twin(t.base).unwrap();
        ((s.0.a, s.0.b), (s.1.a, s.1.b))
    };
    println!("e(P, P) by hand");
    println!("  1. P's twin: (-{x}, {y}i) = ({sx}, {sy}i)");
    let ysq = -(sy as i64 * sy as i64);
    let rhs = sx as i64 * sx as i64 * sx as i64 + sx as i64;
    println!(
        "     on the curve: ({sy}i)^2 = {} * (i * i) = {} -> {}; \
         {sx}^3 + {sx} = {}",
        sy * sy,
        ysq,
        ysq.rem_euclid(p as i64),
        wrap_p(rhs, p)
    );
    let m = t.slope(t.base, t.base).unwrap() as i64;
    let plain = -y - m * (sx as i64 - x);
    let s = t.twin(t.base).unwrap();
    let f = t.lines(t.base, s);
    println!("  2. the tangent at P (slope {m}), measured at the twin:");
    println!(
        "     y - {y} - {m} * (x - {x}) = {sy}i - {y} - {m} * ({sx} - {x}) \
         = {plain} + {sy}i -> {}",
        toy::show(f)
    );
    let fp = t.final_power();
    println!(
        "  3. the final power, ({p} * {p} - 1) / {} = {fp}, by squaring:",
        t.r
    );
    let base = toy::show(f);
    let mut sq = f;
    let mut k = 1;
    while k * 2 <= fp {
        sq = sq.mul(sq, p);
        k *= 2;
        println!("     ({base})^{k:<3}= {}", toy::show(sq));
    }
    let g = f.pow(fp, p);
    println!(
        "     ({base})^{fp:<3}= ({base})^32 * ({base})^8 = (5 + 8i) * (5 + 8i) \
         = {}",
        toy::show(g)
    );
    assert_eq!(fp, 40);
    assert_eq!(f.pow(32, p).mul(f.pow(8, p), p), g);
    assert_eq!(g, t.pairing(t.base, t.base));
    println!("  e(P, P) = {}", toy::show(g));
}

/// Every pair e([a]P, [b]P), a and b from 1 to r - 1, against
/// e(P, P)^(a * b); the whole table when it fits on a page.
fn pairing_table(t: &Toy) {
    let (p, r) = (t.p, t.r);
    let g = t.pairing(t.base, t.base);
    println!("Every pair: e([a]P, [b]P) against e(P, P)^(a * b)");
    if r <= 5 {
        let head: String = (1..r)
            .map(|b| format!("{:<10}", format!("[{b}]P")))
            .collect();
        println!("          {head}");
    }
    let mut equal = 0;
    for a in 1..r {
        let mut row = String::new();
        for b in 1..r {
            let e = t.pairing(t.hide(a), t.hide(b));
            if e == g.pow(a * b, p) {
                equal += 1;
            }
            row += &format!("{:<10}", toy::show(e));
        }
        if r <= 5 {
            println!("  {:<8}{row}", format!("[{a}]P"));
        }
    }
    println!(
        "  {equal} of {} pairs equal e(P, P)^(a * b) (a * b counted on the \
         {r}-hour clock)",
        (r - 1) * (r - 1)
    );
}

/// One play: e([a]P, [b]P) and e(P, P)^(a * b).
fn play_cmd(t: &Toy, a: u64, b: u64) {
    let (p, r) = (t.p, t.r);
    let g = t.pairing(t.base, t.base);
    println!(
        "Play: a = {a}, b = {b} (steps count on the {r}-hour clock{})",
        if a >= r || b >= r {
            ", so they wrap"
        } else {
            ""
        }
    );
    let (pa, pb) = (t.hide(a), t.hide(b));
    println!(
        "  [{a}]P = {}   [{b}]P = {}",
        toy::show_pt(pa),
        toy::show_pt(pb)
    );
    let e = t.pairing(pa, pb);
    println!("  e([{a}]P, [{b}]P) = {}", toy::show(e));
    let ab = a * b;
    let k = ab % r;
    let how = if ab == k {
        format!("{ab}")
    } else {
        format!("{ab} -> {k}")
    };
    let gk = g.pow(k, p);
    println!(
        "  a * b = {how}; e(P, P)^{k} = {}   {}",
        toy::show(gk),
        if gk == e { "equal" } else { "DIFFERENT" }
    );
}

/// Victor's check for a hidden product: e(pa, pb) = e(pc, P)?
fn product_holds(t: &Toy, pa: Pt, pb: Pt, pc: Pt) -> bool {
    t.pairing(pa, pb) == t.pairing(pc, t.base)
}

/// Peggy's curve worked out at Victor's hidden hour (chapter 7): her
/// coefficients times his hidden powers [1]P, [s]P, [s^2]P, added.
fn hidden_eval(t: &Toy, coeffs: &[u64], powers: &[Pt]) -> Pt {
    coeffs
        .iter()
        .zip(powers)
        .fold(Pt::O, |acc, (&c, &q)| t.add(acc, t.mul(c, q)))
}

fn hidden_product_cmd() {
    let t = Toy::new(67).expect("the 67-hour toy curve");
    let g = t.pairing(t.base, t.base);
    let name = |q: Pt| -> String {
        format!("{} = [{}]P", toy::show_pt(q), t.steps_to(q).unwrap())
    };
    println!("Multiplying in the dark: y^2 = x^3 + x on the 67-hour clock");
    println!(
        "  P = {}; its walk has {} steps, so hidden numbers count on the \
         17-hour clock",
        toy::show_pt(t.base),
        t.r
    );
    println!("  e(P, P) = {}", toy::show(g));
    let (a, b, c) = (3, 5, 15);
    println!("Peggy claims a * b = c; she keeps a = {a}, b = {b}, c = {c}");
    let (pa, pb, pc) = (t.hide(a), t.hide(b), t.hide(c));
    println!(
        "  she sends [a]P = {}, [b]P = {}, [c]P = {}",
        toy::show_pt(pa),
        toy::show_pt(pb),
        toy::show_pt(pc)
    );
    let left = t.pairing(pa, pb);
    let right = t.pairing(pc, t.base);
    println!("  Victor: e([a]P, [b]P) = {}", toy::show(left));
    println!(
        "          e([c]P, P)    = {}   {}",
        toy::show(right),
        if product_holds(&t, pa, pb, pc) {
            "equal: accepted"
        } else {
            "DIFFERENT"
        }
    );
    let cheat = 14;
    let pc = t.hide(cheat);
    println!(
        "A cheat claims 3 * 5 = {cheat}: she sends [{cheat}]P = {}",
        { toy::show_pt(pc) }
    );
    println!(
        "  Victor: e([a]P, [b]P) = {}, e([c]P, P) = {}   {}",
        toy::show(left),
        toy::show(t.pairing(pc, t.base)),
        if product_holds(&t, pa, pb, pc) {
            "ACCEPTED"
        } else {
            "different: caught"
        }
    );
    // Chapter 6's cubic, x^3 + x + 5 = 35 on the 17-hour clock, at s = 5.
    let s = 5;
    let powers = [t.hide(1), t.hide(s), t.hide(s * s)];
    println!("Chapter 6's check at s = {s}, in the dark");
    println!(
        "  Victor publishes [1]P, [s]P, [s^2]P = {}, {}, {}",
        toy::show_pt(powers[0]),
        toy::show_pt(powers[1]),
        name(powers[2])
    );
    let peggy: [(&str, [u64; 3]); 4] = [
        ("A = 10x^2 + 10x", [0, 10, 10]),
        ("B = 16x^2 + 3x + 1", [1, 3, 16]),
        ("C = 12x^2 + 16x + 15", [15, 16, 12]),
        ("H = 7x + 11", [11, 7, 0]),
    ];
    let cheat: [(&str, [u64; 3]); 4] = [
        ("A = 14x^2 + 4x + 3", [3, 4, 14]),
        ("B = 7x^2 + 13x + 1", [1, 13, 7]),
        ("C = 4x^2 + 2x + 10", [10, 2, 4]),
        ("H = 13x + 16", [16, 13, 0]),
    ];
    let z = (s - 1) * (s - 2) * (s - 3) % t.r;
    for (who, curves) in [("Peggy, x = 3", peggy), ("The cheat, x = 4", cheat)]
    {
        println!("  {who}: her curves at the hidden hour (chapter 7)");
        let hid: Vec<Pt> = curves
            .iter()
            .map(|(what, co)| {
                let q = hidden_eval(&t, co, &powers);
                println!("    {what:<22} -> {}", name(q));
                q
            })
            .collect();
        let right = t.add(hid[2], t.mul(z, hid[3]));
        println!(
            "    Victor: Z(5) = 4 * 3 * 2 = 24 -> {z}; [C]P + {z} * [H]P = {}",
            name(right)
        );
        let (l, rr) = (t.pairing(hid[0], hid[1]), t.pairing(right, t.base));
        println!(
            "    e([A]P, [B]P) = {}, e([C + {z}H]P, P) = {}   {}",
            toy::show(l),
            toy::show(rr),
            if l == rr {
                "equal: accepted"
            } else {
                "different: caught"
            }
        );
    }
}

/// The four toy curves, checked on every pair, and against the research's
/// values (research/facts.md, section 4).
fn all_pairings_cmd() -> Result<(), String> {
    let research = [
        (11, "5+3i", "5+8i"),
        (23, "11+15i", "11+8i"),
        (59, "42+19i", "46+3i"),
        (67, "", ""),
    ];
    println!("The four toy curves, every pair (a and b from 0 to r - 1)");
    println!(
        "   p  points   r  P          e(P, P)    e(P, [2]P)  research  \
         e([a]P, [b]P) = e(P, P)^(a*b)"
    );
    let mut all_ok = true;
    for (p, want1, want2) in research {
        let t = toy_curve(p)?;
        let g = t.pairing(t.base, t.base);
        let g2 = t.pairing(t.base, t.hide(2));
        let flat = |x: Two| toy::show(x).replace(' ', "");
        let verdict = if want1.is_empty() {
            "(new)".to_string()
        } else if flat(g) == want1 && flat(g2) == want2 {
            "equal".to_string()
        } else {
            all_ok = false;
            "DIFFERENT".to_string()
        };
        let mut good = 0;
        for a in 0..t.r {
            for b in 0..t.r {
                if t.pairing(t.hide(a), t.hide(b)) == g.pow(a * b, p) {
                    good += 1;
                }
            }
        }
        all_ok &= good == t.r * t.r && g != Two::ONE;
        println!(
            "  {p:>2}  {:>6}  {:>2}  {:<9}  {:<9}  {:<10}  {verdict:<8}  \
             {good} of {}",
            t.points().len(),
            t.r,
            toy::show_pt(t.base),
            toy::show(g),
            toy::show(g2),
            t.r * t.r
        );
    }
    if !all_ok {
        return Err("a toy pairing disagrees".into());
    }
    println!(
        "  e(P, P) is not 1 on any of them, and e(P, P)^r = 1 on all four"
    );
    Ok(())
}

fn pairing_anatomy_cmd() {
    let t = Toy::new(11).expect("the 11-hour toy curve");
    let p = t.p;
    let g = t.pairing(t.base, t.base);
    println!(
        "A pairing value: e(P, P) = {} on the 11-hour clock",
        toy::show(g)
    );
    println!(
        "  plain part {}, i part {}: two hours below 11, 4 bits each",
        g.a, g.b
    );
    let hand: Vec<String> = (0..t.r).map(|k| toy::show(g.pow(k, p))).collect();
    println!(
        "  the {} values a pairing can give here: {}",
        t.r,
        hand.join(", ")
    );
    println!("Change one part, and its cube is no longer 1:");
    let tries = [
        ("nothing changed", g),
        ("the i part, 3 -> 4", Two::new(g.a, g.b + 1, p)),
        ("the plain part, 5 -> 6", Two::new(g.a + 1, g.b, p)),
        ("the two parts swapped", Two::new(g.b, g.a, p)),
    ];
    for (what, x) in tries {
        let cube = x.pow(t.r, p);
        let said = if cube == Two::ONE {
            "a value of the hand"
        } else {
            "not a value of any pairing here"
        };
        println!(
            "  {what:<24} {:<8} cubed: {:<8} {said}",
            toy::show(x),
            toy::show(cube)
        );
    }
    let t67 = Toy::new(67).expect("the 67-hour toy curve");
    let g67 = t67.pairing(t67.base, t67.base);
    println!(
        "On the 67-hour clock: e(P, P) = {}, 7 bits a part; {} values, \
         each to the power 17 is 1: {}",
        toy::show(g67),
        t67.r,
        (0..t67.r).all(|k| g67.pow(k, 67).pow(17, 67) == Two::ONE)
    );
    println!(
        "At real size (BN254): 12 numbers below a 254-bit p, 12 * 32 = 384 bytes"
    );
}

fn pairing_wall_cmd() {
    let t = Toy::new(11).expect("the 11-hour toy curve");
    println!("Walking back on the 11-hour toy curve: P's walk has 3 steps");
    let hidden = t.hide(2);
    print!("  Peggy's hidden number: {}; walk", toy::show_pt(hidden));
    for k in 0..t.r {
        print!(" [{k}]P {}", toy::show_pt(t.hide(k)));
        if t.hide(k) == hidden {
            println!(": met after {k} steps, the number is {k}");
            break;
        }
    }
    let t = Toy::new(67).expect("the 67-hour toy curve");
    println!(
        "On the 67-hour toy curve: section 8.6's points, 17 steps at most"
    );
    for k in [3, 5, 15] {
        let q = t.hide(k);
        println!(
            "  {:<9} met after {} steps",
            toy::show_pt(q),
            t.steps_to(q).unwrap()
        );
    }
    let g = t.pairing(t.base, t.base);
    let e = t.pairing(t.hide(15), t.base);
    let turns = (0..t.r).find(|&k| g.pow(k, t.p) == e).unwrap();
    println!(
        "  the hand gives it away too: e([c]P, P) = {}; turn e(P, P) until \
         it matches: {turns} turns",
        toy::show(e)
    );
    let r = Curve::bn254().r;
    println!(
        "At real size: BN254's walk has r steps, r = {}... ({} bits),",
        &r.to_dec()[..8],
        r.bits()
    );
    println!(
        "  and its hand lives on numbers of 12 parts, each below a 254-bit p"
    );
}

// ---- Chapter 9: the real pairing ------------------------------------

fn bn254_pairing_cmd(args: &[String]) -> Result<(), String> {
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("floors"), None) => real_floors_cmd(),
        (Some("pairing"), None) => real_pairing_cmd(),
        (Some("vectors"), Some(dir)) => return real_vectors_cmd(dir),
        (Some("anatomy"), None) => real_anatomy_cmd(),
        (Some("dark"), None) => real_dark_cmd(),
        _ => {
            return Err("usage: mum bn254 floors|pairing|anatomy|dark, \
                        mum bn254 vectors DIR"
                .to_string());
        }
    }
    Ok(())
}

/// A seeded random hour below `n`.
fn seeded_below(s: &mut Seeded, n: &Big) -> Big {
    let raw = Big::from_limbs((0..4).map(|_| s.next_u64()).collect());
    raw.rem(n).expect("n is not 0")
}

fn rand_fp2(s: &mut Seeded) -> Fp2 {
    let p = bn254::fp::p();
    Fp2::new(Fp(seeded_below(s, p)), Fp(seeded_below(s, p)))
}

fn rand_fp6(s: &mut Seeded) -> Fp6 {
    Fp6::new(rand_fp2(s), rand_fp2(s), rand_fp2(s))
}

fn rand_fp12(s: &mut Seeded) -> Fp12 {
    Fp12::new(rand_fp6(s), rand_fp6(s))
}

/// Median, min and max of `runs` timings of `f`, in microseconds.
fn time_runs(runs: usize, mut f: impl FnMut()) -> (f64, f64, f64) {
    let v: Vec<f64> = (0..runs)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    let min = v.iter().copied().fold(f64::INFINITY, f64::min);
    let max = v.iter().copied().fold(0.0, f64::max);
    (median(&v), min, max)
}

fn show_us(label: &str, runs: usize, (m, lo, hi): (f64, f64, f64)) {
    if m >= 10_000.0 {
        println!(
            "  {label}{:.1} ms (min {:.1}, max {:.1}, {runs} runs)",
            m / 1e3,
            lo / 1e3,
            hi / 1e3
        );
    } else {
        println!("  {label}{m:.1} us (min {lo:.1}, max {hi:.1}, {runs} runs)");
    }
}

/// A point of the twisted curve that is not in G2: the first x = 1, 2, 3,
/// ... for which x^3 + 3 / (9 + i) has a square root.
fn twisted_not_in_g2() -> G2 {
    for x in 1u64.. {
        let x = Fp2::from_u64(x, 0);
        let rhs = x.square().mul(&x).add(bn254::g2::b2());
        if let Some(y) = rhs.sqrt() {
            let q = G2::At(x, y);
            if !q.in_g2() {
                return q;
            }
        }
    }
    unreachable!("the loop returns")
}

fn real_floors_cmd() {
    let p = bn254::fp::p();
    let (_, p_mod_4) = p.divrem(&Big::from_u64(4)).expect("4 is not 0");
    println!(
        "The ground floor: the clock of p hours (chapter 7's p, 254 bits)"
    );
    println!(
        "  p leaves {} when divided by 4, so no hour times itself is -1",
        p_mod_4.to_dec()
    );
    let mut s = Seeded::new(SEED);
    println!("Floor 1: two-part numbers a + b·i, with i·i = -1");
    let i = Fp2::from_u64(0, 1);
    let ii = i.mul(&i);
    println!(
        "  i * i = {} + {}·i: p - 1, which is -1",
        bn254::fp2::cut(&ii.a),
        ii.b.to_dec()
    );
    let a = rand_fp2(&mut s);
    let a_inv = a.inv().expect("not 0");
    println!("  a random one: a = {} (seed {SEED})", a.short());
    println!("  one over a     = {}", a_inv.short());
    println!("  a * one over a = {}", a.mul(&a_inv).show());
    let ok = (0..1000)
        .filter(|_| {
            let a = rand_fp2(&mut s);
            a.mul(&a.inv().expect("not 0")) == Fp2::one()
        })
        .count();
    println!("  a * (one over a) = 1 for {ok} of 1000 random a");
    let g = bn254::g2::generator();
    let r = bn254::g2::r();
    println!("G2: points whose numbers are two-part numbers");
    println!(
        "  the curve: y^2 = x^3 + 3 / (9 + i), and 3 / (9 + i) = {}",
        bn254::g2::b2().short()
    );
    if let G2::At(x, y) = &g {
        println!("  G2's starting point: x = {}", x.short());
        println!("                       y = {}", y.short());
    }
    println!("  on the curve: {}", g.on_curve());
    let two = g.add(&g);
    println!(
        "  [2]G2 + G2 = [3]G2: {}",
        two.add(&g) == g.mul(&Big::from_u64(3))
    );
    println!("  [r]G2 = O: {}", g.mul(r) == G2::Infinity);
    let rm1 = r.sub(&Big::from_u64(1)).expect("r > 1");
    println!(
        "  [r - 1]G2 = G2's mirror image: {}",
        g.mul(&rm1) == g.neg()
    );
    let stray = twisted_not_in_g2();
    if let G2::At(x, _) = &stray {
        println!(
            "  a point of the same curve with x = {}: [r] of it is O: {}",
            x.a.to_dec(),
            stray.mul(r) == G2::Infinity
        );
    }
    println!(
        "Floor 2: three two-part numbers, c0 + c1·v + c2·v^2, with v·v·v = 9 + i"
    );
    let (z, o) = (Fp2::zero, Fp2::one);
    let v = Fp6::new(z(), o(), z());
    let v3 = v.mul(&v).mul(&v);
    println!(
        "  v * v * v = {} + ({})·v + ({})·v^2",
        v3.c0.show(),
        v3.c1.show(),
        v3.c2.show()
    );
    let xi = Fp2::xi();
    let p2 = p.mul(p).sub(&Big::from_u64(1)).expect("p^2 > 1");
    let (half, _) = p2.divrem(&Big::from_u64(2)).expect("2 is not 0");
    let (third, _) = p2.divrem(&Big::from_u64(3)).expect("3 is not 0");
    println!(
        "  9 + i is not a square of a two-part number: {}; not a cube: {}",
        xi.pow(&half) != Fp2::one(),
        xi.pow(&third) != Fp2::one()
    );
    let ok6 = (0..100)
        .filter(|_| {
            let a = rand_fp6(&mut s);
            a.mul(&a.inv().expect("not 0")) == Fp6::one()
        })
        .count();
    println!("  a * (one over a) = 1 for {ok6} of 100 random a");
    println!("Floor 3: two floor-2 numbers, c0 + c1·w, with w·w = v");
    let w = Fp12::new(Fp6::zero(), Fp6::one());
    println!(
        "  w * w = v: {}",
        w.mul(&w) == Fp12::new(v.clone(), Fp6::zero())
    );
    let ok12 = (0..100)
        .filter(|_| {
            let a = rand_fp12(&mut s);
            a.mul(&a.inv().expect("not 0")) == Fp12::one()
        })
        .count();
    println!("  a * (one over a) = 1 for {ok12} of 100 random a");
    let (b, c) = (rand_fp12(&mut s), rand_fp12(&mut s));
    println!(
        "  (b * c) * b = b * (c * b) on random b, c: {}",
        b.mul(&c).mul(&b) == b.mul(&c.mul(&b))
    );
    println!(
        "  12 parts, each an hour below p: {} bytes",
        b.to_bytes().len()
    );
    println!("Time for one multiplication (release build):");
    let (a2, b2) = (rand_fp2(&mut s), rand_fp2(&mut s));
    let (a6, b6) = (rand_fp6(&mut s), rand_fp6(&mut s));
    let (x, y) = (Fp(seeded_below(&mut s, p)), Fp(seeded_below(&mut s, p)));
    show_us(
        "floor 0 (the clock): ",
        101,
        time_runs(101, || drop(x.mul(&y))),
    );
    show_us(
        "floor 1:             ",
        101,
        time_runs(101, || drop(a2.mul(&b2))),
    );
    show_us(
        "floor 2:             ",
        101,
        time_runs(101, || drop(a6.mul(&b6))),
    );
    show_us(
        "floor 3:             ",
        101,
        time_runs(101, || drop(b.mul(&c))),
    );
}

/// The first part of a 12-part number, cut: "c0.c0 = 81459240... + ...".
fn first_part(e: &Fp12) -> String {
    e.c0.c0.short()
}

fn real_pairing_cmd() {
    use bn254::pairing::{U, final_power, loop_number, miller_loop};
    let c = Curve::bn254();
    let q = bn254::g2::generator();
    let n = loop_number();
    let ones = (0..n.bits()).filter(|&i| n.bit(i)).count();
    println!("BN254's pairing e(P, Q): P from G1 (chapter 7), Q from G2");
    println!("The Miller loop's number: 6u + 2, with u = {U}");
    println!(
        "  6u + 2 = {} ({} bits, {ones} of them 1)",
        n.to_dec(),
        n.bits()
    );
    println!("  T starts at Q and walks; f starts at 1 and collects lines");
    let (mut k, mut lines) = (Big::from_u64(1), 0);
    let shown = 6;
    for (step, i) in (0..n.bits() - 1).rev().enumerate() {
        k = k.add(&k);
        lines += 1;
        let mut what = format!("square f, tangent at T, T = [{}]Q", k.to_dec());
        if n.bit(i) {
            k = k.add(&Big::from_u64(1));
            lines += 1;
            what = format!("{what}, line to Q, T = [{}]Q", k.to_dec());
        }
        if step < shown {
            println!("  bit {i:>2} = {}: {what}", n.bit(i) as u8);
        } else if step == shown {
            println!("  ...");
        }
    }
    println!(
        "  after all {} bits: T = [6u + 2]Q, {lines} lines",
        n.bits() - 1
    );
    println!(
        "  two more lines, through Q raised to the powers p and p^2: {} lines",
        lines + 2
    );
    let g1 = c.g.clone();
    let f = miller_loop(&g1, &q);
    println!(
        "  f has 12 parts, each an hour below p; part 1: {}",
        first_part(&f)
    );
    let p = bn254::fp::p();
    let p12 = (0..12).fold(Big::from_u64(1), |acc, _| acc.mul(p));
    let full = p12.sub(&Big::from_u64(1)).expect("p^12 > 1");
    let (full, _) = full.divrem(bn254::g2::r()).expect("r is not 0");
    let hard = bn254::pairing::hard_power();
    println!(
        "The final power: (p^12 - 1) / r, a number of {} bits",
        full.bits()
    );
    println!("  = (p^6 - 1) * (p^2 + 1) * (p^4 - p^2 + 1) / r");
    println!(
        "  easy part: (p^6 - 1) * (p^2 + 1): one 'one over' and cheap powers of p"
    );
    println!(
        "  hard part: (p^4 - p^2 + 1) / r, {} bits: square-and-multiply",
        hard.bits()
    );
    let e = final_power(&f);
    println!("e(G1, G2) = {} (part 1 of 12)", first_part(&e));
    println!("  12 parts, the full value: results/raw/ch09-pairing.txt");
    for (k, h) in e.parts().iter().enumerate() {
        println!("    part {:>2}: {}", k + 1, h.to_dec());
    }
    use bn254::pairing::{ARKWORKS, PY_ECC, from_flat, to_arkworks};
    let py = from_flat(&PY_ECC.map(Fp::dec));
    let ark = Fp12::from_parts(&ARKWORKS.map(Fp::dec));
    println!(
        "  equal to py_ecc's published value (research/facts.md): {}",
        e == py
    );
    println!(
        "  to the power 12u^3 + 6u^2 + 2u, equal to arkworks's value: {}",
        to_arkworks(&e) == ark
    );
    println!("  e(G1, G2) is not 1: {}", !e.is_one());
    println!("  e(G1, G2)^r = 1: {}", e.pow(bn254::g2::r()).is_one());
    let mut s = Seeded::new(SEED);
    let (a, b) = (seeded_below(&mut s, &c.r), seeded_below(&mut s, &c.r));
    let ab = Clock::new(c.r.clone()).mul(&a, &b);
    println!("Bilinear, on random a and b (seed {SEED}):");
    println!("  a = {}..., b = {}...", &a.to_dec()[..8], &b.to_dec()[..8]);
    let left = bn254::pairing::pairing(&c.mul_fast(&a, &g1), &q.mul(&b));
    let power = e.pow(&ab);
    let moved = bn254::pairing::pairing(&c.mul_fast(&ab, &g1), &q);
    println!("  e([a]G1, [b]G2)  = {}", first_part(&left));
    println!(
        "  e(G1, G2)^(a * b) = {}   equal: {}",
        first_part(&power),
        left == power
    );
    println!(
        "  e([a * b]G1, G2) = {}   equal: {}",
        first_part(&moved),
        left == moved
    );
    println!("Time on this machine (release build), e(G1, G2):");
    let ml = time_runs(11, || drop(miller_loop(&g1, &q)));
    let fp = time_runs(11, || drop(final_power(&f)));
    let pr = time_runs(11, || drop(bn254::pairing::pairing(&g1, &q)));
    show_us("the Miller loop:  ", 11, ml);
    show_us("the final power:  ", 11, fp);
    show_us("one pairing:      ", 11, pr);
    // The check of section 9.7's last block: e([a]G1, [b]G2) times
    // e(-[a * b]G1, G2), one shared final power. (A pair and its mirror,
    // P and -P with the same Q, would flatter the time: their Miller
    // values cancel early, and mum's numbers are faster on zeros.)
    let pairs = [
        (c.mul_fast(&a, &g1), q.mul(&b)),
        (c.neg(&c.mul_fast(&ab, &g1)), q.clone()),
    ];
    assert!(bn254::pairing::pairing_check(&pairs));
    let ck = time_runs(11, || {
        std::hint::black_box(bn254::pairing::pairing_check(&pairs));
    });
    println!("  a check of 2 pairs, e([a]G1, [b]G2) * e(-[a * b]G1, G2) = 1:");
    show_us("    one shared final power: ", 11, ck);
}

fn real_vectors_cmd(dir: &str) -> Result<(), String> {
    use bn254::eip197::{ecpairing, read_pairs};
    use mum::eip196::read_vectors;
    let path = format!("{dir}/bn256Pairing.json");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!("{path}: {e} (run `sh lab/setup.sh vectors` once)")
    })?;
    let cases = read_vectors(&text).map_err(|e| format!("{path}: {e}"))?;
    println!(
        "The published pairing test values (the EIP-197 set, go-ethereum's"
    );
    println!("bn256Pairing.json): is e(P1, Q1) * e(P2, Q2) * ... equal to 1?");
    println!("  case                pairs  expected  mum  time");
    let (mut same, mut g1s, mut g2s) = (0, 0, 0);
    for v in &cases {
        let t = Instant::now();
        let got = ecpairing(&v.input);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let want = v.expected.last().copied().unwrap_or(9);
        let mine = match &got {
            Ok(b) => b[31].to_string(),
            Err(e) => format!("error: {e}"),
        };
        let ok = matches!(&got, Ok(b) if b[..] == v.expected[..]);
        same += ok as usize;
        let pairs = read_pairs(&v.input).unwrap_or_default();
        for (p1, q) in &pairs {
            g1s += Curve::bn254().on_curve(p1) as usize;
            g2s += q.in_g2() as usize;
        }
        println!(
            "  {:<18} {:>5}  {:>8}  {:>3}  {ms:.0} ms{}",
            v.name,
            v.input.len() / 192,
            want,
            mine,
            if ok { "" } else { "  DIFFERENT" }
        );
    }
    let n_pairs: usize = cases.iter().map(|v| v.input.len() / 192).sum();
    println!("  equal: {same} of {}", cases.len());
    println!(
        "  their {n_pairs} G1 points on the curve: {g1s}; their {n_pairs} G2 \
         points in G2: {g2s}"
    );
    let jeff1 = cases
        .iter()
        .find(|v| v.name == "jeff1")
        .ok_or("no case jeff1")?;
    println!("Changed on purpose (made here from jeff1, whose answer is 1):");
    let show = |what: &str, input: &[u8]| match ecpairing(input) {
        Ok(b) => println!("  {what:<40} answer {}", b[31]),
        Err(e) => println!("  {what:<40} refused: {e}"),
    };
    show("nothing changed", &jeff1.input);
    let mut b = jeff1.input.clone();
    b[64 + 31] ^= 1;
    show("one bit of the first G2 point's x", &b);
    let mut b = jeff1.input.clone();
    b[63] ^= 1;
    show("one bit of the first G1 point's y", &b);
    let mut b = jeff1.input.clone();
    let (x, y) = (b[64..96].to_vec(), b[96..128].to_vec());
    b[64..96].copy_from_slice(&y);
    b[96..128].copy_from_slice(&x);
    show("first G2 point's x: parts swapped", &b);
    let mut b = jeff1.input.clone();
    let c = Curve::bn254();
    let g1: &[u8; 64] = b[..64].try_into().expect("64 bytes");
    let flipped = c.encode(&c.neg(&c.decode(g1)?));
    b[..64].copy_from_slice(&flipped);
    show("first G1 point replaced by its mirror", &b);
    let mut b = jeff1.input.clone();
    b[64..192].copy_from_slice(&twisted_not_in_g2().encode());
    show("first G2 point: on the curve, not in G2", &b);
    Ok(())
}

/// An hour of the r-hour clock, written "-24" when it is a small number
/// below 0 (r - 24), else cut to 8 digits.
fn signed8(v: &Big, r: &Big) -> String {
    let back = r.sub(v).expect("v is below r");
    if back.bits() < 40 {
        format!("-{}", back.to_dec())
    } else {
        dec8(v)
    }
}

/// A G1 point with its numbers cut to 8 digits.
fn g1_short(p: &Point) -> String {
    match p {
        Point::Infinity => "O".into(),
        Point::At(x, y) => format!("({}, {})", dec8(x), dec8(y)),
    }
}

/// A G2 point, its x only, cut: "x = 10857046... + 11559732...·i".
fn g2_short(q: &G2) -> String {
    match q {
        G2::Infinity => "O".into(),
        G2::At(x, _) => format!("x = {}", x.short()),
    }
}

fn real_anatomy_cmd() {
    let c = Curve::bn254();
    let q = bn254::g2::generator();
    println!("A G2 point: G2's starting point as EIP-197's 128 bytes");
    let names = ["x, i part", "x, plain part", "y, i part", "y, plain part"];
    let bytes = q.encode();
    for (k, name) in names.iter().enumerate() {
        println!(
            "  {name:<14} bytes {:>3}-{:<3}  {}",
            32 * k,
            32 * k + 31,
            hex(&bytes[32 * k..32 * (k + 1)])
        );
    }
    let e = bn254::pairing::pairing(&c.g, &q);
    let parts = [
        "c0.c0", "c0.c0", "c0.c1", "c0.c1", "c0.c2", "c0.c2", "c1.c0", "c1.c0",
        "c1.c1", "c1.c1", "c1.c2", "c1.c2",
    ];
    let at = [
        "1", "1", "v", "v", "v^2", "v^2", "w", "w", "vw", "vw", "v^2w", "v^2w",
    ];
    let eb = e.to_bytes();
    println!(
        "A pairing value: e(G1, G2), 12 hours of 32 bytes, {} bytes",
        eb.len()
    );
    for k in 0..12 {
        println!(
            "  {:>2} {} {:<5} {:<5} bytes {:>3}-{:<3}  {}...",
            k + 1,
            parts[k],
            if k % 2 == 0 { "plain" } else { "i" },
            at[k],
            32 * k,
            32 * k + 31,
            &hex(&eb[32 * k..32 * (k + 1)])[..16]
        );
    }
    println!("Sizes: a G1 point 64 bytes, a G2 point 128, a pairing value 384");
    let r = bn254::g2::r();
    println!("Change one hour, and the r-th power is no longer 1:");
    let check = |what: &str, v: &Fp12| {
        let ok = v.pow(r).is_one();
        println!(
            "  {what:<26} to the power r: {}",
            if ok {
                "1, a value the pairing can give"
            } else {
                "not 1: no pairing gives it"
            }
        );
    };
    check("nothing changed", &e);
    let mut h = e.parts();
    h[0] = h[0].add(&Fp::one());
    check("hour 1 plus 1", &Fp12::from_parts(&h));
    let mut h = e.parts();
    h.swap(0, 1);
    check("hours 1 and 2 swapped", &Fp12::from_parts(&h));
    check("e(G1, G2) squared", &e.square());
}

fn real_dark_cmd() {
    let c = Curve::bn254();
    let (g1, g2) = (c.g.clone(), bn254::g2::generator());
    let steps = Clock::new(c.r.clone());
    let pairing = bn254::pairing::pairing;
    let mut s = Seeded::new(SEED);
    println!("Multiplying in the dark on BN254");
    let (a, b) = (seeded_below(&mut s, &c.r), seeded_below(&mut s, &c.r));
    let ab = steps.mul(&a, &b);
    println!("Peggy claims a * b = c; she keeps a, b and c (seed {SEED}):");
    println!("  a = {}, b = {}, c = {}", dec8(&a), dec8(&b), dec8(&ab));
    let t = Instant::now();
    let (pa, pb, pc) = (c.mul_fast(&a, &g1), g2.mul(&b), c.mul_fast(&ab, &g1));
    let hide_ms = t.elapsed().as_secs_f64() * 1e3;
    println!("  she sends [a]G1 = {}", g1_short(&pa));
    println!("            [b]G2 with {}", g2_short(&pb));
    println!("            [c]G1 = {}", g1_short(&pc));
    let t = Instant::now();
    let (l, rr) = (pairing(&pa, &pb), pairing(&pc, &g2));
    let check_ms = t.elapsed().as_secs_f64() * 1e3;
    println!("  Victor: e([a]G1, [b]G2) = {} ...", first_part(&l));
    println!(
        "          e([c]G1, G2)    = {} ...   {}",
        first_part(&rr),
        if l == rr {
            "equal: accepted"
        } else {
            "different: caught"
        }
    );
    let neg = c.neg(&pc);
    let one = bn254::pairing::pairing_check(&[
        (pa.clone(), pb.clone()),
        (neg, g2.clone()),
    ]);
    println!("  as one check: e([a]G1, [b]G2) * e(-[c]G1, G2) = 1: {one}");
    let c1 = steps.add(&ab, &Big::from_u64(1));
    let pc1 = c.mul_fast(&c1, &g1);
    let r1 = pairing(&pc1, &g2);
    println!("A cheat claims c + 1 = {}:", dec8(&c1));
    println!(
        "  e([c + 1]G1, G2) = {} ...   {}",
        first_part(&r1),
        if l == r1 {
            "equal: accepted"
        } else {
            "different: caught"
        }
    );
    println!(
        "  time: hiding the three numbers {hide_ms:.0} ms; Victor's two \
         pairings {check_ms:.0} ms"
    );
    // Chapter 6's cubic, x^3 + x + 5 = 35, now on the r-hour clock.
    let sh = seeded_below(&mut s, &c.r);
    println!("Chapter 6's check at a hidden hour, full size: x^3 + x + 5 = 35");
    println!("  on the r-hour clock, rows at the hours 1, 2, 3");
    println!("  Victor's secret hour s = {} (seed {SEED})", dec8(&sh));
    let pw = [Big::from_u64(1), sh.clone(), steps.mul(&sh, &sh)];
    let on_g1: Vec<Point> = pw.iter().map(|k| c.mul_fast(k, &g1)).collect();
    let on_g2: Vec<G2> = pw.iter().map(|k| g2.mul(k)).collect();
    println!("  he publishes [1]G1, [s]G1, [s^2]G1 and [1]G2, [s]G2, [s^2]G2:");
    println!("    [s]G1 = {}", g1_short(&on_g1[1]));
    println!("    [s]G2 with {}", g2_short(&on_g2[1]));
    let z = steps.mul(
        &steps.mul(
            &steps.sub(&sh, &Big::from_u64(1)),
            &steps.sub(&sh, &Big::from_u64(2)),
        ),
        &steps.sub(&sh, &Big::from_u64(3)),
    );
    for (who, x) in [("Peggy, x = 3", 3), ("The cheat, x = 4", 4)] {
        let bld = circuit::cubic(circuit::clock254(), x, 35);
        let qap = Qap::new(&bld.r1cs);
        let cv = qap.curves(&bld.r1cs, &bld.values);
        println!("  {who}: her curves on the r-hour clock (chapter 6)");
        let t = Instant::now();
        let hid1 = |p: &Poly| -> Point {
            p.0.iter()
                .zip(&on_g1)
                .fold(Point::Infinity, |acc, (k, pt)| {
                    c.add(&acc, &c.mul_fast(k, pt))
                })
        };
        let hid2 = |p: &Poly| -> G2 {
            p.0.iter()
                .zip(&on_g2)
                .fold(G2::Infinity, |acc, (k, pt)| acc.add(&pt.mul(k)))
        };
        for (name, p) in
            [("A", &cv.a), ("B", &cv.b), ("C", &cv.c), ("H", &cv.h)]
        {
            let co: Vec<String> =
                p.0.iter().rev().map(|v| signed8(v, &c.r)).collect();
            println!(
                "    {name}: coefficients, top power first: {}",
                co.join(", ")
            );
        }
        let (ha, hb, hc, hh) =
            (hid1(&cv.a), hid2(&cv.b), hid1(&cv.c), hid1(&cv.h));
        let peggy_ms = t.elapsed().as_secs_f64() * 1e3;
        println!("    she sends [A(s)]G1 = {}", g1_short(&ha));
        println!("              [B(s)]G2 with {}", g2_short(&hb));
        println!("              [C(s)]G1 = {}", g1_short(&hc));
        println!("              [H(s)]G1 = {}", g1_short(&hh));
        let t = Instant::now();
        let right = c.add(&hc, &c.mul_fast(&z, &hh));
        let (l, rr) = (pairing(&ha, &hb), pairing(&right, &g2));
        let victor_ms = t.elapsed().as_secs_f64() * 1e3;
        println!("    Victor: Z(s) = (s - 1)(s - 2)(s - 3) = {}", dec8(&z));
        println!("      [C]G1 + Z(s) * [H]G1 = {}", g1_short(&right));
        println!("      e([A]G1, [B]G2)       = {} ...", first_part(&l));
        println!(
            "      e([C + Z(s) H]G1, G2) = {} ...   {}",
            first_part(&rr),
            if l == rr {
                "equal: accepted"
            } else {
                "different: caught"
            }
        );
        println!(
            "    time: Peggy's four points {peggy_ms:.0} ms, Victor's check {victor_ms:.0} ms"
        );
    }
}
