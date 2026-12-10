//! Chapter 12's subcommands: `mum kzg hand|run|times|sudoku`. The library
//! side is `kzg.rs`; the setup comes from a .ptau file read by chapter 11's
//! `ptau.rs`.

use mum::curve::{Curve, Point};
use mum::kzg::{self, Opening, Setup, toy};
use mum::poly::{Poly, random_hour};
use mum::ptau;
use mum::qap::Qap;
use mum::seeded::Seeded;
use mum::toypairing::{Pt, show, show_pt};
use std::time::Instant;
use veil::bignum::Big;

const USAGE: &str = "usage: mum kzg hand
  mum kzg run FILE.ptau [--degree D] [--out DIR] [--seed S]
  mum kzg times FILE.ptau [--runs N]
  mum kzg sudoku FILE.ptau [--seed S]";

const SEED: u64 = 20261210;

fn secs(t: Instant) -> String {
    let s = t.elapsed().as_secs_f64();
    if s < 1.0 {
        format!("{:.0} ms", s * 1000.0)
    } else {
        format!("{s:.2} s")
    }
}

fn yes(ok: bool) -> &'static str {
    if ok { "yes" } else { "no" }
}

fn short(b: &Big) -> String {
    let d = b.to_dec();
    if d.len() > 12 {
        format!("{}...", &d[..8])
    } else {
        d
    }
}

fn pt(p: &Point) -> String {
    match p {
        Point::Infinity => "O".into(),
        Point::At(x, y) => format!("({}, {})", short(x), short(y)),
    }
}

fn hex8(b: &[u8]) -> String {
    b.iter()
        .take(8)
        .map(|v| format!("{v:02x}"))
        .collect::<String>()
        + "..."
}

/// `--degree D`, `--out DIR`, `--seed S`, `--runs N`.
struct Flags {
    degree: usize,
    out: Option<String>,
    seed: u64,
    runs: usize,
}

fn flags(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        degree: 255,
        out: None,
        seed: SEED,
        runs: 3,
    };
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let v = it.next().ok_or(format!("{k} needs a value"))?;
        let num = |what: &str| {
            v.parse::<u64>()
                .map_err(|_| format!("{what}: a whole number"))
        };
        match k.as_str() {
            "--degree" => f.degree = num("--degree")? as usize,
            "--out" => f.out = Some(v.clone()),
            "--seed" => f.seed = num("--seed")?,
            "--runs" => f.runs = num("--runs")?.max(1) as usize,
            _ => return Err(format!("unknown flag {k}")),
        }
    }
    Ok(f)
}

pub fn run(args: &[String]) -> Result<(), String> {
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("hand"), None) => hand(),
        (Some("run"), Some(file)) => bn254(file, &flags(&args[2..])?),
        (Some("times"), Some(file)) => times(file, &flags(&args[2..])?),
        (Some("sudoku"), Some(file)) => sudoku(file, &flags(&args[2..])?),
        _ => Err(USAGE.to_string()),
    }
}

/// "[11]P": which multiple of P a toy point is (instant on a toy curve).
fn which(s: &toy::Setup, q: Pt) -> String {
    match s.toy.steps_to(q) {
        Some(k) => format!("[{k}]P"),
        None => "off P's walk".into(),
    }
}

/// "10x^2 + 10x + 11", top power first, from coefficients lowest first.
fn curve_text(c: &[u64]) -> String {
    let mut parts = Vec::new();
    for (i, &k) in c.iter().enumerate().rev() {
        if k == 0 {
            continue;
        }
        let x = match i {
            0 => String::new(),
            1 => "x".into(),
            _ => format!("x^{i}"),
        };
        parts.push(if k == 1 && i > 0 {
            x
        } else {
            format!("{k}{x}")
        });
    }
    if parts.is_empty() {
        "0".into()
    } else {
        parts.join(" + ")
    }
}

