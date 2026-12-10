//! Chapter 15's subcommands: `mum age vectors|rows|run|anatomy|mine`.
//! The library side is `babyjub.rs` (the curve), `eddsa.rs` (the
//! issuer's signature), `age.rs` (the card, the circuit, the door) and
//! `phase2.rs` (Groth16 keys from the Hermez file's prepared rows); the
//! proofs are chapter 10's Groth16 and chapter 13's PLONK.

use crate::plonk_cmd::{
    commas, kzg_from, name, read, secs, short, text, write,
};
use mum::age::{self, Credential, Door, Inputs, Screen};
use mum::babyjub as bj;
use mum::ceremony;
use mum::eddsa::{self, Signature};
use mum::groth16::{self, Dice};
use mum::json::Json;
use mum::keyfiles as kf;
use mum::phase2;
use mum::plonk::{self, Circuit, files, prove, verify};
use mum::ptau;
use mum::seeded::Seeded;
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum age vectors
  mum age rows
  mum age run FILE14.ptau FILE15.ptau OUTDIR [--seed S]
  mum age anatomy OUTDIR
  mum age mine YYYYMMDD NAME OUTDIR [--cutoff YYYYMMDD] [--seed S]";

/// Born before 11 December 2008: 18 or older on 10 December 2026.
pub const CUTOFF: u64 = 20081211;
/// Mia, who turned nineteen in March (chapter 1).
const MIA_BORN: u64 = 20070314;
/// Leo, her brother, seventeen.
const LEO_BORN: u64 = 20090302;

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (mut f, mut seed, mut cutoff) = (Vec::new(), 20261210, CUTOFF);
    let mut it = args.iter().skip(1);
    while let Some(a) = it.next() {
        let mut number = |what: &str| -> Result<u64, String> {
            let v = it.next().ok_or(format!("{what} needs a number"))?;
            v.parse().map_err(|_| format!("{what} needs a number"))
        };
        match a.as_str() {
            "--seed" => seed = number("--seed")?,
            "--cutoff" => cutoff = number("--cutoff")?,
            _ => f.push(a.clone()),
        }
    }
    match (args.first().map(String::as_str), f.len()) {
        (Some("vectors"), 0) => vectors(),
        (Some("rows"), 0) => rows(),
        (Some("run"), 3) => whole(&f[0], &f[1], &f[2], seed),
        (Some("anatomy"), 1) => anatomy(&f[0]),
        (Some("mine"), 3) => mine(&f[0], &f[1], &f[2], cutoff, seed),
        _ => Err(USAGE.into()),
    }
}

fn yes(ok: bool) -> &'static str {
    if ok { "yes" } else { "NO" }
}

fn vectors() -> Result<(), String> {
    println!("Baby Jubjub: {}·x^2 + y^2 = 1 + {}·x^2·y^2", bj::A, bj::D);
    println!("  on the circuit's clock, as ERC-2494 defines it");
    let b8 = bj::b8();
    println!("  B8 = 8·G = ({}, {})", short(&b8.x), short(&b8.y));
    println!("  G and B8 on the curve: {}", yes(bj::on_curve(&bj::g())));
    println!(
        "  l·B8 = (0, 1), the starting point: {}",
        yes(bj::mul(bj::l(), b8) == bj::Pt::zero())
    );
    println!("  l = {} ({} bits)", bj::l().to_dec(), bj::l().bits());
    let (a, m, sig) = vector();
    println!("EdDSA-Poseidon, circomlibjs test/eddsa.js and go-iden3-crypto:");
    println!("  A  = ({}, {})", short(&a.x), short(&a.y));
    println!("  M  = {}", m.to_dec());
    println!("  R8 = ({}, {})", short(&sig.r8.x), short(&sig.r8.y));
    println!("  S  = {}", short(&sig.s));
    let h = eddsa::challenge(&sig.r8, &a, &m);
    println!("  h = Poseidon(R8x, R8y, Ax, Ay, M) = {}", short(&h));
    let t = Instant::now();
    let left = bj::mul(&sig.s, b8);
    let right = bj::add(&sig.r8, &bj::mul(&h, &bj::mul(&n(8), &a)));
    println!("  [S]B8      = ({}, {})", short(&left.x), short(&left.y));
    println!(
        "  R8 + [8h]A = ({}, {})  same: {} ({})",
        short(&right.x),
        short(&right.y),
        yes(left == right),
        secs(t.elapsed().as_secs_f64())
    );
    let wrong = m.add(&n(1));
    println!(
        "  the same signature on M + 1: {}",
        if eddsa::verify(&a, &wrong, &sig) {
            "accepted"
        } else {
            "refused"
        }
    );
    Ok(())
}

