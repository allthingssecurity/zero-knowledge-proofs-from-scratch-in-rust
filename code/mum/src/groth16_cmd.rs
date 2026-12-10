//! Chapter 10's subcommands: `mum groth16 ...`. The library side is
//! `groth16.rs` (setup, prove, verify, forge) and `keyfiles.rs` (snarkjs's
//! JSON and mum's own key file).

use mum::bn254::g2::{self, G2};
use mum::circom;
use mum::circuit::{self, clock254};
use mum::clock::Clock;
use mum::curve::{Curve, Point};
use mum::groth16::{self as g16, Dice, Proof, Waste};
use mum::keyfiles as kf;
use mum::seeded::Seeded;
use mum::toypairing::{Toy, Two, show, show_pt};
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum groth16 tiny|masks
  mum groth16 setup CIRCUIT.r1cs KEY.pk VK.json [--waste FILE] [--seed S]
  mum groth16 prove KEY.pk CIRCUIT.r1cs WITNESS.wtns PROOF.json \
PUBLIC.json [--seed S]
  mum groth16 verify VK.json PUBLIC.json PROOF.json
  mum groth16 forge WASTE CIRCUIT.r1cs PUBLIC.json|PUZZLE.txt PROOF.json \
PUBLIC.json [--seed S]
  mum groth16 anatomy VK.json PUBLIC.json PROOF.json [--flip N]";

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn text(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn write(path: &str, data: impl AsRef<[u8]>) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{path}: {e}"))
}

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn secs(t: Instant) -> String {
    let s = t.elapsed().as_secs_f64();
    if s < 1.0 {
        format!("{:.0} ms", s * 1000.0)
    } else {
        format!("{s:.2} s")
    }
}

/// "1,702"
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

fn short(b: &Big) -> String {
    let d = b.to_dec();
    if d.len() > 10 {
        format!("{}...", &d[..8])
    } else {
        d
    }
}

/// The flags after the file names: `--seed S` and `--waste FILE`.
fn flags(args: &[String]) -> Result<(Dice, Option<String>), String> {
    let (mut dice, mut waste) = (Dice::System, None);
    let mut it = args.iter();
    while let Some(f) = it.next() {
        let v = it.next().ok_or(format!("{f} needs a value"))?;
        match f.as_str() {
            "--seed" => {
                let s = v.parse().map_err(|_| "--seed needs a number")?;
                dice = Dice::Seeded(Seeded::new(s));
            }
            "--waste" => waste = Some(v.clone()),
            _ => return Err(format!("unknown flag {f}")),
        }
    }
    Ok((dice, waste))
}

fn seed_said(d: &Dice) -> &'static str {
    match d {
        Dice::System => "random",
        Dice::Seeded(_) => "seeded, so the run repeats",
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let a = |i: usize| args.get(i).map(String::as_str);
    match (a(0), args.len()) {
        (Some("tiny"), 1) => tiny(),
        (Some("masks"), 1) => masks(),
        (Some("setup"), k) if k >= 4 => setup(&args[1..4], &args[4..]),
        (Some("prove"), k) if k >= 6 => prove(&args[1..6], &args[6..]),
        (Some("verify"), 4) => {
            if verify(&args[1], &args[2], &args[3])? {
                Ok(())
            } else {
                std::process::exit(1) // an answer, not an error
            }
        }
        (Some("forge"), k) if k >= 6 => forge(&args[1..6], &args[6..]),
        (Some("anatomy"), 4) => anatomy(&args[1..4], None),
        (Some("anatomy"), 6) if args[4] == "--flip" => {
            let k = args[5].parse().map_err(|_| "--flip needs a number")?;
            anatomy(&args[1..4], Some(k))
        }
        _ => Err(USAGE.to_string()),
    }
}

fn load_circuit(path: &str) -> Result<circom::CircomR1cs, String> {
    let c = circom::read_r1cs(&read(path)?, name(path))?;
    if c.prime != *g2::r() {
        return Err(format!("{path}: not a circuit on BN254's r-hour clock"));
    }
    Ok(c)
}

