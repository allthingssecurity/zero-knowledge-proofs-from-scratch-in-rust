//! The `mum` command: each chapter adds a subcommand.
//!   mum cave  [--rounds N] [--trials N] [--seed S]
//!   mum cards [--trials N] [--seed S]
//!   mum envelope
//!   mum colour [--trials N] [--fake N] [--seed S]
//!   mum sudoku [--repeat N] [--seed S]

use mum::cards::{self, Layout};
use mum::cave;
use mum::colouring::{self, Challenge, Map, Round};
use mum::commit::{self, hex};
use mum::seeded::Seeded;
use mum::sudoku::{Grid, units_of};
use std::process::exit;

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

struct Opts {
    rounds: usize,
    trials: Option<u64>,
    fake: Option<u64>,
    repeat: u64,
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
        Some("envelope") => envelope_cmd(),
        Some("colour") => opts(&args[1..]).and_then(|o| colour_cmd(&o)),
        Some("sudoku") => opts(&args[1..]).and_then(|o| sudoku_cmd(&o)),
        _ => Err("usage: mum cave|cards|envelope|colour|sudoku [--rounds N] \
                  [--trials N] [--fake N] [--repeat N] [--seed S]"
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
    let mut faker = Seeded::new(o.seed + 2);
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
