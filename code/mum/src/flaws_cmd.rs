//! Chapter 16's subcommands: `mum flaws search|sudoku|leo|leak|weak`.
//! Each runs one failure from the chapter on the book's own circuits and
//! writes the proof files snarkjs reads; the chapter's scripts then ask
//! snarkjs. The library side is `flaws.rs` and the careless transcript in
//! `plonk::transcript::Hashing`.

use crate::age_cmd::{self, CUTOFF};
use crate::plonk_cmd::{commas, kzg_from, name, read, secs, short, write};
use mum::age::{self, Door, Screen};
use mum::ceremony;
use mum::circuit::{self, cell_name, read_grid};
use mum::flaws;
use mum::groth16::{self as g16, Dice, Waste};
use mum::keyfiles as kf;
use mum::phase2;
use mum::plonk::transcript::Hashing;
use mum::plonk::{self, Circuit, files, prove, verify};
use mum::ptau;
use mum::seeded::Seeded;
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum flaws search
  mum flaws sudoku OUTDIR
  mum flaws leo FILE14.ptau OUTDIR
  mum flaws leak OUTDIR
  mum flaws weak FILE08.ptau OUTDIR";

const SEED: u64 = 20261210;
const MINI: &str = include_str!("../../ch02-envelopes/mini.txt");
const MINI_PEGGY: &str = include_str!("../../ch02-envelopes/mini-peggy.txt");
const WRONG4: &str = include_str!("../../ch11-ceremony/wrong4.txt");

pub fn run(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["search"] => search(),
        ["sudoku", out] => sudoku(out),
        ["leo", p14, out] => leo(p14, out),
        ["leak", out] => leak(out),
        ["weak", p8, out] => weak(p8, out),
        _ => Err(USAGE.into()),
    }
}

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

fn mkdir(out: &str) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{out}: {e}"))
}

fn mini() -> Result<(Vec<u8>, Vec<u8>), String> {
    Ok((read_grid(MINI, 4)?, read_grid(MINI_PEGGY, 4)?))
}

fn numbers(cells: &[u8]) -> Vec<Big> {
    cells.iter().map(|&d| n(d as u64)).collect()
}

