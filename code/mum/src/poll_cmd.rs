//! Chapter 14's subcommands: `mum poll hand|poseidon|rows|run|anatomy`.
//! The library side is `merkle.rs` (the tree, the stub, the circuit),
//! `poseidon.rs` (the hash) and `poll.rs` (Victor's ballot box); the proofs
//! are chapter 13's PLONK.

use crate::plonk_cmd::{commas, kzg_from, name, secs, short, text, write};
use mum::groth16::Dice;
use mum::json::Json;
use mum::keyfiles as kf;
use mum::merkle::{self, Ballot, Path, Tree, toy};
use mum::plonk::{self, Circuit, files, gates, prove, verify};
use mum::poll::{BallotBox, Verdict};
use mum::poseidon;
use mum::seeded::Seeded;
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum poll hand
  mum poll poseidon POSEIDON_VECTORS.js
  mum poll rows
  mum poll run FILE.ptau OUTDIR [--seed S]
  mum poll anatomy OUTDIR";

/// The Sudoku club: eight members. Peggy is the fifth (number 4).
const MEMBERS: [&str; 8] =
    ["Ana", "Ben", "Cleo", "Dev", "Peggy", "Femi", "Gus", "Hana"];
/// Their secrets in the toy, on the 17-hour clock.
const TOY_SECRETS: [u64; 8] = [1, 4, 13, 15, 3, 12, 5, 6];
const PEGGY: usize = 4;
/// The club's third poll: "Move puzzle night to Thursday?"
const POLL: u64 = 3;

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (mut f, mut seed) = (Vec::new(), 20261210);
    let mut it = args.iter().skip(1);
    while let Some(a) = it.next() {
        if a == "--seed" {
            let v = it.next().ok_or("--seed needs a number")?;
            seed = v.parse().map_err(|_| "--seed needs a number")?;
        } else {
            f.push(a.clone());
        }
    }
    match (args.first().map(String::as_str), f.len()) {
        (Some("hand"), 0) => {
            hand();
            Ok(())
        }
        (Some("poseidon"), 1) => vectors(&f[0]),
        (Some("rows"), 0) => rows(),
        (Some("run"), 2) => poll(&f[0], &f[1], seed),
        (Some("anatomy"), 1) => anatomy(&f[0]),
        _ => Err(USAGE.into()),
    }
}

/// One toy hash with every step: h(a, b) = 3·a + 5·b + 7 = N -> N mod 17.
fn toy_steps(a: u64, b: u64) -> String {
    let big = 3 * a + 5 * b + 7;
    let r = big % 17;
    if big < 17 {
        format!("h({a}, {b}) = {big}")
    } else {
        format!("h({a}, {b}) = {big} = {} · 17 + {r} -> {r}", big / 17)
    }
}

fn hand() {
    let h = |a: &u64, b: &u64| toy(*a, *b);
    println!("The toy hash on the 17-hour clock: h(a, b) = 3 · a + 5 · b + 7");
    println!("Eight members; each leaf is h(secret, 0):");
    let leaves: Vec<u64> = TOY_SECRETS.iter().map(|&s| toy(s, 0)).collect();
    for (m, &s) in MEMBERS.iter().zip(&TOY_SECRETS) {
        println!("  {m:<6} secret {s:>2}   leaf {}", toy_steps(s, 0));
    }
    let t = Tree::build(leaves.clone(), h);
    for (i, level) in t.levels.iter().enumerate().skip(1) {
        println!("Level {i}:");
        for pair in t.levels[i - 1].chunks(2) {
            println!("  {}", toy_steps(pair[0], pair[1]));
        }
        let _ = level;
    }
    println!("The root: {}", t.root());
    let p = t.path(PEGGY);
    println!("Peggy's path (leaf {PEGGY}, counting from 0):");
    let mut cur = leaves[PEGGY];
    for (lv, (nb, &right)) in p.neighbours.iter().zip(&p.right).enumerate() {
        let (a, b) = if right { (*nb, cur) } else { (cur, *nb) };
        let side = if right { "right" } else { "left " };
        let next = toy(a, b);
        println!(
            "  level {lv}: hers {cur:>2}, neighbour {nb:>2}, she is on the \
             {side}: {}",
            toy_steps(a, b)
        );
        cur = next;
    }
    println!("  she lands on {cur}: the root is {}: yes", t.root());
    let mallory = toy(7, 0);
    let mut m = mallory;
    let mut trail = vec![m];
    for (nb, &right) in p.neighbours.iter().zip(&p.right) {
        m = if right { toy(*nb, m) } else { toy(m, *nb) };
        trail.push(m);
    }
    let trail: Vec<String> = trail.iter().map(u64::to_string).collect();
    println!(
        "Mallory, secret 7, leaf {}, with Peggy's path: {}: not {}",
        toy_steps(7, 0),
        trail.join(" -> "),
        t.root()
    );
    let forged = Path {
        neighbours: vec![9, 3, 14],
        right: vec![false, false, true],
    };
    let landed = merkle::climb(&mallory, &forged, h);
    println!(
        "Mallory runs the toy backwards and invents the path 9, 3, 14: she \
         lands on {landed}"
    );
    println!("Stubs: h(secret, poll)");
    for (who, s, poll) in [("Peggy", 3, 3), ("Peggy", 3, 3), ("Ana", 1, 3)] {
        println!("  {who:<5} in poll {poll}: {}", toy_steps(s, poll));
    }
    println!("  Peggy in poll 4: {}", toy_steps(3, 4));
}

