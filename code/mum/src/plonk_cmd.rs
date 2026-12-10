//! Chapter 13's subcommands: `mum plonk hand|setup|prove|verify|cheat|
//! anatomy`. The library side is `plonk/`; the setup file is read by
//! chapter 11's `ptau.rs` and used through chapter 12's `kzg.rs`.

use mum::circom;
use mum::circuit::clock254;
use mum::clock::Clock;
use mum::curve::{Curve, Point};
use mum::groth16::Dice;
use mum::keyfiles as kf;
use mum::kzg::Setup;
use mum::plonk::gates::{Kind, NONE};
use mum::plonk::{self, Circuit, files, prove, toy, verify};
use mum::ptau;
use mum::seeded::Seeded;
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum plonk hand
  mum plonk setup CIRCUIT.r1cs FILE.ptau VK.json
  mum plonk prove CIRCUIT.r1cs WITNESS.wtns FILE.ptau VK.json PROOF.json \
PUBLIC.json [--seed S]
  mum plonk verify VK.json PUBLIC.json PROOF.json [-v]
  mum plonk cheat CUBIC.r1cs FILE.ptau VK.json PROOF.json PUBLIC.json \
[--seed S]
  mum plonk anatomy VK.json PUBLIC.json PROOF.json [--flip N]";

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

pub(crate) fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

pub(crate) fn text(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

pub(crate) fn write(path: &str, data: impl AsRef<[u8]>) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{path}: {e}"))
}

pub(crate) fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub(crate) fn secs(s: f64) -> String {
    if s < 1.0 {
        format!("{:.0} ms", s * 1000.0)
    } else {
        format!("{s:.2} s")
    }
}

pub(crate) fn commas(v: usize) -> String {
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

pub(crate) fn short(b: &Big) -> String {
    let d = b.to_dec();
    if d.len() > 10 {
        format!("{}...", &d[..8])
    } else {
        d
    }
}

/// A number on the clock as a small signed one: r - 1 is -1.
fn signed(k: &Clock, v: &Big) -> String {
    let neg = k.sub(&Big::zero(), v);
    if neg.bits() < v.bits() {
        format!("-{}", neg.to_dec())
    } else {
        v.to_dec()
    }
}

/// `--seed S`, `-v` and `--flip N` after the file names.
struct Flags {
    seed: Option<u64>,
    verbose: bool,
    flip: Option<usize>,
}

fn flags(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        seed: None,
        verbose: false,
        flip: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-v" => f.verbose = true,
            "--seed" | "--flip" => {
                let v = it.next().ok_or(format!("{a} needs a number"))?;
                let k: u64 =
                    v.parse().map_err(|_| format!("{a} needs a number"))?;
                if a == "--seed" {
                    f.seed = Some(k);
                } else {
                    f.flip = Some(k as usize);
                }
            }
            _ => return Err(format!("unknown flag {a}")),
        }
    }
    Ok(f)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let a = |i: usize| args.get(i).map(String::as_str);
    let rest = |i: usize| flags(args.get(i..).unwrap_or(&[]));
    match (a(0), args.len()) {
        (Some("hand"), 1) => hand(),
        (Some("setup"), 4) => setup(&args[1..4]),
        (Some("prove"), k) if k >= 7 => prove_cmd(&args[1..7], &rest(7)?),
        (Some("verify"), k) if k >= 4 => {
            if verify_cmd(&args[1..4], &rest(4)?)? {
                Ok(())
            } else {
                std::process::exit(1) // an answer, not an error
            }
        }
        (Some("cheat"), k) if k >= 6 => cheat(&args[1..6], &rest(6)?),
        (Some("anatomy"), k) if k >= 4 => anatomy(&args[1..4], &rest(4)?),
        _ => Err(USAGE.to_string()),
    }
}

