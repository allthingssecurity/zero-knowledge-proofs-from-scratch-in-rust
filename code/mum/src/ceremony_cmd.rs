//! Chapter 11's subcommands: `mum ceremony ...` and `mum ptau ...`. The
//! library side is `ceremony.rs` (the steps and their checks, phase 2)
//! and `ptau.rs` (reading snarkjs's files).

use mum::bn254::g2;
use mum::bn254::pairing::pairing_check;
use mum::ceremony::{self as cer, Check, Powers, Record, Secret};
use mum::circuit;
use mum::curve::{Curve, Point};
use mum::groth16::{self as g16, Dice, Waste};
use mum::keyfiles as kf;
use mum::ptau;
use mum::seeded::Seeded;
use mum::toypairing::{Toy, show, show_pt};
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum ceremony hand
  mum ceremony run [--from FILE.ptau] [--out DIR] [--seed S]
  mum ptau show FILE.ptau
  mum ptau check FILE.ptau [--seed S]";

const MINI: &str = include_str!("../../ch02-envelopes/mini.txt");
const MINI_PEGGY: &str = include_str!("../../ch02-envelopes/mini-peggy.txt");
const WRONG4: &str = include_str!("../../ch11-ceremony/wrong4.txt");

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

fn secs(t: Instant) -> String {
    let s = t.elapsed().as_secs_f64();
    if s < 1.0 {
        format!("{:.0} ms", s * 1000.0)
    } else {
        format!("{s:.2} s")
    }
}

fn commas(v: usize) -> String {
    let d = v.to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn short(p: &Point) -> String {
    match p {
        Point::Infinity => "O".into(),
        Point::At(x, _) => {
            let d = x.to_dec();
            format!("x = {}...", &d[..d.len().min(8)])
        }
    }
}

fn yes(ok: bool) -> &'static str {
    if ok { "yes" } else { "NO" }
}

fn say(checks: &[Check]) -> bool {
    for c in checks {
        println!("    {}: {}", c.what, yes(c.ok));
    }
    checks.iter().all(|c| c.ok)
}

/// `--seed S`, `--from FILE`, `--out DIR`.
struct Flags {
    seed: u64,
    from: Option<String>,
    out: Option<String>,
}

fn flags(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        seed: 20261210,
        from: None,
        out: None,
    };
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let v = it.next().ok_or(format!("{k} needs a value"))?;
        match k.as_str() {
            "--seed" => f.seed = v.parse().map_err(|_| "--seed: a number")?,
            "--from" => f.from = Some(v.clone()),
            "--out" => f.out = Some(v.clone()),
            _ => return Err(format!("unknown flag {k}")),
        }
    }
    Ok(f)
}

pub fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("hand") if args.len() == 1 => hand(),
        Some("run") => ceremony(&flags(&args[1..])?),
        _ => Err(USAGE.to_string()),
    }
}

pub fn run_ptau(args: &[String]) -> Result<(), String> {
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("show"), Some(f)) if args.len() == 2 => show_file(f),
        (Some("check"), Some(f)) => check_file(f, &flags(&args[2..])?),
        _ => Err(USAGE.to_string()),
    }
}