/// The published test vector (numbers, copied as facts).
fn vector() -> (bj::Pt, Big, Signature) {
    let big = |s: &str| Big::parse(s).expect("decimal");
    let a = bj::Pt {
        x: big("13277427435165878497778222415993513565335242147425444199\
                013288855685581939618"),
        y: big("13622229784656158136036771217484571176836296686641868549\
                125388198837476602820"),
    };
    let sig = Signature {
        r8: bj::Pt {
            x: big("1138433617665685526897745748334553518038003635418810\
                    3142384839473266348197733"),
            y: big("1538348697208879728333777994132472440250146222552883\
                    6549661220478783371668959"),
        },
        s: big("1672775540645840396591609181675628451599263765380031905\
                495115170613215233181"),
    };
    (a, big("42649378395939397566720"), sig)
}

/// Mia's numbers: the issuer's secret, her card, her secret, the door's
/// nonces. Seeded, so every run prints the same.
pub(crate) struct World {
    issuer_secret: Big,
    mia: age::Wallet,
    pub(crate) leo: age::Wallet,
    pub(crate) nonces: [Big; 2],
}

pub(crate) fn world(seed: u64) -> Result<World, String> {
    let mut dice = Dice::Seeded(Seeded::new(seed));
    let k = groth16::clock();
    let issuer_secret = dice.hour(&eddsa::clock_l())?;
    let issuer = eddsa::public_key(&issuer_secret);
    let mut wallet = |born: u64, who: &str| -> Result<age::Wallet, String> {
        let holder_secret = dice.hour(&k)?;
        let card = Credential {
            birthdate: born,
            name_hash: age::name_hash(who),
            salt: dice.hour(&k)?,
            holder_id: age::holder_id(&holder_secret),
        };
        Ok(age::Wallet {
            sig: age::issue(&issuer_secret, &card),
            card,
            holder_secret,
            issuer: issuer.clone(),
        })
    };
    let mia = wallet(MIA_BORN, "Mia")?;
    let leo = wallet(LEO_BORN, "Leo")?;
    let nonces = [dice.hour(&k)?, dice.hour(&k)?];
    Ok(World {
        issuer_secret,
        mia,
        leo,
        nonces,
    })
}

pub(crate) fn inputs(w: &age::Wallet, cutoff: u64, nonce: &Big) -> Inputs {
    Inputs {
        issuer: w.issuer.clone(),
        cutoff,
        nonce: nonce.clone(),
        m: w.card.message3(),
        card: w.card.clone(),
        holder_secret: w.holder_secret.clone(),
        sig: w.sig.clone(),
    }
}