fn setup(files: &[String], rest: &[String]) -> Result<(), String> {
    let (mut dice, keep) = flags(rest)?;
    let t = Instant::now();
    let c = load_circuit(&files[0])?;
    let r1cs = g16::with_public_rows(&c.r1cs);
    println!(
        "Groth16 setup for {}: {} rows, {} wires, {} public",
        name(&files[0]),
        commas(c.r1cs.rows.len()),
        commas(c.wires),
        c.r1cs.public
    );
    println!(
        "  plus \"wire j times 0 is 0\" for wire 0 and each public wire: \
         {} rows",
        commas(r1cs.rows.len())
    );
    let waste = Waste::draw(&mut dice, r1cs.rows.len())?;
    println!(
        "  the toxic waste s, alpha, beta, gamma, delta: {}",
        seed_said(&dice)
    );
    let (pk, vk) = g16::setup(&r1cs, &waste);
    let pkb = kf::pk_bytes(&pk);
    let g1s = 3 + pk.a1.len() + pk.b1.len() + pk.l1.len() + pk.h1.len();
    println!(
        "  proving key: {} G1 and {} G2 points, {} bytes -> {}",
        commas(g1s),
        commas(2 + pk.b2.len()),
        commas(pkb.len()),
        name(&files[1])
    );
    write(&files[1], &pkb)?;
    let vkj = kf::vk_json(&vk);
    println!(
        "  verification key: 4 points and {} IC points -> {}",
        vk.ic.len(),
        name(&files[2])
    );
    write(&files[2], &vkj)?;
    match keep {
        Some(f) => {
            write(&f, kf::waste_text(&waste))?;
            println!("  the waste: KEPT in {} (for the forgery)", name(&f));
        }
        None => println!("  the waste: thrown away"),
    }
    println!("  time: {}", secs(t));
    Ok(())
}

fn prove(files: &[String], rest: &[String]) -> Result<(), String> {
    let (mut dice, _) = flags(rest)?;
    let t = Instant::now();
    let pk = kf::read_pk(&read(&files[0])?)?;
    let c = load_circuit(&files[1])?;
    let r1cs = g16::with_public_rows(&c.r1cs);
    let (prime, w) = circom::read_wtns(&read(&files[2])?, name(&files[2]))?;
    if prime != c.prime || w.len() != c.wires {
        return Err(format!("{}: not a witness of this circuit", files[2]));
    }
    if pk.a1.len() != c.wires || pk.public != c.r1cs.public {
        return Err(format!("{}: not this circuit's key", files[0]));
    }
    let public = &w[1..=pk.public];
    let shown: Vec<String> = public.iter().take(4).map(short).collect();
    println!(
        "Peggy proves {} with {}: {} wires",
        name(&files[1]),
        name(&files[2]),
        commas(w.len()),
    );
    println!(
        "  {} public: {}{}",
        public.len(),
        shown.join(", "),
        if public.len() > 4 { ", ..." } else { "" }
    );
    let k = g16::clock();
    let (m, nn) = (dice.hour(&k)?, dice.hour(&k)?);
    println!("  her masks m and n: {}", seed_said(&dice));
    let proof = g16::prove(&pk, &r1cs, &w, (&m, &nn))?;
    write(&files[3], kf::proof_json(&proof))?;
    write(&files[4], kf::public_json(public))?;
    let g1 = Curve::bn254();
    let (Point::At(ax, _), Point::At(cx, _)) = (&proof.a, &proof.c) else {
        return Err("a point of the proof is O".into());
    };
    println!("  A: x = {}", short(ax));
    if let G2::At(bx, _) = &proof.b {
        println!("  B: x = {} + {}·i", short(&bx.a.0), short(&bx.b.0));
    }
    println!("  C: x = {}", short(cx));
    let size = g1.encode(&proof.a).len() + proof.b.encode().len() + 64;
    println!(
        "  proof: {size} bytes -> {}, {}",
        name(&files[3]),
        name(&files[4])
    );
    println!("  time: {}", secs(t));
    Ok(())
}