/// The ceremony by hand, on chapter 8's 67-hour curve: hidden numbers
/// count on the 17-hour clock, so every step can be checked with a pencil.
fn hand() -> Result<(), String> {
    let toy = Toy::new(67).ok_or("the 67-hour curve")?;
    let r = 17u64;
    let pt = |x: u64| show_pt(toy.hide(x % r));
    let e = |x: u64, y: u64| toy.pairing(toy.hide(x % r), toy.hide(y % r));
    let list = |v: &[u64]| {
        v.iter()
            .map(|x| format!("[{x}]P"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    println!("A ceremony by hand on chapter 8's 67-hour curve");
    println!(
        "  P = {}; hidden numbers count on the 17-hour clock",
        show_pt(toy.base)
    );
    println!("  the list: [1], [s], [s^2] in the G1 role, [1], [s] in G2's");
    // (G1 list, G2 list) as hidden numbers: s^0, s^1, s^2 and s^0, s^1
    let mut g1v = vec![1u64, 1, 1];
    let mut g2v = vec![1u64, 1];
    println!("The start, s = 1: {} and {}", list(&g1v), list(&g2v));
    for (who, t) in [("Asha", 2u64), ("Ben", 3), ("Chen", 15)] {
        let old = g1v.clone();
        let sq = t * t % r;
        println!("{who}, secret {t}: multiplies by 1, {t}, {t} * {t} -> {sq}");
        g1v = vec![old[0], old[1] * t % r, old[2] * sq % r];
        g2v = vec![g2v[0], g2v[1] * t % r];
        println!(
            "  publishes {} = {}, {}, {}",
            list(&g1v),
            pt(g1v[0]),
            pt(g1v[1]),
            pt(g1v[2])
        );
        println!(
            "    and {} in G2, and [{t}]P = {} for the check",
            list(&g2v),
            pt(t)
        );
        // her step: e(new [s], [1]) = e(old [s], [t])
        let (l, rr) = (e(g1v[1], 1), e(old[1], t));
        println!(
            "  step: e([{}]P, [1]P) = {}  e([{}]P, [{t}]P) = {}  {}",
            g1v[1],
            show(l),
            old[1],
            show(rr),
            if l == rr { "equal" } else { "DIFFERENT" }
        );
        let s = g2v[1];
        let (a, b) = (e(g1v[1], s), e(g1v[2], 1));
        println!(
            "  powers: e([{}]P, [{s}]P) = {}  e([{}]P, [1]P) = {}  {}",
            g1v[1],
            show(a),
            g1v[2],
            show(b),
            if a == b { "equal" } else { "DIFFERENT" }
        );
    }
    println!("The final list: {} and {}", list(&g1v), list(&g2v));
    println!("  2 * 3 * 15 = 90 = 5 * 17 + 5, so s = 5: chapter 10's toolbox");
    // the mixed check: weights 1 and 2 over the two G1 lines
    let s = g2v[1];
    let left = (g1v[0] + 2 * g1v[1]) % r;
    let right = (g1v[1] + 2 * g1v[2]) % r;
    println!("Both lines in one, with weights 1 and 2:");
    println!(
        "  left:  e([1 + 2 * {}]P, [{s}]P) = e([{left}]P, [{s}]P) = {}",
        g1v[1],
        show(e(left, s))
    );
    println!(
        "  right: e([{} + 2 * {} = {} -> {right}]P, [1]P) = {}",
        g1v[1],
        g1v[2],
        g1v[1] + 2 * g1v[2],
        show(e(right, 1))
    );
    // the overwriter: Chen throws the others' work away and starts over
    // from his own s = 7, claiming his number was 7
    println!("A cheat: Chen publishes [1], [7], [49 -> 15] (his own s = 7)");
    let (l, rr) = (e(7, 1), e(6, 7));
    println!(
        "  step: e([7]P, [1]P) = {}  e([6]P, [7]P) = {}  {}",
        show(l),
        show(rr),
        if l == rr {
            "equal"
        } else {
            "different: caught"
        }
    );
    let need = 7 * toy_inv(6, r) % r;
    println!(
        "  to pass he must show [7 / 6]P = [{need}]P without knowing the 6 \
         behind [6]P"
    );
    Ok(())
}

fn toy_inv(a: u64, r: u64) -> u64 {
    mum::toypairing::inv_hour(a, r).expect("not 0")
}

struct Person {
    name: &'static str,
    x: Secret,
    d: Big,
}

fn ceremony(f: &Flags) -> Result<(), String> {
    let k = g16::clock();
    let mut dice = Dice::Seeded(Seeded::new(f.seed));
    let mut checker = Dice::Seeded(Seeded::new(f.seed + 1));
    let mut people = Vec::new();
    for name in ["Asha", "Ben", "Chen"] {
        people.push(Person {
            name,
            x: Secret {
                tau: dice.hour(&k)?,
                alpha: dice.hour(&k)?,
                beta: dice.hour(&k)?,
            },
            d: dice.hour(&k)?,
        });
    }
    let powers = match &f.from {
        Some(file) => from_file(file, &mut checker)?,
        None => phase1(&people, &mut checker)?,
    };
    // phase 2: Peggy's 4-by-4 Sudoku
    let puzzle = circuit::read_grid(MINI, 4)?;
    let grid = circuit::read_grid(MINI_PEGGY, 4)?;
    let b = circuit::sudoku(4, &puzzle, &grid);
    let r1cs = g16::with_public_rows(&b.r1cs);
    println!(
        "Phase 2: Peggy's 4-by-4 Sudoku, {} rows and {} public numbers, \
         {} rows with the public ones",
        b.r1cs.rows.len(),
        r1cs.public,
        r1cs.rows.len()
    );
    let t = Instant::now();
    let (mut pk, mut vk) = cer::circuit_keys(&powers, &r1cs)?;
    println!(
        "  the circuit's pieces from the powers alone (delta = 1): {}",
        secs(t)
    );
    let mut ok = true;
    for p in &people {
        let t = Instant::now();
        let (pk2, vk2) = cer::add_delta(&pk, &vk, &p.d);
        println!("  {} mixes in a secret d of their own: {}", p.name, secs(t));
        ok &= say(&cer::check_delta(&pk, &pk2, &mut checker)?);
        (pk, vk) = (pk2, vk2);
    }
    let public: Vec<Big> = puzzle.iter().map(|&d| n(d as u64)).collect();
    let t = Instant::now();
    let masks = (dice.hour(&k)?, dice.hour(&k)?);
    let proof = g16::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1))?;
    println!(
        "Peggy proves her grid with the ceremony's keys: {}",
        secs(t)
    );
    let good = g16::verify(&vk, &public, &proof)?;
    println!("  Victor checks: {}", if good { "OK!" } else { "rejected" });
    ok &= good;
    if let Some(dir) = &f.out {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
        let w = |name: &str, text: String| {
            let path = format!("{dir}/{name}");
            std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))
        };
        w("sudoku4-vk.json", kf::vk_json(&vk))?;
        w("sudoku4-proof.json", kf::proof_json(&proof))?;
        w("sudoku4-public.json", kf::public_json(&public))?;
        println!("  written: sudoku4-vk.json, -proof.json, -public.json");
    }
    // the forger: a puzzle with no solution, and the numbers he holds
    let wrong: Vec<Big> = circuit::read_grid(WRONG4, 4)?
        .iter()
        .map(|&d| n(d as u64))
        .collect();
    if f.from.is_some() {
        if !ok {
            return Err("a check failed".into());
        }
        return Ok(());
    }
    println!("The forger: wrong4.txt has two 1s in row 1, so no solution");
    for held in [2usize, 3] {
        let all = |g: fn(&Person) -> &Big| {
            let v: Vec<Big> =
                people[..held].iter().map(|p| g(p).clone()).collect();
            cer::product(&v, &k)
        };
        let waste = Waste {
            s: all(|p| &p.x.tau),
            alpha: all(|p| &p.x.alpha),
            beta: all(|p| &p.x.beta),
            gamma: n(1),
            delta: all(|p| &p.d),
        };
        let fake = g16::forge(&waste, &r1cs, &wrong, &mut dice)?;
        let got = g16::verify(&vk, &wrong, &fake)?;
        let who = if held == 2 {
            "Asha's and Ben's numbers, not Chen's"
        } else {
            "all three people's numbers"
        };
        println!(
            "  holding {who}: Victor {}",
            if got {
                "accepts the forgery"
            } else {
                "rejects the forgery"
            }
        );
        ok &= got == (held == 3);
    }
    if !ok {
        return Err("a check failed".into());
    }
    Ok(())
}