fn rows() -> Result<(), String> {
    let w = world(20261210)?;
    let mut v = inputs(&w.mia, CUTOFF, &w.nonces[0]);
    // steps 1 and 2 sign other messages: M itself, and the 3-field card
    let issuer = &w.issuer_secret;
    let steps = [
        (1, "the signature on a public M"),
        (2, "+ M = Poseidon(3 fields), born before"),
        (3, "+ holder secret, the door's nonce"),
    ];
    println!("mum's age circuit, step by step:");
    println!(
        "  step                                      R1CS rows  PLONK rows"
    );
    for (step, what) in steps {
        v.sig = match step {
            1 => eddsa::sign(issuer, &v.m),
            2 => eddsa::sign(issuer, &v.card.message3()),
            _ => w.mia.sig.clone(),
        };
        let b = age::circuit(step, &v);
        let bad = b.r1cs.failing(&b.values).len();
        let c = Circuit::new(&b.r1cs)?;
        println!(
            "  {step}. {what:<40} {:>6}     {:>6}{}",
            commas(b.r1cs.rows.len()),
            commas(c.layout.gates.len()),
            if bad == 0 { "" } else { "  (rows fail!)" }
        );
        if step == 3 {
            parts(&b);
            let g = groth16::with_public_rows(&b.r1cs).rows.len();
            let lg = phase2::log_for(g);
            let lp = plonk::rows_for(c.layout.gates.len());
            println!(
                "  Groth16: {} rows with the 5 public rows, padded to \
                 2^{lg} = {}",
                commas(g),
                commas(1 << lg)
            );
            println!(
                "  PLONK: {} rows, padded to 2^{lp} = {}",
                commas(c.layout.gates.len()),
                commas(1 << lp)
            );
        }
    }
    Ok(())
}

/// Step 3's rows, grouped by what they are for (by wire names).
fn parts(b: &mum::circuit::Builder) {
    let groups: [(&str, &[&str]); 8] = [
        (
            "S's bits, S below l",
            &["S[", "S<l", "S is below", "the bits of S"],
        ),
        ("[S]B8, fixed points", &["SB8."]),
        ("8·A, three doublings", &["A.dbl", "8A"]),
        ("h = Poseidon(R8, A, M)", &["h.r"]),
        (
            "h's bits, unique",
            &[
                "h[",
                "h.hi",
                "h.lo",
                "h.same",
                "h.both",
                "h is",
                "the bits of h",
            ],
        ),
        ("[h](8A), any point", &["h8A.", "R8+h8A", "SB8 = "]),
        ("M and the holder: Poseidon", &["M.r", "holder."]),
        (
            "born before, nonce",
            &["date", "d[", "the bits of d", "nonce", "the bits of date"],
        ),
    ];
    let mut counts = vec![0usize; groups.len()];
    let mut other = 0;
    for row in &b.r1cs.rows {
        let named = |(w, _): &(usize, Big)| b.r1cs.names[*w].clone();
        let mut label: Vec<String> = row.c.0.iter().map(named).collect();
        label.push(row.what.clone());
        let hit = groups.iter().position(|(_, keys)| {
            keys.iter().any(|k| label.iter().any(|l| l.starts_with(k)))
        });
        match hit {
            Some(i) => counts[i] += 1,
            None => other += 1,
        }
    }
    for ((what, _), c) in groups.iter().zip(&counts) {
        println!("       {what:<34} {:>6}", commas(*c));
    }
    if other > 0 {
        println!("       (other)                            {other:>6}");
    }
}