fn hand() -> Result<(), String> {
    // the rows in plain numbers: on BN254's clock nothing wraps
    let big = clock254();
    let l = toy::layout(&big);
    let cols = toy::columns(&big, 3, None);
    println!("PLONK rows by hand: x^3 + x + 5 = 35 (chapter 4's cubic), x = 3");
    println!(
        "  row   qL  qR  qO  qM  qC    a   b   c   qL·a + qR·b + qO·c + qM·a·b + qC"
    );
    for (i, g) in l.gates.iter().enumerate() {
        let q = [&g.ql, &g.qr, &g.qo, &g.qm, &g.qc].map(|v| signed(&big, v));
        let v = [0, 1, 2].map(|c| cols[c][i].to_dec());
        let sum = match i {
            0 => "35 - 35 (Victor's number) = 0".to_string(),
            3 => format!("{} + {} - {} + 5 = 0", v[0], v[1], v[2]),
            _ => format!("{} · {} - {} = 0", v[0], v[1], v[2]),
        };
        println!(
            "  {i}   {:>4}{:>4}{:>4}{:>4}{:>4}  {:>3} {:>3} {:>3}   {sum}",
            q[0], q[1], q[2], q[3], q[4], v[0], v[1], v[2]
        );
    }
    let k = toy::clock();
    let hours: Vec<String> = toy::hours().iter().map(Big::to_dec).collect();
    println!(
        "On the 17-hour clock, the rows sit at the powers of 4: {}",
        hours.join(", ")
    );
    println!("  4 · 13 = 52 = 3 · 17 + 1: four steps and back to 1");
    println!("  (x - 1)(x - 4)(x - 16)(x - 13) = x^4 + 16, which is x^4 - 1");
    let (seats, plan) = toy::seats_and_plan();
    let row = |v: &Vec<Big>| {
        v.iter()
            .map(|x| format!("{:>3}", x.to_dec()))
            .collect::<String>()
    };
    println!(
        "Seats: column a {}, b {}, c {}",
        row(&seats[0]),
        row(&seats[1]),
        row(&seats[2])
    );
    let tl = toy::layout(&k);
    let names = ["one", "out", "x", "x2", "x3"];
    for (w, places) in tl.copies().iter().enumerate() {
        if places.len() > 1 {
            let at: Vec<String> = places
                .iter()
                .map(|&(c, r)| {
                    format!(
                        "{}{r} (seat {})",
                        ["a", "b", "c"][c],
                        seats[c][r].to_dec()
                    )
                })
                .collect();
            println!("  {:<3} is in {}", names[w], at.join(", "));
        }
    }
    println!(
        "The plan, each place's next seat: a {}, b {}, c {}",
        row(&plan[0]),
        row(&plan[1]),
        row(&plan[2])
    );
    let show = |label: &str, cols: &[Vec<Big>; 3]| {
        println!("{label}");
        println!(
            "  places: a {}, b {}, c {}",
            row(&cols[0]),
            row(&cols[1]),
            row(&cols[2])
        );
        println!(
            "  with beta = {} and gamma = {}: value + {} · seat + {}",
            toy::BETA,
            toy::GAMMA,
            toy::BETA,
            toy::GAMMA
        );
        let steps = toy::running(cols, toy::BETA, toy::GAMMA);
        let mut z = n(1);
        let f = |v: &Big, s: &Big| {
            k.add(&k.add(v, &k.mul(&n(toy::BETA), s)), &n(toy::GAMMA))
        };
        for (i, s) in steps.iter().enumerate() {
            let top: Vec<String> = (0..3)
                .map(|c| f(&cols[c][i], &seats[c][i]).to_dec())
                .collect();
            let bot: Vec<String> = (0..3)
                .map(|c| f(&cols[c][i], &plan[c][i]).to_dec())
                .collect();
            println!(
                "  row {i}: top {} -> {}, bottom {} -> {}, product {} · {} / {} -> {}",
                top.join(" · "),
                s.own.to_dec(),
                bot.join(" · "),
                s.sent.to_dec(),
                z.to_dec(),
                s.own.to_dec(),
                s.sent.to_dec(),
                s.after.to_dec()
            );
            z = s.after.clone();
        }
        let (mut tops, mut bots) = (n(1), n(1));
        for s in &steps {
            tops = k.mul(&tops, &s.own);
            bots = k.mul(&bots, &s.sent);
        }
        println!(
            "  all tops {}, all bottoms {}: the running product ends at {}",
            tops.to_dec(),
            bots.to_dec(),
            z.to_dec()
        );
    };
    let honest = toy::columns(&k, 3, None);
    show("Peggy, x = 3 (on the clock 27 is 10 and 35 is 1):", &honest);
    let cheat = toy::columns(&k, 2, Some(22));
    let bad = tl.failing(&k, &cheat, &[n(35)]);
    println!("A cheat: x = 2, so x^3 + x + 5 = 15, not 35");
    println!(
        "  she writes 22 in row 3's b instead of 2: 2 · 2 = 4, 4 · 2 = 8, 8 + 22 - 35 + 5 = 0"
    );
    println!("  rows that hold: {} of 4", 4 - bad.len());
    show("The cheat's places (22 is 5 on the clock):", &cheat);
    let (zero, other) = toy::lucky_pairs(&cheat);
    println!(
        "Victor's 17 · 17 = 289 choices of beta and gamma, tried on the cheat:"
    );
    println!(
        "  beta = 0 (the seats drop out): {zero} of 17 bring her product back to 1"
    );
    println!("  any other beta: {other} of 272");
    Ok(())
}