fn phase1(people: &[Person], checker: &mut Dice) -> Result<Powers, String> {
    let n = 256;
    let mut p = Powers::start(n);
    println!(
        "A three-person ceremony on BN254, for circuits of up to {n} rows"
    );
    println!(
        "  the start, s = alpha = beta = 1: {} + {} + {} + {} + 1 points",
        p.tau1.len(),
        p.tau2.len(),
        p.alpha1.len(),
        p.beta1.len()
    );
    let mut ok = true;
    for person in people {
        let t = Instant::now();
        let (next, rec): (Powers, Record) =
            cer::contribute(&p, &person.x, person.name);
        let pts = next.tau1.len() + next.tau2.len() + 2 * next.alpha1.len() + 1;
        println!(
            "{}: three secret numbers (seeded, so the run repeats), \
             {} points multiplied: {}",
            person.name,
            commas(pts),
            secs(t)
        );
        println!("  publishes the new list and [t]G2, [a]G2, [b]G2");
        let t = Instant::now();
        ok &= say(&cer::check_step(&p, &next, &rec));
        ok &= say(&cer::check_powers(&next, checker)?);
        println!("  checks: {}", secs(t));
        p = next;
    }
    println!("  [s]G1 after all three: {}", short(&p.tau1[1]));
    if !ok {
        return Err("a check failed".into());
    }
    Ok(p)
}