fn grid_line(cells: &[u8]) -> String {
    cells
        .chunks(4)
        .map(|r| {
            r.iter()
                .map(|&d| if d == 0 { '.' } else { (b'0' + d) as char })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// "rows that hold: a of b", and the first row that fails.
fn rows_line(b: &circuit::Builder) -> String {
    let rows = &b.r1cs.rows;
    let bad = b.r1cs.failing(&b.values);
    let held = format!(
        "{} of {} rows hold",
        commas(rows.len() - bad.len()),
        commas(rows.len())
    );
    match bad.first() {
        None => held,
        Some(&i) => {
            format!("{held}; row {} fails, \"{}\"", commas(i + 1), rows[i].what)
        }
    }
}

/// The second-witness search on chapter 5's "x fits in 2 bits".
fn search() -> Result<(), String> {
    println!(
        "\"x fits in 2 bits\" on the 17-hour clock: b[0] + 2·b[1] = x, \
         each bit 0 or 1"
    );
    println!(
        "  every x, b[0] and b[1] from 0 to 16: 17 · 17 · 17 = \
         4,913 tries"
    );
    for forget in [false, true] {
        let b = flaws::two_bits(0, forget);
        if forget {
            println!(
                "Without the row \"b[1] is 0 or 1\", {} rows:",
                b.r1cs.rows.len()
            );
        } else {
            println!("The full circuit, {} rows:", b.r1cs.rows.len());
        }
        let mut lines: Vec<(u64, Vec<String>)> = Vec::new();
        for x in 0..17 {
            let b = flaws::two_bits(x, forget);
            let found = flaws::witnesses(&b.r1cs, &[n(x)])?;
            let pairs = found
                .iter()
                .map(|w| format!("({}, {})", w[2].to_dec(), w[3].to_dec()))
                .collect();
            lines.push((x, pairs));
        }
        let accepted: Vec<&(u64, Vec<String>)> =
            lines.iter().filter(|(_, p)| !p.is_empty()).collect();
        let most = lines.iter().map(|(_, p)| p.len()).max().unwrap_or(0);
        println!(
            "  x with a witness: {} of 17; most witnesses for one x: {most}",
            accepted.len()
        );
        for (x, pairs) in lines.iter().filter(|(x, _)| [3, 5].contains(x)) {
            let say = if pairs.is_empty() {
                "none".to_string()
            } else {
                pairs.join(" and ")
            };
            println!("  x = {x}: (b[0], b[1]) = {say}");
        }
    }
    Ok(())
}

/// The mini Sudoku with one cell's "1 to 4" rows forgotten, and a grid
/// with that cell left empty, proved and checked.
fn sudoku(out: &str) -> Result<(), String> {
    mkdir(out)?;
    let (puzzle, peggy) = mini()?;
    let cell = 15; // r4c4: the puzzle leaves it empty
    let at = cell_name(4, cell);
    let mut hole = peggy.clone();
    hole[cell] = 0;
    println!("A wrong grid: Peggy's mini Sudoku with {at} left empty (0)");
    println!("  {}", grid_line(&hole));
    let full = circuit::sudoku(4, &puzzle, &hole);
    println!("The full circuit: {}", rows_line(&full));
    let mut b = full.clone();
    let gone = flaws::forget(&mut b, &format!("{at} holds 1 to 4"));
    println!(
        "The circuit with the {gone} rows \"{at} holds 1 to 4\" forgotten: {}",
        rows_line(&b)
    );
    let r1cs = g16::with_public_rows(&b.r1cs);
    let mut dice = Dice::Seeded(Seeded::new(SEED));
    let w = Waste::draw(&mut dice, r1cs.rows.len())?;
    let (pk, vk) = g16::setup(&r1cs, &w);
    let k = g16::clock();
    let masks = (dice.hour(&k)?, dice.hour(&k)?);
    let proof = g16::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1))?;
    let public = numbers(&puzzle);
    write(&format!("{out}/hole-vk.json"), kf::vk_json(&vk))?;
    write(&format!("{out}/hole-public.json"), kf::public_json(&public))?;
    write(&format!("{out}/hole-proof.json"), kf::proof_json(&proof))?;
    println!(
        "Groth16 for the forgetful circuit, seeded as in chapter 10: \
         256 bytes"
    );
    println!("  -> hole-vk.json, hole-public.json, hole-proof.json");
    let ok = g16::verify(&vk, &public, &proof)?;
    println!("Victor (mum): {}", if ok { "OK!" } else { "Invalid proof" });
    Ok(())
}

/// Chapter 15's wall, run: Leo's card through the age circuit with the
/// row "date < cutoff" forgotten, proved with Groth16 and let in.
fn leo(p14: &str, out: &str) -> Result<(), String> {
    mkdir(out)?;
    let w = age_cmd::world(SEED)?;
    let v = age_cmd::inputs(&w.leo, CUTOFF, &w.nonces[0]);
    println!(
        "Leo, 17, with his own real card, born {}",
        w.leo.card.birthdate
    );
    let full = age::circuit(3, &v);
    println!("  the full circuit: {}", rows_line(&full));
    let mut b = full;
    flaws::forget(&mut b, "date < cutoff");
    println!(
        "The same circuit with the row \"date < cutoff\" forgotten: {}",
        rows_line(&b)
    );
    let r1cs = g16::with_public_rows(&b.r1cs);
    let log = phase2::log_for(r1cs.rows.len());
    let t = Instant::now();
    let bytes = read(p14)?;
    let pt = ptau::read(&bytes)?;
    let lag = ptau::lagrange(&bytes, log)?;
    let p = &pt.powers;
    let (pk, vk) =
        phase2::keys(&r1cs, &lag, &p.alpha1[0], &p.beta1[0], &p.beta2)?;
    let k = g16::clock();
    let mut dice = Dice::Seeded(Seeded::new(SEED + 100));
    let delta = dice.hour(&k)?;
    let (pk, vk) = ceremony::add_delta(&pk, &vk, &delta);
    println!(
        "Groth16 keys for it, from {}, as in chapter 15 ({})",
        name(p14),
        secs(t.elapsed().as_secs_f64())
    );
    let t = Instant::now();
    let masks = (dice.hour(&k)?, dice.hour(&k)?);
    let proof =
        phase2::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1), log)?;
    println!(
        "Leo's phone proves: 256 bytes ({})",
        secs(t.elapsed().as_secs_f64())
    );
    let a = &w.leo.issuer;
    let public = age::public3(a, CUTOFF, &w.nonces[0]);
    write(&format!("{out}/leo-vk.json"), kf::vk_json(&vk))?;
    write(&format!("{out}/leo-public.json"), kf::public_json(&public))?;
    write(&format!("{out}/leo-proof.json"), kf::proof_json(&proof))?;
    println!("  -> leo-vk.json, leo-public.json, leo-proof.json");
    let door = Door {
        issuer: a.clone(),
        cutoff: CUTOFF,
        nonce: w.nonces[0].clone(),
    };
    let s = door.screen(&public);
    let ok = s == Screen::Ok && g16::verify(&vk, &public, &proof)?;
    println!(
        "The door: {}; the proof checks: {}",
        s.says(),
        if ok { "let in" } else { "refused" }
    );
    Ok(())
}