fn whole(p14: &str, p15: &str, out: &str, seed: u64) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{out}: {e}"))?;
    let w = world(seed)?;
    let k = groth16::clock();
    println!("The issuer: a secret number a, and the public key A = [a]B8");
    let a = &w.mia.issuer;
    println!("  A = ({}, {})", short(&a.x), short(&a.y));
    println!("The issuer signs Mia's card, born {MIA_BORN}:");
    let card = &w.mia.card;
    println!(
        "  nameHash {}, salt {}",
        short(&card.name_hash),
        short(&card.salt)
    );
    println!(
        "  holderId = Poseidon(her secret) = {}",
        short(&card.holder_id)
    );
    println!(
        "  M = Poseidon(birthdate, nameHash, salt, holderId) = {}",
        short(&card.message())
    );
    let s = &w.mia.sig;
    println!(
        "  signature: R8 = ({}, {}), S = {}",
        short(&s.r8.x),
        short(&s.r8.y),
        short(&s.s)
    );
    println!(
        "  the issuer's own check: {}",
        yes(eddsa::verify(a, &card.message(), s))
    );
    let v = inputs(&w.mia, CUTOFF, &w.nonces[0]);
    write(&format!("{out}/mia-input.json"), input_json(&v))?;

    // Groth16: phase 1 from the Hermez file, phase 2 by mum
    let b = age::circuit(3, &v);
    let r1cs = groth16::with_public_rows(&b.r1cs);
    let log = phase2::log_for(r1cs.rows.len());
    println!(
        "Groth16 keys: {} rows, n = 2^{log}, phase 1 from {}",
        commas(r1cs.rows.len()),
        name(p14)
    );
    let t = Instant::now();
    let bytes = read(p14)?;
    let pt = ptau::read(&bytes)?;
    let lag = ptau::lagrange(&bytes, log)?;
    println!(
        "  read the file's prepared rows ({})",
        secs(t.elapsed().as_secs_f64())
    );
    let t = Instant::now();
    let p = &pt.powers;
    let (pk, vk) =
        phase2::keys(&r1cs, &lag, &p.alpha1[0], &p.beta1[0], &p.beta2)?;
    let mut dice = Dice::Seeded(Seeded::new(seed + 100));
    let delta = dice.hour(&k)?;
    let (pk, vk) = ceremony::add_delta(&pk, &vk, &delta);
    println!(
        "  phase 2, each wire's pieces summed, one delta round ({})",
        secs(t.elapsed().as_secs_f64())
    );
    write(&format!("{out}/groth16-vk.json"), kf::vk_json(&vk))?;
    write(&format!("{out}/groth16-pk.bin"), kf::pk_bytes(&pk))?;

    println!("The door hands Mia a nonce: {}", short(&w.nonces[0]));
    println!("Mia's phone proves with Groth16:");
    let bad = b.r1cs.failing(&b.values).len();
    println!(
        "  circuit rows that hold: {} of {}",
        commas(b.r1cs.rows.len() - bad),
        commas(b.r1cs.rows.len())
    );
    let t = Instant::now();
    let masks = (dice.hour(&k)?, dice.hour(&k)?);
    let proof =
        phase2::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1), log)?;
    println!(
        "  proof: 2 · 64 + 128 = 256 bytes ({})",
        secs(t.elapsed().as_secs_f64())
    );
    let public = age::public3(a, CUTOFF, &w.nonces[0]);
    write(
        &format!("{out}/mia-groth16-proof.json"),
        kf::proof_json(&proof),
    )?;
    write(&format!("{out}/mia-public.json"), kf::public_json(&public))?;
    let door = Door {
        issuer: a.clone(),
        cutoff: CUTOFF,
        nonce: w.nonces[0].clone(),
    };
    let t = Instant::now();
    let verdict = check_groth16(&door, &vk, &public, &proof)?;
    println!(
        "  the door: {verdict} ({})",
        secs(t.elapsed().as_secs_f64())
    );

    // PLONK: the same circuit, the 2^15 file
    let t = Instant::now();
    let c = Circuit::new(&b.r1cs)?;
    let setup = kzg_from(p15)?;
    let pvk = plonk::setup(&c, &setup)?;
    write(&format!("{out}/plonk-vk.json"), files::vk_json(&pvk))?;
    println!(
        "PLONK key: {} rows, n = {}, from {} ({})",
        commas(c.layout.gates.len()),
        commas(c.domain.n),
        name(p15),
        secs(t.elapsed().as_secs_f64())
    );
    println!("Mia's phone proves with PLONK:");
    let t = Instant::now();
    let mut d = Dice::Seeded(Seeded::new(seed + 200));
    let mut quiet = |_: String| {};
    let (pp, ppub) =
        prove::prove(&c, &setup, &pvk, &b.values, &mut d, false, &mut quiet)?;
    println!(
        "  proof: 9 · 64 + 6 · 32 = 768 bytes ({})",
        secs(t.elapsed().as_secs_f64())
    );
    write(
        &format!("{out}/mia-plonk-proof.json"),
        files::proof_json(&pp),
    )?;
    let t = Instant::now();
    let ok =
        door.screen(&ppub) == Screen::Ok && verify::verify(&pvk, &ppub, &pp)?;
    println!(
        "  the door: {} ({})",
        if ok { "let in" } else { "refused" },
        secs(t.elapsed().as_secs_f64())
    );

    println!("Cheats (each tries to make a proof; the rows decide first):");
    let leo = inputs(&w.leo, CUTOFF, &w.nonces[0]);
    cheat("Leo, born 20090302, with his own real card", &leo);
    let mut edited = leo.clone();
    edited.card.birthdate = 20070302;
    cheat(
        "Leo edits his birth date to 20070302, keeps the signature",
        &edited,
    );
    let mut forged = leo.clone();
    forged.sig.s = k.add(&forged.sig.s, &n(1));
    cheat("Leo's card with a made-up signature (S + 1)", &forged);
    let mut thief = v.clone();
    thief.holder_secret = Dice::Seeded(Seeded::new(seed + 300)).hour(&k)?;
    cheat(
        "Mallory has Mia's card and signature, not her secret",
        &thief,
    );
    println!(
        "A replay: tomorrow the door gives a new nonce, {}",
        short(&w.nonces[1])
    );
    let tomorrow = Door {
        nonce: w.nonces[1].clone(),
        ..door
    };
    let verdict = check_groth16(&tomorrow, &vk, &public, &proof)?;
    println!("  Mallory shows Mia's proof from today: {verdict}");
    let mut swapped = public.clone();
    swapped[3] = w.nonces[1].clone();
    let verdict = check_groth16(&tomorrow, &vk, &swapped, &proof)?;
    println!("  the same proof, with tomorrow's nonce written in: {verdict}");
    Ok(())
}