fn load(path: &str) -> Result<circom::CircomR1cs, String> {
    let c = circom::read_r1cs(&read(path)?, name(path))?;
    if c.prime != plonk::clock().n {
        return Err(format!("{path}: not a circuit on BN254's r-hour clock"));
    }
    Ok(c)
}

pub(crate) fn kzg_from(path: &str) -> Result<Setup, String> {
    Setup::from_ptau(&ptau::read(&read(path)?)?)
}

fn setup(f: &[String]) -> Result<(), String> {
    let t = Instant::now();
    let cr = load(&f[0])?;
    let c = Circuit::new(&cr.r1cs)?;
    let l = &c.layout;
    println!(
        "PLONK setup for {}: {} R1CS rows, {} wires, {} public",
        name(&f[0]),
        commas(cr.r1cs.rows.len()),
        commas(cr.r1cs.wires()),
        l.public
    );
    println!(
        "  as PLONK rows: {} public + {} R1CS rows with a product + {} without \
         + {} additions = {}",
        commas(l.count(Kind::Public)),
        commas(l.count(Kind::Mul)),
        commas(l.count(Kind::Sum)),
        commas(l.count(Kind::Add)),
        commas(l.gates.len())
    );
    println!(
        "  rows padded to n = {} = 2^{}, at the powers of w = {}",
        commas(c.domain.n),
        c.domain.log,
        short(&c.domain.w)
    );
    let s = kzg_from(&f[1])?;
    println!(
        "  the setup file: {}, {} hidden powers (enough: {} needed)",
        name(&f[1]),
        commas(s.g1.len()),
        commas(c.domain.n + 6)
    );
    let vk = plonk::setup(&c, &s)?;
    println!(
        "  sealed: Qm, Ql, Qr, Qo, Qc (the switches) and S1, S2, S3 (the plan)"
    );
    println!("  no secret in it: the same circuit and file give the same key");
    write(&f[2], files::vk_json(&vk))?;
    println!(
        "  verification key: 8 points, [s]G2 and w -> {}",
        name(&f[2])
    );
    println!("  time: {}", secs(t.elapsed().as_secs_f64()));
    Ok(())
}

fn dice(fl: &Flags) -> Dice {
    match fl.seed {
        Some(s) => Dice::Seeded(Seeded::new(s)),
        None => Dice::System,
    }
}

fn prove_cmd(f: &[String], fl: &Flags) -> Result<(), String> {
    let t = Instant::now();
    let cr = load(&f[0])?;
    let (prime, witness) = circom::read_wtns(&read(&f[1])?, name(&f[1]))?;
    if prime != cr.prime || witness.len() != cr.wires {
        return Err(format!("{}: not a witness for {}", f[1], f[0]));
    }
    let c = Circuit::new(&cr.r1cs)?;
    let s = kzg_from(&f[2])?;
    let vk = files::read_vk(&text(&f[3])?)?;
    println!(
        "Peggy proves {} with {}: {} rows of PLONK, n = {}",
        name(&f[0]),
        name(&f[1]),
        commas(c.layout.gates.len()),
        commas(c.domain.n)
    );
    let mut d = dice(fl);
    println!(
        "  her random masks: {}",
        if fl.seed.is_some() {
            "seeded, so the run repeats"
        } else {
            "random"
        }
    );
    let mut last = Instant::now();
    let mut say = |line: String| {
        let tail = if line.starts_with("round") {
            format!(" ({})", secs(last.elapsed().as_secs_f64()))
        } else {
            String::new()
        };
        println!("  {line}{tail}");
        last = Instant::now();
    };
    let (proof, public) =
        prove::prove(&c, &s, &vk, &witness, &mut d, false, &mut say)?;
    write(&f[4], files::proof_json(&proof))?;
    write(&f[5], kf::public_json(&public))?;
    println!(
        "  proof: 9 points and 6 numbers, 768 bytes -> {}, {}",
        name(&f[4]),
        name(&f[5])
    );
    println!("  time: {}", secs(t.elapsed().as_secs_f64()));
    Ok(())
}