/// The whole chapter by hand on the 67-hour curve: seal, open, check, a
/// lie, and two curves opened with one receipt.
fn hand() -> Result<(), String> {
    let s = toy::Setup::with_s(5, 2);
    let t = s.toy;
    let r = t.r;
    let a = [0u64, 10, 10];
    println!("KZG by hand on chapter 8's 67-hour curve");
    println!(
        "  P = {}; hidden numbers count on the 17-hour clock",
        show_pt(t.base)
    );
    println!("The toolbox (chapter 10's, made with s = 5, then thrown away):");
    println!(
        "  for the curve: [1]P = {}, [s]P = {}, [s^2]P = {}",
        show_pt(s.g1[0]),
        show_pt(s.g1[1]),
        show_pt(s.g1[2])
    );
    println!(
        "  for the check: [1]P = {}, [s]P = {}",
        show_pt(s.g2[0]),
        show_pt(s.g2[1])
    );
    println!("Peggy's curve: A(x) = {} (chapter 6's)", curve_text(&a));
    let (p2, p1) = (t.mul(10, s.g1[2]), t.mul(10, s.g1[1]));
    let c = s.commit(&a);
    println!("Peggy seals it: 10 * [s^2]P + 10 * [s]P");
    println!(
        "  10 * {} = {}   10 * {} = {}",
        show_pt(s.g1[2]),
        show_pt(p2),
        show_pt(s.g1[1]),
        show_pt(p1)
    );
    println!(
        "  sum: {}, the commitment: {} (A(5) = 11, but Peggy never used the 5)",
        show_pt(c),
        which(&s, c)
    );
    // the opening at the hour 8
    let z = 8;
    let (q, y) = s.divide(&a, z);
    let minus_y = (r - y) % r;
    let mut shifted = a.to_vec();
    shifted[0] = (shifted[0] + minus_y) % r;
    let w = s.commit(&q);
    println!("Victor asks: what is A at the hour {z}?");
    println!("  Peggy: A({z}) = 10 * 64 + 10 * 8 = 720 -> {y}");
    println!(
        "  A(x) - {y} = {}, divided by (x - {z}): {}, remainder 0",
        curve_text(&shifted),
        curve_text(&q)
    );
    println!(
        "  the receipt: {} * [s]P + {} * [1]P = {} = {}",
        q[1],
        q[0],
        show_pt(w),
        which(&s, w)
    );
    let left = t.add(c, t.neg(t.mul(y, s.g2[0])));
    let right = t.add(s.g2[1], t.neg(t.mul(z, s.g2[0])));
    println!("Victor's check: e(C - [{y}]P, [1]P) = e(receipt, [s]P - [{z}]P)");
    println!(
        "  C - [{y}]P = {} = {}   [s]P - [{z}]P = {} = {}",
        show_pt(left),
        which(&s, left),
        show_pt(right),
        which(&s, right)
    );
    let (h1, h2) = s.hands(c, z, y, w);
    println!(
        "  left:  e({}, {}) = {}",
        show_pt(left),
        show_pt(s.g2[0]),
        show(h1)
    );
    println!(
        "  right: e({}, {}) = {}",
        show_pt(w),
        show_pt(right),
        show(h2)
    );
    println!(
        "  {}",
        if h1 == h2 {
            "equal: accepted"
        } else {
            "different"
        }
    );
    // the lie
    let lie = (y + 1) % r;
    let (q_lie, rem) = {
        let mut f = a.to_vec();
        f[0] = (f[0] + r - lie) % r;
        let (q, rem) = s.divide(&f, z);
        (q, rem)
    };
    println!("A lie: Peggy claims A({z}) = {lie}");
    println!(
        "  A(x) - {lie} divided by (x - {z}): {}, remainder {rem}: \
         it does not divide",
        curve_text(&q_lie)
    );
    let w_lie = s.commit(&q_lie);
    let (l1, l2) = s.hands(c, z, lie, w_lie);
    println!(
        "  she sends {} anyway: left {}, right {}  {}",
        which(&s, w_lie),
        show(l1),
        show(l2),
        if l1 == l2 {
            "equal"
        } else {
            "different: caught"
        }
    );
    let passing: Vec<String> = (0..r)
        .filter(|&k| s.verify(c, z, lie, t.hide(k)))
        .map(|k| format!("[{k}]P"))
        .collect();
    println!(
        "  all {r} points tried as her receipt: {} passes, {}",
        passing.len(),
        passing.join(", ")
    );
    println!(
        "    (11 - {lie}) / (5 - {z}) on the 17-hour clock: it takes the 5"
    );
    // two curves, one receipt
    let b = [1u64, 3, 16];
    let v = 3;
    let cb = s.commit(&b);
    let (qb, yb) = s.divide(&b, z);
    println!(
        "Two curves at the hour {z}, one receipt: A, and B(x) = {}",
        curve_text(&b)
    );
    println!(
        "  commitments: C_A = {}, C_B = {}; Peggy says A({z}) = {y}, \
         B({z}) = {yb}",
        which(&s, c),
        which(&s, cb)
    );
    let mixed: Vec<u64> =
        a.iter().zip(&b).map(|(x, w)| (x + v * w) % r).collect();
    let ym = (y + v * yb) % r;
    let mut mixed_y = mixed.clone();
    mixed_y[0] = (mixed_y[0] + r - ym) % r;
    let (qm, rm) = s.divide(&mixed_y, z);
    let wm = s.commit(&qm);
    println!("  Victor picks the weight {v}:");
    println!(
        "    A + {v} * B = {}, at {z}: {y} + {v} * {yb} = {} -> {ym}",
        curve_text(&mixed),
        y + v * yb
    );
    println!(
        "    minus {ym}, divided by (x - {z}): {}, remainder {rm}",
        curve_text(&qm),
    );
    println!("    one receipt: {}", which(&s, wm));
    println!(
        "    (the two receipts mixed: {} + {v} * ({}) = {})",
        curve_text(&q),
        curve_text(&qb),
        curve_text(&qm)
    );
    let cm = t.add(c, t.mul(v, cb));
    let (m1, m2) = s.hands(cm, z, ym, wm);
    println!(
        "  Victor mixes the seals: C_A + {v} * C_B = {}",
        which(&s, cm)
    );
    println!(
        "    left {}, right {}   {}",
        show(m1),
        show(m2),
        if m1 == m2 {
            "equal: both accepted"
        } else {
            "different"
        }
    );
    // two lies that cancel when the weight is 1
    let (ya, ybad) = ((y + 1) % r, (yb + r - 1) % r);
    println!(
        "Two lies at once: A({z}) = {ya} and B({z}) = {ybad} (one up, one down)"
    );
    // her receipt is the true one for the mixed curve: a receipt
    // does not depend on the values claimed
    let receipt = |v: u64| {
        let m: Vec<u64> =
            a.iter().zip(&b).map(|(x, w)| (x + v * w) % r).collect();
        s.commit(&s.divide(&m, z).0)
    };
    for v in [1u64, 3] {
        let cm = t.add(c, t.mul(v, cb));
        let ym = (ya + v * ybad) % r;
        let ok = s.verify(cm, z, ym, receipt(v));
        println!(
            "  weight {v}: mixed value {ya} + {v} * {ybad} -> {ym}, {}",
            if ok {
                "the lies cancel: accepted"
            } else {
                "caught"
            }
        );
    }
    let through = (0..r)
        .filter(|&v| {
            let cv = t.add(c, t.mul(v, cb));
            s.verify(cv, z, (ya + v * ybad) % r, receipt(v))
        })
        .count();
    println!(
        "  of the {r} weights Victor could pick, {through} lets the two \
         lies through"
    );
    Ok(())
}