/// circomlib's test file: each `poseidon([...])` and the `F.e("...")`
/// asserted for it a line later.
fn read_vectors(js: &str) -> Vec<(Vec<Big>, Big)> {
    let mut out = Vec::new();
    let mut ins: Option<Vec<Big>> = None;
    for line in js.lines() {
        if let Some(i) = line.find("= poseidon([") {
            let rest = &line[i + 12..];
            let list = &rest[..rest.find(']').unwrap_or(0)];
            ins = list.split(',').map(|v| Big::parse(v.trim()).ok()).collect();
        } else if let (Some(i), true) = (line.find("F.e(\""), ins.is_some()) {
            let rest = &line[i + 5..];
            if let Ok(want) = Big::parse(&rest[..rest.find('"').unwrap_or(0)]) {
                out.push((ins.take().unwrap_or_default(), want));
            }
        }
    }
    out
}

fn vectors(path: &str) -> Result<(), String> {
    let p = poseidon::params(3);
    println!(
        "Poseidon for two inputs: t = 3 numbers of state, {} full rounds and \
         {} partial, {} fifth powers",
        poseidon::FULL,
        p.partial,
        poseidon::FULL * 3 + p.partial
    );
    println!(
        "  made by Grain: {} round constants and a 3 · 3 table",
        p.c.len()
    );
    println!("  the first constant: {}...", &p.c[0].to_hex()[..16]);
    println!(
        "  the table's first number: {}...",
        &p.m[0][0].to_hex()[..16]
    );
    let cases = read_vectors(&text(path)?);
    if cases.is_empty() {
        return Err(format!("{path}: no poseidon([...]) test values found"));
    }
    println!("circomlib's test values ({}):", name(path));
    let mut right = 0;
    for (ins, want) in &cases {
        let t = Instant::now();
        let got = poseidon::hash(ins);
        let us = t.elapsed().as_secs_f64();
        let list: Vec<String> = ins.iter().map(Big::to_dec).collect();
        let ok = got == *want;
        right += ok as usize;
        println!(
            "  Poseidon([{}]) = {} {} ({})",
            list.join(", "),
            short(&got),
            if ok { "same" } else { "DIFFERENT" },
            micro(us)
        );
    }
    println!("{right} of {} the same", cases.len());
    if right != cases.len() {
        return Err("a test value differs".into());
    }
    Ok(())
}

fn micro(s: f64) -> String {
    if s < 0.001 {
        format!("{:.0} us", s * 1e6)
    } else {
        secs(s)
    }
}

/// A ballot with any numbers: the circuit's shape does not depend on
/// them, only its values do.
fn dummy(levels: usize) -> Ballot {
    Ballot {
        root: n(0),
        nullifier: n(0),
        poll: n(POLL),
        vote: n(1),
        secret: n(1),
        path: Path {
            neighbours: vec![n(0); levels],
            right: vec![false; levels],
        },
    }
}

fn rows() -> Result<(), String> {
    let count = |inputs: usize| {
        let mut b = mum::circuit::Builder::new(poseidon::clock());
        let ins: Vec<_> = (0..inputs)
            .map(|i| mum::r1cs::Sum::wire(b.private(&format!("x{i}"), 1)))
            .collect();
        poseidon::in_circuit(&mut b, &ins, "h");
        b.r1cs.rows.len()
    };
    let (one, two) = (count(1), count(2));
    let b = merkle::circuit(&dummy(3));
    println!("mum's membership circuit, 8 members (3 levels), in R1CS rows:");
    println!("  the leaf, Poseidon(secret)                 {one:>6}");
    println!(
        "  each level: side 0 or 1, left, Poseidon    1 + 1 + {two} = {}",
        two + 2
    );
    println!(
        "  three levels                               {:>6}",
        3 * (two + 2)
    );
    println!("  the climb ends at the root                 {:>6}", 1);
    println!(
        "  the stub, Poseidon(secret, poll), equal    {two} + 1 = {}",
        two + 1
    );
    println!("  the vote is 0 or 1                         {:>6}", 1);
    println!(
        "  total                                      {:>6}",
        commas(b.r1cs.rows.len())
    );
    for levels in [3, 4, 10] {
        let b = merkle::circuit(&dummy(levels));
        let l = gates::layout(&b.r1cs);
        let log = plonk::rows_for(l.gates.len());
        println!(
            "{:>5} members ({levels:>2} levels): {:>6} R1CS rows, {:>6} PLONK \
             rows, padded to 2^{log} = {}",
            commas(1 << levels),
            commas(b.r1cs.rows.len()),
            commas(l.gates.len()),
            commas(1 << log)
        );
    }
    Ok(())
}

