//! The `mum` command: each chapter adds a subcommand.
//!   mum cave  [--rounds N] [--trials N] [--seed S]
//!   mum cards [--trials N] [--seed S]

use mum::cards::{self, Layout};
use mum::cave;
use mum::seeded::Seeded;
use mum::sudoku::{Grid, units_of};
use std::process::exit;

// The book's runs use this seed, so your output matches the book's.
const SEED: u64 = 20261210;

const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
const PEGGY: &str = include_str!("../../ch01-cave/peggy.txt");
const STUCK: &str = include_str!("../../ch01-cave/stuck.txt");
const SPLIT: &str = include_str!("../../ch01-cave/split.txt");

struct Opts {
    rounds: usize,
    trials: Option<u64>,
    seed: u64,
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
        _ => Err("usage: mum cave|cards [--rounds N] [--trials N] \
                  [--seed S]"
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
        seed: SEED,
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a number"))?;
        let n: u64 = value
            .replace('_', "")
            .parse()
            .map_err(|_| format!("{flag}: not a number: {value}"))?;
        match flag.as_str() {
            "--rounds" => o.rounds = n as usize,
            "--trials" => o.trials = Some(n),
            "--seed" => o.seed = n,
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