/// The setup from a .ptau file, through chapter 11's reader.
fn setup_from(file: &str) -> Result<(Setup, String), String> {
    let t = Instant::now();
    let b = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let p = ptau::read(&b).map_err(|e| format!("{file}: {e}"))?;
    let s = Setup::from_ptau(&p)?;
    let name = std::path::Path::new(file)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    println!("The setup: {name}");
    println!("  read with chapter 11's reader in {}", secs(t));
    println!(
        "  {} hidden powers [s^i]G1, and [1]G2 and [s]G2",
        commas(s.g1.len())
    );
    println!(
        "  enough for curves up to degree {}",
        commas(s.max_degree())
    );
    Ok((s, name))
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

/// A curve of the given degree with coefficients from the seed.
fn seeded_curve(degree: usize, rng: &mut Seeded) -> Poly {
    let k = kzg::clock();
    Poly::new((0..=degree).map(|_| random_hour(&k, rng)).collect())
}

/// KZG at full size with a real public setup: commit, open, check, three
/// wrong openings, and three curves opened with one receipt.
fn bn254(file: &str, f: &Flags) -> Result<(), String> {
    let (s, _) = setup_from(file)?;
    let k = kzg::clock();
    let mut rng = Seeded::new(f.seed);
    let poly = seeded_curve(f.degree, &mut rng);
    println!(
        "Peggy's curve: degree {}, {} coefficients from the seed {}",
        f.degree,
        f.degree + 1,
        f.seed
    );
    let top = poly.0.last().ok_or("a curve of no coefficients")?;
    println!(
        "  f(x) = {}x^{} + ... + {}",
        short(top),
        f.degree,
        short(&poly.coef(0))
    );
    let t = Instant::now();
    let c = kzg::commit(&s, &poly)?;
    println!("Peggy commits: C = {}, 64 bytes, {}", pt(&c), secs(t));
    let z = random_hour(&k, &mut rng);
    println!("Victor picks the hour z = {} (seeded)", short(&z));
    let t = Instant::now();
    let o = kzg::open(&s, &poly, &z)?;
    println!("Peggy opens: y = f(z) = {}", short(&o.y));
    println!("  the receipt W = {}, 64 bytes, {}", pt(&o.w), secs(t));
    let t = Instant::now();
    let ok = kzg::verify(&s, &c, &z, &o);
    println!("Victor checks e(C - [y]G1 + z * W, [1]G2) = e(W, [s]G2)");
    println!("  {} ({})", yes(ok), secs(t));
    println!("Three wrong openings:");
    let one = Big::from_u64(1);
    let lie = Opening {
        y: k.add(&o.y, &one),
        w: o.w.clone(),
    };
    println!(
        "  the value y + 1, same receipt: {}",
        yes(kzg::verify(&s, &c, &z, &lie))
    );
    let z2 = k.add(&z, &one);
    let o2 = kzg::open(&s, &poly, &z2)?;
    let mixed = Opening {
        y: o.y.clone(),
        w: o2.w.clone(),
    };
    println!(
        "  the right value with the receipt for the hour z + 1: {}",
        yes(kzg::verify(&s, &c, &z, &mixed))
    );
    println!(
        "  the hour z + 1's value and receipt, checked at z: {}",
        yes(kzg::verify(&s, &c, &z, &o2))
    );
    // three curves at one hour
    let fs: Vec<Poly> =
        (0..3).map(|_| seeded_curve(f.degree, &mut rng)).collect();
    let cs = fs
        .iter()
        .map(|p| kzg::commit(&s, p))
        .collect::<Result<Vec<_>, _>>()?;
    let v = random_hour(&k, &mut rng);
    let t = Instant::now();
    let (ys, w) = kzg::batch_open(&s, &fs, &z, &v)?;
    let open_t = secs(t);
    let t = Instant::now();
    let ok = kzg::batch_verify(&s, &cs, &z, &ys, &v, &w);
    println!(
        "Three more curves of degree {}, opened at z with one receipt:",
        f.degree
    );
    println!(
        "  values {}, {}, {}",
        short(&ys[0]),
        short(&ys[1]),
        short(&ys[2]),
    );
    println!("  Victor's weight v = {} (seeded)", short(&v));
    println!("  one receipt W = {}, 64 bytes, {open_t}", pt(&w));
    println!("  Victor mixes and checks: {} ({})", yes(ok), secs(t));
    let mut bad = ys.clone();
    bad[1] = k.add(&bad[1], &one);
    println!(
        "  the second value plus 1: {}",
        yes(kzg::batch_verify(&s, &cs, &z, &bad, &v, &w))
    );
    if let Some(dir) = &f.out {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
        let path = format!("{dir}/kzg-open.txt");
        let mut text = String::new();
        let line = |t: &mut String, k: &str, v: String| {
            t.push_str(&format!("{k} {v}\n"));
        };
        for (i, cf) in poly.0.iter().enumerate() {
            line(&mut text, &format!("coef{i}"), cf.to_dec());
        }
        line(&mut text, "z", z.to_dec());
        line(&mut text, "y", o.y.to_dec());
        for (name, p) in [("C", &c), ("W", &o.w)] {
            if let Point::At(x, y) = p {
                line(&mut text, &format!("{name}x"), x.to_dec());
                line(&mut text, &format!("{name}y"), y.to_dec());
            }
        }
        std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))?;
        println!("written: {path} (for byhand.py --referee)");
    }
    Ok(())
}