fn verify(vk: &str, public: &str, proof: &str) -> Result<bool, String> {
    let t = Instant::now();
    let vk = kf::read_vk(&text(vk)?)?;
    let public = kf::read_public(&text(public)?)?;
    let proof = kf::read_proof(&text(proof)?)?;
    println!(
        "Victor checks e(A, B) = e(alpha, beta) · e(public, gamma) \
         · e(C, delta)"
    );
    println!(
        "  points on their curves, B in G2, {} public number{} below r: yes",
        public.len(),
        if public.len() == 1 { "" } else { "s" }
    );
    let ok = g16::verify(&vk, &public, &proof)?;
    println!("  the four pairings, asked as one product equal to 1: {ok}");
    println!("{}", if ok { "OK!" } else { "Invalid proof" });
    println!("  time: {}", secs(t));
    Ok(ok)
}

/// A puzzle file (`.txt`, as chapter 1 writes one) as public numbers:
/// one per cell, 0 for an empty one.
fn public_from(path: &str) -> Result<Vec<Big>, String> {
    if path.ends_with(".txt") {
        let t = text(path)?;
        let cells = t
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|l| l.trim().len())
            .sum::<usize>();
        let size = if cells == 16 { 4 } else { 9 };
        let grid = circuit::read_grid(&t, size)?;
        Ok(grid.iter().map(|&d| n(d as u64)).collect())
    } else {
        kf::read_public(&text(path)?)
    }
}

fn forge(files: &[String], rest: &[String]) -> Result<(), String> {
    let (mut dice, _) = flags(rest)?;
    let t = Instant::now();
    let waste = kf::read_waste(&text(&files[0])?)?;
    let c = load_circuit(&files[1])?;
    let r1cs = g16::with_public_rows(&c.r1cs);
    let public = public_from(&files[2])?;
    println!(
        "The forger holds the waste ({}) and no witness at all",
        name(&files[0])
    );
    println!(
        "  claim: {} public numbers from {}",
        public.len(),
        name(&files[2])
    );
    println!("  A = [a]G1, B = [b]G2 for random a and b");
    println!(
        "  C = [(a·b - alpha·beta - public ties) / delta]G1: \
         solved in the open"
    );
    let proof = g16::forge(&waste, &r1cs, &public, &mut dice)?;
    write(&files[3], kf::proof_json(&proof))?;
    write(&files[4], kf::public_json(&public))?;
    println!(
        "  forged proof: 256 bytes -> {}, {}",
        name(&files[3]),
        name(&files[4])
    );
    println!("  time: {}", secs(t));
    Ok(())
}