fn verify_cmd(f: &[String], fl: &Flags) -> Result<bool, String> {
    let t = Instant::now();
    let vk = files::read_vk(&text(&f[0])?)?;
    let public = kf::read_public(&text(&f[1])?)?;
    let proof = files::read_proof(&text(&f[2])?)?;
    println!(
        "Victor checks a PLONK proof: n = {} rows, {} public number{}",
        commas(1 << vk.power),
        public.len(),
        if public.len() == 1 { "" } else { "s" }
    );
    println!("  nine points on the curve, six numbers below r: yes");
    let (ok, w) = verify::work(&vk, &public, &proof)?;
    let ch = &w.ch;
    if fl.verbose {
        // the same lines, in the same form, as `snarkjs plonk verify -v`
        println!("beta: {}", ch.beta.to_hex());
        println!("gamma: {}", ch.gamma.to_hex());
        println!("alpha: {}", ch.alpha.to_hex());
        println!("xi: {}", ch.xi.to_hex());
        for v in &ch.v {
            println!("v: {}", v.to_hex());
        }
        println!("u: {}", ch.u.to_hex());
        for (i, l) in w.ls.iter().enumerate() {
            println!("L{}(xi)={}", i + 1, l.to_hex());
        }
        println!("PI(xi): {}", w.pi.to_hex());
        println!("r0: {}", w.r0.to_hex());
        for (label, p) in [("D", &w.d), ("F", &w.f), ("E", &w.e)] {
            if let Point::At(x, y) = p {
                println!("{label}: [ {}, {} ]", x.to_hex(), y.to_hex());
            }
        }
    } else {
        println!(
            "  from the hash: beta {}, gamma {}, alpha {}, xi {}, v {}, u {}",
            short(&ch.beta),
            short(&ch.gamma),
            short(&ch.alpha),
            short(&ch.xi),
            short(&ch.v[0]),
            short(&ch.u)
        );
    }
    println!("  two pairings, asked as one product equal to 1: {ok}");
    println!("{}", if ok { "OK!" } else { "Invalid proof" });
    println!("  time: {}", secs(t.elapsed().as_secs_f64()));
    Ok(ok)
}

/// The broken wire at full size, on circom's cubic: x = 2 in every place
/// of x but one, which holds 22.
fn cheat(f: &[String], fl: &Flags) -> Result<(), String> {
    let cr = load(&f[0])?;
    let c = Circuit::new(&cr.r1cs)?;
    let s = kzg_from(&f[1])?;
    let vk = files::read_vk(&text(&f[2])?)?;
    let k = plonk::clock();
    // circom's wires for the cubic: one, out, x, x2, x3
    let values = [1u64, 35, 2, 4, 8].map(n);
    let mut cols = c.layout.columns(&c.layout.values(&k, &values));
    let row = c
        .layout
        .gates
        .iter()
        .position(|g| g.kind == Kind::Sum)
        .ok_or("this is not the cubic: no row without a multiplication")?;
    let slot = c.layout.gates[row]
        .wires
        .iter()
        .position(|&w| w == 2 && w != NONE);
    let slot = slot.ok_or("this is not the cubic: x is not in its last row")?;
    cols[slot][row] = n(22);
    println!(
        "A cheat on the cubic at full size: x = 2, so x^3 + x + 5 = 15, not 35"
    );
    println!(
        "  she writes 2 in every place of x but one, and 22 there (row {row}, column {})",
        ["a", "b", "c"][slot]
    );
    let public = vec![n(35)];
    let mut d = dice(fl);
    let mut say = |line: String| {
        if !line.starts_with("round") {
            println!("  {line}");
        }
    };
    let refused = prove::prove_columns(
        &c,
        &s,
        &vk,
        cols.clone(),
        &public,
        &mut d,
        false,
        &mut say,
    );
    match refused {
        Err(e) => println!("  Peggy's own prover: {e}"),
        Ok(_) => return Err("the prover should have refused".into()),
    }
    let mut quiet = |_: String| {};
    let proof = prove::prove_columns(
        &c, &s, &vk, cols, &public, &mut d, true, &mut quiet,
    )?;
    write(&f[3], files::proof_json(&proof))?;
    write(&f[4], kf::public_json(&public))?;
    println!("  forced through anyway: {}, {}", name(&f[3]), name(&f[4]));
    let ok = verify::verify(&vk, &public, &proof)?;
    println!("Victor (mum): {}", if ok { "OK!" } else { "Invalid proof" });
    Ok(())
}