fn spread(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    format!(
        "{:.2} s ({:.2} to {:.2})",
        v[v.len() / 2],
        v[0],
        v[v.len() - 1]
    )
}

/// Commit, open and check for degrees 255 to 4,095, `runs` times each.
fn times(file: &str, f: &Flags) -> Result<(), String> {
    let (s, _) = setup_from(file)?;
    let k = kzg::clock();
    println!(
        "{} runs of each, release build: the median (fastest to slowest)",
        f.runs
    );
    println!("  degree  commit                open                  check");
    let mut sizes = Vec::new();
    for d in [255usize, 511, 1023, 2047, 4095] {
        if d > s.max_degree() {
            break;
        }
        let mut rng = Seeded::new(f.seed + d as u64);
        let poly = seeded_curve(d, &mut rng);
        let z = random_hour(&k, &mut rng);
        let (mut tc, mut to, mut tv) = (vec![], vec![], vec![]);
        let mut size = 0;
        for _ in 0..f.runs {
            let t = Instant::now();
            let c = kzg::commit(&s, &poly)?;
            tc.push(t.elapsed().as_secs_f64());
            let t = Instant::now();
            let o = kzg::open(&s, &poly, &z)?;
            to.push(t.elapsed().as_secs_f64());
            let t = Instant::now();
            if !kzg::verify(&s, &c, &z, &o) {
                return Err(format!("degree {d}: the check failed"));
            }
            tv.push(t.elapsed().as_secs_f64());
            size = kzg::bytes(&o.w).len();
        }
        println!(
            "  {:>6}  {:<22}{:<22}{}",
            commas(d),
            spread(tc),
            spread(to),
            spread(tv)
        );
        sizes.push(size);
    }
    sizes.dedup();
    let size = sizes.first().ok_or("no degree fits the setup")?;
    println!(
        "  the commitment and the receipt: {size} bytes each, at every degree"
    );
    Ok(())
}