/// The tiny run: chapter 6's cubic on chapter 8's 67-hour curve, every
/// number small enough to check with a pencil.
fn tiny() -> Result<(), String> {
    let toy = Toy::new(67).ok_or("the 67-hour curve")?;
    let k = Clock::new(n(17));
    let b = circuit::cubic(k.clone(), 3, 35);
    let (s, al, be, ga, de) = (5u64, 3u64, 2u64, 4u64, 6u64);
    let w = Waste {
        s: n(s),
        alpha: n(al),
        beta: n(be),
        gamma: n(ga),
        delta: n(de),
    };
    let u = |x: &Big| x.limbs().first().copied().unwrap_or(0);
    let pt = |x: u64| show_pt(toy.hide(x));
    let e = |x: u64, y: u64| toy.pairing(toy.hide(x), toy.hide(y));
    println!("Groth16 by hand: x^3 + x + 5 = 35 on the 67-hour curve");
    println!(
        "  P = {}; hidden numbers count on the 17-hour clock",
        show_pt(toy.base)
    );
    println!(
        "The waste: s = {s}, alpha = {al}, beta = {be}, gamma = {ga}, \
         delta = {de}"
    );
    let o = g16::open_proof(&w, &b.r1cs, &b.values, (&n(1), &n(2)), &k);
    println!("  each wire's curves at s = 5 (chapter 6), and its tie:");
    println!("    wire  value  A_j(5)  B_j(5)  C_j(5)  tie = 2A + 3B + C");
    for (j, at) in o.at.iter().enumerate() {
        println!(
            "    {:<4}  {:>5}  {:>6}  {:>6}  {:>6}  {:>4}",
            b.r1cs.names[j],
            u(&b.values[j]),
            u(&at[0]),
            u(&at[1]),
            u(&at[2]),
            u(&w.tie(at, &k))
        );
    }
    let z = u(&o.z);
    println!("  Z(5) = 4 * 3 * 2 = 24 -> {z}");
    println!(
        "  hidden for everyone: [alpha]P = {}, [beta]P = {},",
        pt(al),
        pt(be)
    );
    println!("    [gamma]P = {}, [delta]P = {}", pt(ga), pt(de));
    let [a5, b5, c5, h5] = o.curves.clone().map(|x| u(&x));
    let (a, bb, c, public, private) =
        (u(&o.a), u(&o.b), u(&o.c), u(&o.public), u(&o.private));
    println!("Peggy, x = 3, masks m = 1, n = 2");
    println!("  her curves at s (chapter 8): A {a5}, B {b5}, C {c5}, H {h5}");
    println!(
        "  A = alpha + A(5) + m * delta = {al} + {a5} + {de} = {} -> {a}: {}",
        al + a5 + de,
        pt(a)
    );
    println!(
        "  B = beta + B(5) + n * delta = {be} + {b5} + {} = {} -> {bb}: {}",
        2 * de,
        be + b5 + 2 * de,
        pt(bb)
    );
    println!(
        "  C = private + n * A + m * B - m * n * delta \
         = {private} + {} + {bb} - {} -> {c}: {}",
        2 * a,
        2 * de,
        pt(c)
    );
    println!(
        "  the public part, (tie of one + 35 * tie of out) / gamma: {public}"
    );
    println!(
        "Victor: e(A, B) = e(alpha, beta) * e(public, gamma) * e(C, delta)"
    );
    let left = e(a, bb);
    println!(
        "  left:  e([{a}]P, [{bb}]P) = {}   ({a} * {bb} = {} -> {} notches)",
        show(left),
        a * bb,
        a * bb % 17
    );
    let mut right = Two::ONE;
    let mut notches = 0;
    for (x, y) in [(al, be), (public, ga), (c, de)] {
        let v = e(x, y);
        right = right.mul(v, toy.p);
        notches += x * y;
        println!(
            "  e([{x}]P, [{y}]P) = {:<9} ({x} * {y} = {} notches)",
            show(v),
            x * y
        );
    }
    println!(
        "  right: their product = {}   ({notches} notches -> {})",
        show(right),
        notches % 17
    );
    let said = if left == right {
        "equal: accepted"
    } else {
        "different: refused"
    };
    println!("  {said}");
    // Chapter 8's cheat: [2]P, [3]P and [6]P, made without any curve
    let cheat = e(2, 3);
    let mut rc = Two::ONE;
    for (x, y) in [(al, be), (public, ga), (6, de)] {
        rc = rc.mul(e(x, y), toy.p);
    }
    let rn = al * be + public * ga + 6 * de;
    println!("Chapter 8's cheat sends A = [2]P, B = [3]P, C = [6]P");
    println!("  left {} (2 * 3 = 6 notches)", show(cheat));
    println!(
        "  right {} ({} + {} + {} = {rn} -> {} notches): {}",
        show(rc),
        al * be,
        public * ga,
        6 * de,
        rn % 17,
        if cheat == rc {
            "accepted"
        } else {
            "different: refused"
        }
    );
    // Every mask pair, against the simulator's proofs from the waste
    let mut peggy = Vec::new();
    for m in 0..17 {
        for nn in 0..17 {
            let o =
                g16::open_proof(&w, &b.r1cs, &b.values, (&n(m), &n(nn)), &k);
            peggy.push((u(&o.a), u(&o.b), u(&o.c)));
        }
    }
    let one_over_delta = mum::toypairing::inv_hour(de, 17).ok_or("delta")?;
    let mut sim = Vec::new();
    for x in 0..17u64 {
        for y in 0..17u64 {
            // C = (a·b - alpha·beta - public·gamma) / delta
            let top = (x * y + 2 * 17 * 17 - al * be - public * ga) % 17;
            sim.push((x, y, top * one_over_delta % 17));
        }
    }
    peggy.sort();
    sim.sort();
    println!("Peggy's proofs, one per mask pair (m, n): {}", peggy.len());
    println!(
        "The simulator's proofs, from the waste and no x, one per (a, b): {}",
        sim.len()
    );
    println!("  the same {} proofs: {}", peggy.len(), peggy == sim);
    Ok(())
}