fn anatomy(f: &[String], fl: &Flags) -> Result<(), String> {
    let vk = files::read_vk(&text(&f[0])?)?;
    let public = kf::read_public(&text(&f[1])?)?;
    let proof = files::read_proof(&text(&f[2])?)?;
    let bytes = files::proof_bytes(&proof);
    let judge = |b: &[u8], public: &[Big]| -> String {
        let p = match files::proof_from_bytes(b) {
            Ok(p) => p,
            Err(e) => return format!("refused: {e}"),
        };
        match verify::verify(&vk, public, &p) {
            Ok(true) => "accepted".into(),
            Ok(false) => "points fine, the check fails: rejected".into(),
            Err(e) => format!("refused: {e}"),
        }
    };
    let part = |i: usize| -> &'static str {
        if i < 576 {
            files::POINTS[i / 64]
        } else {
            files::EVALS[(i - 576) / 32]
        }
    };
    if let Some(i) = fl.flip {
        if i >= 768 {
            return Err("--flip takes a byte from 0 to 767".into());
        }
        let mut b = bytes.clone();
        b[i] ^= 1;
        println!("byte {i} (in {}) changed: {}", part(i), judge(&b, &public));
        return Ok(());
    }
    let hex = |r: std::ops::Range<usize>| -> String {
        bytes[r].iter().map(|b| format!("{b:02x}")).collect()
    };
    println!("The proof as 768 bytes");
    for (i, name) in files::POINTS.iter().enumerate() {
        let at = 64 * i;
        println!(
            "  {name:<8} bytes {:>3}-{:<3}  x {}...  y {}...",
            at,
            at + 63,
            hex(at..at + 8),
            hex(at + 32..at + 40)
        );
    }
    for (i, name) in files::EVALS.iter().enumerate() {
        let at = 576 + 32 * i;
        println!(
            "  {name:<8} bytes {:>3}-{:<3}  {}...",
            at,
            at + 31,
            hex(at..at + 8)
        );
    }
    println!("  sizes: 9 points * 64 + 6 numbers * 32 = 576 + 192 = 768 bytes");
    println!("  x alone, one bit for y: 9 * 32 + 6 * 32 = 480 bytes");
    println!(
        "  public numbers: {} of 32 bytes; verification key: 8 points of 64, \
         one G2 point of 128, w of 32 = 672 bytes",
        public.len()
    );
    println!("Change one part and judge again:");
    let g = Curve::bn254();
    let k = plonk::clock();
    let mut cases: Vec<(String, Vec<u8>, Vec<Big>)> =
        vec![("nothing changed".into(), bytes.clone(), public.clone())];
    for (label, i) in [
        ("byte 31, the end of A's x", 31),
        ("byte 575, the end of Wxiw", 575),
    ] {
        let mut b = bytes.clone();
        b[i] ^= 1;
        cases.push((label.into(), b, public.clone()));
    }
    let mut b = bytes.clone();
    b[607] ^= 1;
    cases.push(("byte 607, the end of eval_a".into(), b, public.clone()));
    let with = |p: &plonk::Proof| files::proof_bytes(p);
    let mut p = proof.clone();
    p.evals[5] = k.add(&p.evals[5], &n(1));
    cases.push(("eval_zw plus 1".into(), with(&p), public.clone()));
    let mut p = proof.clone();
    p.t.swap(0, 1);
    cases.push(("T1 and T2 swapped".into(), with(&p), public.clone()));
    let mut p = proof.clone();
    p.wxi = g.neg(&p.wxi);
    cases.push((
        "Wxi replaced by its mirror".into(),
        with(&p),
        public.clone(),
    ));
    let mut pubs = public.clone();
    pubs[0] = k.add(&pubs[0], &n(1));
    cases.push(("public number 1 plus 1".into(), bytes.clone(), pubs));
    for (label, b, pubs) in &cases {
        println!("  {label:<30} {}", judge(b, pubs));
    }
    println!(
        "Every one of the 768 bytes changed in turn (its last bit flipped):"
    );
    let (mut refused, mut rejected, mut accepted) = (0, 0, 0);
    for i in 0..768 {
        let mut b = bytes.clone();
        b[i] ^= 1;
        let v = judge(&b, &public);
        if v.starts_with("refused") {
            refused += 1;
        } else if v == "accepted" {
            accepted += 1;
        } else {
            rejected += 1;
        }
    }
    println!(
        "  refused before any pairing: {refused}; rejected by the check: \
         {rejected}; accepted: {accepted}"
    );
    Ok(())
}