fn check_groth16(
    door: &Door,
    vk: &groth16::VerifyingKey,
    public: &[Big],
    proof: &groth16::Proof,
) -> Result<String, String> {
    let s = door.screen(public);
    if s != Screen::Ok {
        return Ok(s.says().into());
    }
    Ok(if groth16::verify(vk, public, proof)? {
        "let in".into()
    } else {
        "refused: the proof does not check".into()
    })
}

fn cheat(what: &str, v: &Inputs) {
    let b = age::circuit(3, v);
    let bad = b.r1cs.failing(&b.values);
    let all = b.r1cs.rows.len();
    println!("  {what}:");
    println!(
        "    rows that hold: {} of {}",
        commas(all - bad.len()),
        commas(all)
    );
    if let Some(&i) = bad.first() {
        println!(
            "    first to fail: row {}, \"{}\"; no proof",
            commas(i + 1),
            b.r1cs.rows[i].what
        );
    }
}

fn input_json(v: &Inputs) -> String {
    let s = |b: &Big| Json::Str(b.to_dec());
    Json::Obj(vec![
        ("Ax".into(), s(&v.issuer.x)),
        ("Ay".into(), s(&v.issuer.y)),
        ("cutoff".into(), s(&n(v.cutoff))),
        ("nonce".into(), s(&v.nonce)),
        ("birthdate".into(), s(&n(v.card.birthdate))),
        ("nameHash".into(), s(&v.card.name_hash)),
        ("salt".into(), s(&v.card.salt)),
        ("holderSecret".into(), s(&v.holder_secret)),
        ("R8x".into(), s(&v.sig.r8.x)),
        ("R8y".into(), s(&v.sig.r8.y)),
        ("S".into(), s(&v.sig.s)),
    ])
    .write()
}