/// Masks at full size: the cubic on BN254. Without masks, Victor guesses
/// x from the proving key; with them, the guesses find nothing.
fn masks() -> Result<(), String> {
    let c = circuit::cubic(clock254(), 3, 35);
    let r1cs = g16::with_public_rows(&c.r1cs);
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let waste = Waste::draw(&mut dice, r1cs.rows.len())?;
    let (pk, vk) = g16::setup(&r1cs, &waste);
    let g1 = Curve::bn254();
    let x_of = |p: &Point| match p {
        Point::At(x, _) => short(x),
        Point::Infinity => "O".into(),
    };
    println!("Masks at full size: x^3 + x + 5 = 35 on BN254, Peggy's x = 3");
    let zero = Big::zero();
    let mut proofs: Vec<(String, Proof)> = Vec::new();
    for label in ["no masks", "no masks, again"] {
        let p = g16::prove(&pk, &r1cs, &c.values, (&zero, &zero))?;
        proofs.push((label.into(), p));
    }
    for label in ["masks", "masks, again"] {
        let k = g16::clock();
        let (m, nn) = (dice.hour(&k)?, dice.hour(&k)?);
        let p = g16::prove(&pk, &r1cs, &c.values, (&m, &nn))?;
        proofs.push((label.into(), p));
    }
    for (label, p) in &proofs {
        let ok = g16::verify(&vk, &[n(35)], p)?;
        println!(
            "  {label:<16} A's x = {}  C's x = {}  verifies: {ok}",
            x_of(&p.a),
            x_of(&p.c)
        );
    }
    println!("Victor guesses x = 0, 1, ..., 20 with the proving key's pieces:");
    println!("  his A for a guess: [alpha]G1 + sum of w_j * [A_j(s)]G1");
    for (label, p) in [&proofs[0], &proofs[2]] {
        let mut found = Vec::new();
        for x in 0..=20u64 {
            let guess = circuit::cubic(clock254(), x, 35);
            let mine = g1.add(&pk.alpha1, &g16::sum1(&pk.a1, &guess.values));
            if mine == p.a {
                found.push(x.to_string());
            }
        }
        println!(
            "  against the proof with {label}: {}",
            if found.is_empty() {
                "no guess matches".to_string()
            } else {
                format!("x = {} matches", found.join(", "))
            }
        );
    }
    Ok(())
}