/// A setup that publishes one point too many, and the forger who needs
/// nothing else: Peggy's public proof becomes a proof of wrong4.txt.
fn leak(out: &str) -> Result<(), String> {
    mkdir(out)?;
    let (puzzle, peggy) = mini()?;
    let wrong = read_grid(WRONG4, 4)?;
    let b = circuit::sudoku(4, &puzzle, &peggy);
    let r1cs = g16::with_public_rows(&b.r1cs);
    let mut dice = Dice::Seeded(Seeded::new(SEED));
    let w = Waste::draw(&mut dice, r1cs.rows.len())?;
    let (pk, vk) = g16::setup(&r1cs, &w);
    // the one given in which the two puzzles differ, as a public wire
    let i = (0..16)
        .find(|&i| puzzle[i] != wrong[i])
        .ok_or("same puzzle")?;
    let extra = flaws::leaked_points(&w, &r1cs, &[i + 1]).remove(0);
    println!("A setup for the mini Sudoku that publishes one point too many");
    println!(
        "  the keys of chapter 10: {} public numbers, {} private ties",
        r1cs.public,
        pk.l1.len()
    );
    if let mum::curve::Point::At(x, y) = &extra {
        println!(
            "  and, by mistake, given {}'s tie over delta: ({}, {})",
            cell_name(4, i),
            short(x),
            short(y)
        );
    }
    println!("  then the waste is thrown away");
    let k = g16::clock();
    let masks = (dice.hour(&k)?, dice.hour(&k)?);
    let proof = g16::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1))?;
    let old = numbers(&puzzle);
    let ok = g16::verify(&vk, &old, &proof)?;
    println!(
        "Peggy proves her mini Sudoku and publishes the proof: Victor (mum): \
         {}",
        if ok { "OK!" } else { "Invalid proof" }
    );
    println!(
        "The forger: wrong4.txt has two 1s in row 1, so no solution: {}",
        grid_line(&wrong)
    );
    println!(
        "  he holds Peggy's proof and public numbers, and the extra point"
    );
    let new = numbers(&wrong);
    println!(
        "  only {} differs, {} -> {}: C moves back by {} times the extra point",
        cell_name(4, i),
        puzzle[i],
        wrong[i],
        wrong[i] - puzzle[i]
    );
    let mut leaked = vec![None; 16];
    leaked[i] = Some(extra);
    let forged = flaws::move_public(&proof, &leaked, &old, &new)?;
    write(&format!("{out}/leak-vk.json"), kf::vk_json(&vk))?;
    write(&format!("{out}/leak-public.json"), kf::public_json(&new))?;
    write(&format!("{out}/leak-proof.json"), kf::proof_json(&forged))?;
    println!("  -> leak-vk.json, leak-public.json, leak-proof.json");
    let ok = g16::verify(&vk, &new, &forged)?;
    println!(
        "Victor (mum), with the key of Peggy's real setup: {}",
        if ok { "OK!" } else { "Invalid proof" }
    );
    let stuck = flaws::move_public(&proof, &vec![None; 16], &old, &new);
    println!(
        "The same forger, from a setup without the extra point: {}",
        match stuck {
            Ok(_) => "a proof (this should not happen)".to_string(),
            Err(_) => format!("stuck, {} has no leaked point", cell_name(4, i)),
        }
    );
    Ok(())
}

/// PLONK with a careless transcript: a proof for a false public number,
/// accepted by the careless check and refused by the real one.
fn weak(p8: &str, out: &str) -> Result<(), String> {
    mkdir(out)?;
    let (puzzle, peggy) = mini()?;
    let b = circuit::sudoku(4, &puzzle, &peggy);
    let t = Instant::now();
    let c = Circuit::new(&b.r1cs)?;
    let setup = kzg_from(p8)?;
    let vk = plonk::setup(&c, &setup)?;
    println!(
        "PLONK for the mini Sudoku from {}: {} rows, n = {} ({})",
        name(p8),
        c.layout.gates.len(),
        c.domain.n,
        secs(t.elapsed().as_secs_f64())
    );
    let mut quiet = |_: String| {};
    let mut d = Dice::Seeded(Seeded::new(SEED + 200));
    let (pp, public) =
        prove::prove(&c, &setup, &vk, &b.values, &mut d, false, &mut quiet)?;
    let real = verify::verify(&vk, &public, &pp)?;
    println!(
        "Peggy's real proof, real transcript: Victor (mum): {}",
        if real { "OK!" } else { "Invalid proof" }
    );
    println!(
        "A careless transcript: beta = Keccak(the key's 8 points, A, B, C), \
         no public numbers"
    );
    let shift = n(5);
    let mut d = Dice::Seeded(Seeded::new(SEED + 300));
    let (forged, fake) = prove::forge_weak(
        &c, &setup, &vk, &b.values, &mut d, &shift, 0, &mut quiet,
    )?;
    println!(
        "The forger proves Peggy's puzzle, adds {} to T, and after xi moves \
         the first public number:",
        shift.to_dec()
    );
    let digits = fake[0].to_dec();
    println!(
        "  given r1c1: {} -> {}... ({} digits)",
        public[0].to_dec(),
        &digits[..8],
        digits.len()
    );
    write(&format!("{out}/weak-vk.json"), files::vk_json(&vk))?;
    write(&format!("{out}/weak-public.json"), kf::public_json(&fake))?;
    write(
        &format!("{out}/weak-proof.json"),
        files::proof_json(&forged),
    )?;
    println!("  -> weak-vk.json, weak-public.json, weak-proof.json");
    let careless =
        verify::verify_with(Hashing::LeavesOutPublic, &vk, &fake, &forged)?;
    let full = verify::verify(&vk, &fake, &forged)?;
    let say = |ok: bool| if ok { "OK!" } else { "Invalid proof" };
    println!("Victor, careless transcript: {}", say(careless));
    println!("Victor (mum), the real transcript: {}", say(full));
    Ok(())
}