/// Peggy's 9-by-9 Sudoku curve A, sealed with the Hermez setup and opened
/// at a random hour.
fn sudoku(file: &str, f: &Flags) -> Result<(), String> {
    let (s, _) = setup_from(file)?;
    let k = kzg::clock();
    let b = crate::book_sudoku(9)?;
    let t = Instant::now();
    let q = Qap::new(&b.r1cs);
    let [a, _, _] = q.abc(&b.r1cs, &b.values);
    let n = a.0.len();
    println!(
        "Peggy's 9-by-9 Sudoku: chapter 4's {} rows, chapter 6's curves ({})",
        commas(b.r1cs.rows.len()),
        secs(t)
    );
    println!(
        "  her curve A: {} coefficients, degree {}",
        commas(n),
        commas(n - 1)
    );
    println!(
        "  sent whole, 32 bytes each: {} * 32 = {} bytes",
        commas(n),
        commas(n * 32)
    );
    let t = Instant::now();
    let c = kzg::commit(&s, &a)?;
    println!("Peggy seals A: C = {}, 64 bytes, {}", pt(&c), secs(t));
    // seed + 1: not the stream `kzg run` draws its curve from
    let mut rng = Seeded::new(f.seed + 1);
    let z = random_hour(&k, &mut rng);
    println!("Victor picks a random hour z = {} (seeded)", short(&z));
    let t = Instant::now();
    let o = kzg::open(&s, &a, &z)?;
    println!("Peggy: A(z) = {}, and a receipt", short(&o.y));
    println!("  W = {}, 64 bytes, {}", pt(&o.w), secs(t));
    let t = Instant::now();
    println!(
        "Victor checks: {} ({})",
        yes(kzg::verify(&s, &c, &z, &o)),
        secs(t)
    );
    let lie = Opening {
        y: k.add(&o.y, &Big::from_u64(1)),
        w: o.w.clone(),
    };
    println!(
        "A wrong claim, A(z) + 1: {}",
        yes(kzg::verify(&s, &c, &z, &lie))
    );
    // what travels, byte by byte, and one byte changed
    let (cb, wb) = (kzg::bytes(&c), kzg::bytes(&o.w));
    let yb = o.y.to_be_bytes(32).ok_or("y is below r")?;
    println!("What travels:");
    println!("  the commitment C  64 bytes  {}", hex8(&cb));
    println!("  the value A(z)    32 bytes  {}", hex8(&yb));
    println!("  the receipt W     64 bytes  {}", hex8(&wb));
    println!(
        "  64 + 32 + 64 = 160 bytes, against {} for the whole curve",
        commas(n * 32)
    );
    let g = Curve::bn254();
    let mut flipped = wb;
    flipped[63] ^= 1;
    match g.decode(&flipped) {
        Err(e) => {
            println!("  the receipt with its last bit flipped: refused,");
            println!("    {e}");
        }
        Ok(w) => {
            let o2 = Opening { y: o.y.clone(), w };
            println!(
                "  the receipt with its last bit flipped: {}",
                yes(kzg::verify(&s, &c, &z, &o2))
            );
        }
    }
    Ok(())
}