/// The proof laid out as bytes, and what each check says when one part
/// changes.
fn anatomy(files: &[String], flip: Option<usize>) -> Result<(), String> {
    let vk = kf::read_vk(&text(&files[0])?)?;
    let public = kf::read_public(&text(&files[1])?)?;
    let proof = kf::read_proof(&text(&files[2])?)?;
    let g1 = Curve::bn254();
    let mut bytes = g1.encode(&proof.a).to_vec();
    bytes.extend_from_slice(&proof.b.encode());
    bytes.extend_from_slice(&g1.encode(&proof.c));
    // Read 256 bytes back as Victor would: each point checked, then the
    // pairing check. The answer in words.
    let judge = |b: &[u8], public: &[Big]| -> String {
        let a: &[u8; 64] = b[..64].try_into().expect("64");
        let c: &[u8; 64] = b[192..].try_into().expect("64");
        let a = match g1.decode(a) {
            Ok(p) => p,
            Err(e) => return format!("refused: A {e}"),
        };
        let bb = match G2::decode(&b[64..192]) {
            Ok(q) => q,
            Err(e) => return format!("refused: B {e}"),
        };
        let c = match g1.decode(c) {
            Ok(p) => p,
            Err(e) => return format!("refused: C {e}"),
        };
        match g16::verify(&vk, public, &Proof { a, b: bb, c }) {
            Ok(true) => "accepted".into(),
            Ok(false) => "points fine, the check fails: rejected".into(),
            Err(e) => format!("refused: {e}"),
        }
    };
    if let Some(i) = flip {
        if i >= 256 {
            return Err("--flip takes a byte from 0 to 255".into());
        }
        let mut b = bytes.clone();
        b[i] ^= 1;
        let part = match i {
            0..64 => "A",
            64..192 => "B",
            _ => "C",
        };
        println!("byte {i} (in {part}) changed: {}", judge(&b, &public));
        return Ok(());
    }
    let hex = |r: std::ops::Range<usize>| -> String {
        bytes[r].iter().map(|b| format!("{b:02x}")).collect()
    };
    println!("The proof as 256 bytes (EIP-197's layout)");
    println!(
        "  A  bytes   0-63    x {}...  y {}...",
        hex(0..8),
        hex(32..40)
    );
    println!(
        "  B  bytes  64-191   x {}... {}...",
        hex(64..72),
        hex(96..104)
    );
    println!(
        "                     y {}... {}...",
        hex(128..136),
        hex(160..168)
    );
    println!(
        "  C  bytes 192-255   x {}...  y {}...",
        hex(192..200),
        hex(224..232)
    );
    println!("  sizes: A 64 + B 128 + C 64 = 256 bytes");
    println!("  x alone, one bit for y: 32 + 64 + 32 = 128 bytes");
    println!(
        "  public numbers: {} of 32 bytes; verification key: {} bytes",
        public.len(),
        commas(64 + 3 * 128 + 64 * vk.ic.len())
    );
    println!("Change one part and judge again:");
    println!(
        "  nothing changed                {}",
        judge(&bytes, &public)
    );
    for (what, i) in [
        ("byte 31 of A (end of x)", 31),
        ("byte 95 of B (x's i part)", 95),
        ("byte 255 of C (end of y)", 255),
    ] {
        let mut b = bytes.clone();
        b[i] ^= 1;
        println!("  {what:<30} {}", judge(&b, &public));
    }
    let mut b = bytes.clone();
    let ny = g1.encode(&g1.neg(&proof.a));
    b[..64].copy_from_slice(&ny);
    println!(
        "  {:<30} {}",
        "A replaced by its mirror, -A",
        judge(&b, &public)
    );
    let mut b = bytes.clone();
    let (x0, x1) = (b[64..96].to_vec(), b[96..128].to_vec());
    b[64..96].copy_from_slice(&x1);
    b[96..128].copy_from_slice(&x0);
    println!("  {:<30} {}", "B's two x parts swapped", judge(&b, &public));
    let mut b = bytes.clone();
    let c2 = g1.add(&proof.c, &g1.g);
    b[192..].copy_from_slice(&g1.encode(&c2));
    println!("  {:<30} {}", "C + G1, a fine point", judge(&b, &public));
    let mut other = public.clone();
    other[0] = other[0].add(&n(1));
    println!(
        "  {:<30} {}",
        format!(
            "public number 1: {} -> {}",
            short(&public[0]),
            short(&other[0])
        ),
        judge(&bytes, &other)
    );
    let mut counts = [0usize; 3];
    for i in 0..256 {
        let mut b = bytes.clone();
        b[i] ^= 1;
        let said = judge(&b, &public);
        let slot = if said.starts_with("refused") {
            0
        } else if said == "accepted" {
            2
        } else {
            1
        };
        counts[slot] += 1;
    }
    println!(
        "Every one of the 256 bytes changed in turn (its last bit flipped):"
    );
    println!(
        "  refused before any pairing: {}; rejected by the check: {}; \
         accepted: {}",
        counts[0], counts[1], counts[2]
    );
    Ok(())
}