/// Victor's circuit and one voter's proof: the ballot's four public
/// numbers and 768 bytes.
struct Voting<'a> {
    c: &'a Circuit,
    setup: &'a mum::kzg::Setup,
    vk: &'a plonk::VerifyingKey,
}

impl Voting<'_> {
    fn prove(
        &self,
        v: &Ballot,
        seed: u64,
    ) -> Result<(plonk::Proof, Vec<Big>), String> {
        let b = merkle::circuit(v);
        let bad = b.r1cs.failing(&b.values).len();
        let all = b.r1cs.rows.len();
        println!(
            "  circuit rows that hold: {} of {}",
            commas(all - bad),
            commas(all)
        );
        if bad > 0 {
            return Err("no proof".into());
        }
        let mut d = Dice::Seeded(Seeded::new(seed));
        let t = Instant::now();
        let mut quiet = |_: String| {};
        let out = prove::prove(
            self.c, self.setup, self.vk, &b.values, &mut d, false, &mut quiet,
        )?;
        println!(
            "  PLONK proof: 768 bytes ({})",
            secs(t.elapsed().as_secs_f64())
        );
        Ok(out)
    }
}

fn input_json(v: &Ballot) -> String {
    let s = |b: &Big| Json::Str(b.to_dec());
    let path = v.path.neighbours.iter().map(s).collect();
    let side = v
        .path
        .right
        .iter()
        .map(|&r| Json::Str((r as u8).to_string()));
    Json::Obj(vec![
        ("root".into(), s(&v.root)),
        ("nullifier".into(), s(&v.nullifier)),
        ("poll".into(), s(&v.poll)),
        ("vote".into(), s(&v.vote)),
        ("secret".into(), s(&v.secret)),
        ("path".into(), Json::List(path)),
        ("side".into(), Json::List(side.collect())),
    ])
    .write()
}