fn anatomy(out: &str) -> Result<(), String> {
    let vk = kf::read_vk(&text(&format!("{out}/groth16-vk.json"))?)?;
    let public = kf::read_public(&text(&format!("{out}/mia-public.json"))?)?;
    let proof =
        kf::read_proof(&text(&format!("{out}/mia-groth16-proof.json"))?)?;
    println!("What the door receives: four public numbers and 256 bytes");
    let names = ["Ax", "Ay", "cutoff", "nonce"];
    for (nm, v) in names.iter().zip(&public) {
        println!("  {nm:<6} {:>4} bytes  {}", 32, short(v));
    }
    println!("  proof    64 bytes  A, a G1 point");
    println!("  proof   128 bytes  B, a G2 point");
    println!("  proof    64 bytes  C, a G1 point");
    println!("  in all: 4 · 32 + 256 = {} bytes", 4 * 32 + 256);
    println!(
        "Unchanged: the proof checks: {}",
        groth16::verify(&vk, &public, &proof)?
    );
    let k = groth16::clock();
    for (i, nm) in names.iter().enumerate() {
        let mut p = public.clone();
        p[i] = k.add(&p[i], &n(1));
        let ok = groth16::verify(&vk, &p, &proof)?;
        println!("  {nm} plus 1: the proof checks: {ok}");
    }
    let mut p2 = public.clone();
    p2[2] = n(20051211);
    println!(
        "  cutoff 20051211 (over 21): the proof checks: {}",
        groth16::verify(&vk, &p2, &proof)?
    );
    Ok(())
}

/// Your turn: a card for yourself, proved with the keys `run` saved.
fn mine(
    born: &str,
    who: &str,
    out: &str,
    cutoff: u64,
    seed: u64,
) -> Result<(), String> {
    let born: u64 = born.parse().map_err(|_| "the date as YYYYMMDD")?;
    if !(10000101..=99991231).contains(&born) {
        return Err("the date as YYYYMMDD, 8 digits".into());
    }
    let w = world(seed)?;
    let k = groth16::clock();
    let mut dice = Dice::Seeded(Seeded::new(born ^ seed));
    let secret = dice.hour(&k)?;
    let card = Credential {
        birthdate: born,
        name_hash: age::name_hash(who),
        salt: dice.hour(&k)?,
        holder_id: age::holder_id(&secret),
    };
    let sig = age::issue(&w.issuer_secret, &card);
    println!(
        "The issuer signs {who}'s card, born {born}: S = {}",
        short(&sig.s)
    );
    let wallet = age::Wallet {
        card,
        sig,
        holder_secret: secret,
        issuer: w.mia.issuer.clone(),
    };
    let nonce = dice.hour(&k)?;
    let v = inputs(&wallet, cutoff, &nonce);
    write(&format!("{out}/mine-input.json"), input_json(&v))?;
    let b = age::circuit(3, &v);
    let bad = b.r1cs.failing(&b.values);
    println!(
        "  rows that hold: {} of {}",
        commas(b.r1cs.rows.len() - bad.len()),
        commas(b.r1cs.rows.len())
    );
    if let Some(&i) = bad.first() {
        println!(
            "  row {} fails, \"{}\": no proof",
            commas(i + 1),
            b.r1cs.rows[i].what
        );
        return Ok(());
    }
    let pk = kf::read_pk(&read(&format!("{out}/groth16-pk.bin"))?)?;
    let r1cs = groth16::with_public_rows(&b.r1cs);
    let log = phase2::log_for(r1cs.rows.len());
    let t = Instant::now();
    let masks = (dice.hour(&k)?, dice.hour(&k)?);
    let proof =
        phase2::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1), log)?;
    println!(
        "  Groth16 proof, 256 bytes ({})",
        secs(t.elapsed().as_secs_f64())
    );
    let public = age::public3(&wallet.issuer, cutoff, &nonce);
    write(&format!("{out}/mine-proof.json"), kf::proof_json(&proof))?;
    write(&format!("{out}/mine-public.json"), kf::public_json(&public))?;
    println!("  written: {out}/mine-proof.json and mine-public.json");
    // the full path, so that the line runs as printed in a fresh terminal
    println!(
        "  check it: lab/node/node_modules/.bin/snarkjs groth16 verify {out}/groth16-vk.json {out}/mine-public.json {out}/mine-proof.json"
    );
    Ok(())
}