fn from_file(file: &str, checker: &mut Dice) -> Result<Powers, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let f = ptau::read(&bytes)?;
    println!(
        "Phase 1 from {}: 2^{} powers, {} records",
        file.rsplit('/').next().unwrap_or(file),
        f.power,
        f.records.len()
    );
    if !say(&cer::check_powers(&f.powers, checker)?) {
        return Err("the powers do not line up".into());
    }
    Ok(f.powers)
}

fn show_file(file: &str) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let f = ptau::read(&bytes)?;
    let name = file.rsplit('/').next().unwrap_or(file);
    println!("{name}: {} bytes", commas(bytes.len()));
    println!(
        "  header: power {} (up to {} rows), ceremonyPower {}",
        f.power,
        commas(1 << f.power),
        f.ceremony_power
    );
    let what = |k: u32| match k {
        1 => "header".to_string(),
        2 => format!("[s^i]G1, {} points of 64 bytes", f.powers.tau1.len()),
        3 => format!("[s^i]G2, {} points of 128 bytes", f.powers.tau2.len()),
        4 => format!("[alpha s^i]G1, {} points", f.powers.alpha1.len()),
        5 => format!("[beta s^i]G1, {} points", f.powers.beta1.len()),
        6 => "[beta]G2, 1 point".into(),
        7 => format!("{} contribution records", f.records.len()),
        12..=15 => "the same, made ready per circuit size".into(),
        _ => "unknown".into(),
    };
    let mut total = 12usize;
    println!("  sections (each with 12 bytes of kind and length):");
    for (k, len) in &f.sections {
        println!(
            "    {k:>2}  {:>9} bytes  {}",
            commas(*len as usize),
            what(*k)
        );
        total += 12 + *len as usize;
    }
    println!(
        "  12 bytes of file header + sections = {} bytes",
        commas(total)
    );
    // Montgomery form, little-endian: the first point is G1's (1, 2)
    let first = &bytes[(sec_start(&bytes, 2)?)..][..8];
    println!(
        "  the first G1 point's x as stored: {}... (little-endian, x·2^256)",
        hex(first)
    );
    let x = match &f.powers.tau1[0] {
        Point::At(x, _) => x.to_dec(),
        Point::Infinity => "O".into(),
    };
    println!("    read back: x = {x}");
    println!("  the records:");
    for (i, r) in f.records.iter().enumerate() {
        let who = r.name.clone().unwrap_or_else(|| "(no name)".into());
        let kind = match (r.kind, r.iterations_exp) {
            (1, Some(e)) => format!(", the random beacon (2^{e} hash rounds)"),
            (1, None) => ", the random beacon".into(),
            _ => String::new(),
        };
        println!(
            "    #{:<2} {who}{kind}: {} bytes, next hash {}...",
            i + 1,
            commas(r.bytes),
            hex(&r.next_challenge[..6])
        );
    }
    Ok(())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Where section `kind`'s bytes start (for showing raw bytes).