fn poll(ptau: &str, out: &str, seed: u64) -> Result<(), String> {
    let k = poseidon::clock();
    let mut dice = Dice::Seeded(Seeded::new(seed));
    println!(
        "The Sudoku club's poll {POLL}: move puzzle night to Thursday? (1 yes, 0 no)"
    );
    println!(
        "Each member picks a secret and hands Victor only its leaf, Poseidon(secret):"
    );
    let mut secrets = Vec::new();
    for _ in MEMBERS {
        secrets.push(dice.hour(&k)?);
    }
    let t = Instant::now();
    poseidon::params(2);
    poseidon::params(3);
    let made = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let leaves: Vec<Big> = secrets.iter().map(merkle::leaf).collect();
    let tree = Tree::build(leaves.clone(), merkle::pair);
    let built = t.elapsed().as_secs_f64();
    for (m, l) in MEMBERS.iter().zip(&leaves) {
        println!("  {m:<6} leaf {}", short(l));
    }
    let root = tree.root().clone();
    println!(
        "Victor builds the tree: 8 leaves, 15 hashes, 3 levels ({}; \
         Poseidon's constants made once before that, {})",
        micro(built),
        micro(made)
    );
    println!("  the root, published: {}", root.to_dec());
    let t = Instant::now();
    let big: Vec<Big> =
        (0..1024).map(|i| merkle::leaf(&n(1_000_000 + i))).collect();
    let big_tree = Tree::build(big, merkle::pair);
    println!(
        "  for scale: 1,024 members, 2,047 hashes, {} levels ({})",
        big_tree.levels.len() - 1,
        secs(t.elapsed().as_secs_f64())
    );

    let ballot =
        |who: usize, vote: u64, secrets: &[Big], tree: &Tree<Big>| Ballot {
            root: tree.root().clone(),
            nullifier: merkle::nullifier(&secrets[who], &n(POLL)),
            poll: n(POLL),
            vote: n(vote),
            secret: secrets[who].clone(),
            path: tree.path(who),
        };
    let t = Instant::now();
    let c = Circuit::new(
        &merkle::circuit(&ballot(PEGGY, 1, &secrets, &tree)).r1cs,
    )?;
    let setup = kzg_from(ptau)?;
    let vk = plonk::setup(&c, &setup)?;
    write(&format!("{out}/poll-vk.json"), files::vk_json(&vk))?;
    println!(
        "Victor's key for the circuit: {} PLONK rows, n = {}, from {} ({})",
        commas(c.layout.gates.len()),
        commas(c.domain.n),
        name(ptau),
        secs(t.elapsed().as_secs_f64())
    );
    let voting = Voting {
        c: &c,
        setup: &setup,
        vk: &vk,
    };

    // the ballots, as they arrive: (who, vote, whose list)
    let mut ballots: Vec<(Vec<Big>, plonk::Proof)> = Vec::new();
    let votes = [
        (PEGGY, 1, "Peggy votes yes"),
        (0, 0, "Ana votes no"),
        (7, 1, "Hana votes yes"),
        (PEGGY, 0, "Peggy tries again, voting no"),
    ];
    for (i, &(who, vote, what)) in votes.iter().enumerate() {
        println!("{what}:");
        let v = ballot(who, vote, &secrets, &tree);
        if i == 0 {
            write(&format!("{out}/peggy-input.json"), input_json(&v))?;
            println!("  her stub for poll {POLL}: {}", short(&v.nullifier));
        }
        let (p, public) = voting.prove(&v, seed + 1 + i as u64)?;
        ballots.push((public, p));
    }
    // Mallory is not a member
    let mallory = dice.hour(&k)?;
    println!("Mallory, not a member, takes Peggy's path with her own secret:");
    let mut fake = ballot(PEGGY, 1, &secrets, &tree);
    fake.secret = mallory.clone();
    fake.nullifier = merkle::nullifier(&mallory, &n(POLL));
    match voting.prove(&fake, seed + 9) {
        Err(e) => println!("  {e}: Peggy's own prover refuses"),
        Ok(_) => return Err("a non-member got a proof".into()),
    }
    println!("Mallory makes her own list, with her leaf in Dev's place:");
    let mut own = secrets.clone();
    own[3] = mallory;
    let own_leaves: Vec<Big> = own.iter().map(merkle::leaf).collect();
    let own_tree = Tree::build(own_leaves, merkle::pair);
    let v = ballot(3, 1, &own, &own_tree);
    write(&format!("{out}/mallory-input.json"), input_json(&v))?;
    let (p, public) = voting.prove(&v, seed + 10)?;
    ballots.push((public, p));

    println!("What Victor sees, ballot by ballot (no names anywhere):");
    println!("  #  root        stub        vote  verdict");
    let mut bx = BallotBox::new(root, n(POLL));
    for (i, (public, p)) in ballots.iter().enumerate() {
        let stem = format!("{out}/ballot-{}", i + 1);
        write(&format!("{stem}-public.json"), kf::public_json(public))?;
        write(&format!("{stem}-proof.json"), files::proof_json(p))?;
        let t = Instant::now();
        let verdict = bx.cast(&vk, public, p)?;
        let took = if verdict == Verdict::Counted {
            format!(" ({})", secs(t.elapsed().as_secs_f64()))
        } else {
            String::new()
        };
        println!(
            "  {}  {}  {}  {:<4}  {}{took}",
            i + 1,
            short(&public[0]),
            short(&public[1]),
            if public[3].is_zero() { "no" } else { "yes" },
            verdict.says()
        );
    }
    println!(
        "Tally: yes {}, no {}; stubs kept: {}",
        bx.yes,
        bx.no,
        bx.seen.len()
    );
    Ok(())
}

fn anatomy(out: &str) -> Result<(), String> {
    let vk = files::read_vk(&text(&format!("{out}/poll-vk.json"))?)?;
    let public =
        kf::read_public(&text(&format!("{out}/ballot-1-public.json"))?)?;
    let proof =
        files::read_proof(&text(&format!("{out}/ballot-1-proof.json"))?)?;
    let names = ["root", "stub", "poll", "vote"];
    println!("Ballot 1: four public numbers and a proof of 768 bytes");
    for (nm, v) in names.iter().zip(&public) {
        println!("  {nm:<5} {}", short(v));
    }
    println!(
        "  as bytes: 4 · 32 = 128 public, 768 proof, {} in all",
        128 + 768
    );
    let ok = verify::verify(&vk, &public, &proof)?;
    println!("Unchanged: the proof checks: {ok}");
    let k = poseidon::clock();
    for (i, nm) in names.iter().enumerate() {
        let mut p = public.clone();
        p[i] = if i == 3 { n(0) } else { k.add(&p[i], &n(1)) };
        let how = if i == 3 { "yes turned to no" } else { "plus 1" };
        let ok = verify::verify(&vk, &p, &proof)?;
        println!("  {nm} {how}: the proof checks: {ok}");
    }
    Ok(())
}