fn sec_start(b: &[u8], kind: u32) -> Result<usize, String> {
    let u32_at = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let mut at = 12;
    for _ in 0..u32_at(8) {
        let k = u32_at(at);
        let len = u64::from_le_bytes(b[at + 4..at + 12].try_into().unwrap());
        if k == kind {
            return Ok(at + 12);
        }
        at += 12 + len as usize;
    }
    Err(format!("no section {kind}"))
}

fn check_file(file: &str, f: &Flags) -> Result<(), String> {
    let mut checker = Dice::Seeded(Seeded::new(f.seed + 1));
    let t = Instant::now();
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let pt = ptau::read(&bytes)?;
    let name = file.rsplit('/').next().unwrap_or(file);
    println!(
        "{name}: 2^{} powers, {} records; read, every point on its curve: {}",
        pt.power,
        pt.records.len(),
        secs(t)
    );
    let t = Instant::now();
    println!("The powers (random weights, seeded, so the run repeats):");
    let mut ok = say(&cer::check_powers(&pt.powers, &mut checker)?);
    println!("  time: {}", secs(t));
    let t = Instant::now();
    println!("Each record's step, from the one before:");
    let one1 = Curve::bn254().g;
    let c = Curve::bn254();
    let one2 = g2::generator();
    let (mut prev_t, mut prev_b) = (one2.clone(), one2.clone());
    let mut linked = 0;
    let (mut g1s, mut g2s, mut ws) = (Vec::new(), Vec::new(), Vec::new());
    for r in &pt.records {
        // the person's key: g1_sx = x·g1_s, and the new [s]G2 must be the
        // old one times the same x: e(g1_sx, old) = e(g1_s, new). The
        // same for beta, mixed in with a random weight w.
        let w = cer::weight(&mut checker)?;
        let ok = pairing_check(&[
            (r.tau_g1_sx.clone(), prev_t.clone()),
            (c.neg(&r.tau_g1_s), r.tau2.clone()),
            (c.mul_fast(&w, &r.beta_g1_sx), prev_b.clone()),
            (c.neg(&c.mul_fast(&w, &r.beta_g1_s)), r.beta2.clone()),
        ]);
        linked += ok as usize;
        (prev_t, prev_b) = (r.tau2.clone(), r.beta2.clone());
        g1s.extend([r.tau1.clone(), r.beta1.clone()]);
        g2s.extend([r.tau2.clone(), r.beta2.clone()]);
        ws.extend([cer::weight(&mut checker)?, cer::weight(&mut checker)?]);
    }
    // all records at once: [s] and [beta] the same in G1 and G2
    let agree =
        cer::same(&cer::mix1(&g1s, &ws), &one2, &one1, &cer::mix2(&g2s, &ws));
    let k = pt.records.len();
    println!("    [s] and [beta] times the person's number: {linked} of {k}");
    println!(
        "    [s] and [beta] the same in G1 and G2, all {k} mixed: {}",
        yes(agree)
    );
    let last = pt.records.last().ok_or("no records")?;
    let p = &pt.powers;
    let ends = last.tau1 == p.tau1[1]
        && last.tau2 == p.tau2[1]
        && last.alpha1 == p.alpha1[0]
        && last.beta1 == p.beta1[0]
        && last.beta2 == p.beta2;
    println!(
        "    the last record's points are the file's powers: {}",
        yes(ends)
    );
    println!("  time: {}", secs(t));
    ok &= linked == k && agree && ends;
    if !ok {
        return Err("a check failed".into());
    }
    Ok(())
}
