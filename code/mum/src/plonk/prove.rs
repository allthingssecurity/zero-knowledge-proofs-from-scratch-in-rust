//! Peggy's side: five rounds, each ending in sealed curves (chapter 12)
//! or numbers, each followed by a number from the hash (Fiat-Shamir).
//!
//!   1. the columns a, b, c as curves, sealed: A, B, C       -> beta, gamma
//!   2. the running product as a curve z, sealed: Z          -> alpha
//!   3. every check folded into one curve, divided by
//!      x^n - 1; the quotient t, sealed in three pieces      -> xi
//!   4. six values at the hour xi (z at the next row's hour) -> v
//!   5. two receipts: one for everything at xi (batched,
//!      chapter 12), one for z at xi·w
//!
//! Each curve gets a few random extra multiples of x^n - 1, which is 0 at
//! every row: the rows still read the same, but the curve between the
//! rows, where Victor's hour falls, is fresh for every proof.

use super::domain::Domain;
use super::gates::{self, running_product};
use super::transcript::{self, Hashing};
use super::{Circuit, K1, K2, Proof, VerifyingKey, clock, seal};
use crate::clock::Clock;
use crate::groth16::Dice;
use crate::kzg::{self, Setup};
use crate::poly::Poly;
use veil::bignum::Big;

/// What Peggy says as she goes, for the chapter's run.
pub type Say<'a> = &'a mut dyn FnMut(String);

/// Add (b[0] + b[1]·x + ...)·(x^n - 1) to a curve's coefficients: zero at
/// every row, so the rows' values do not change.
pub fn blind(k: &Clock, p: &mut Vec<Big>, b: &[Big], n: usize) {
    p.resize(p.len().max(n + b.len()), Big::zero());
    for (j, bj) in b.iter().enumerate() {
        p[n + j] = k.add(&p[n + j], bj);
        p[j] = k.sub(&p[j], bj);
    }
}

/// k1·p1 + k2·p2 + ...: curves mixed with numbers, coefficient by
/// coefficient.
pub fn mix(k: &Clock, terms: &[(&[Big], Big)]) -> Vec<Big> {
    let len = terms.iter().map(|(p, _)| p.len()).max().unwrap_or(0);
    let mut out = vec![Big::zero(); len];
    for (p, s) in terms {
        for (o, c) in out.iter_mut().zip(p.iter()) {
            *o = k.add(o, &k.mul(c, s));
        }
    }
    out
}

/// "2,835"
pub fn commas(v: usize) -> String {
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

fn eval(k: &Clock, p: &[Big], x: &Big) -> Big {
    let mut acc = Big::zero();
    for c in p.iter().rev() {
        acc = k.add(&k.mul(&acc, x), c);
    }
    acc
}

/// The proof, and the public numbers it is for. With `force`, Peggy goes
/// on even when her own checks fail (a broken row or wire), so that the
/// chapter can show Victor refusing what comes out.
pub fn prove(
    c: &Circuit,
    setup: &Setup,
    vk: &VerifyingKey,
    witness: &[Big],
    dice: &mut Dice,
    force: bool,
    say: Say,
) -> Result<(Proof, Vec<Big>), String> {
    let values = c.layout.values(&clock(), witness);
    let public: Vec<Big> = values[1..=c.layout.public].to_vec();
    let cols = c.layout.columns(&values);
    let proof = prove_columns(c, setup, vk, cols, &public, dice, force, say)?;
    Ok((proof, public))
}

/// The same, from the three columns directly: a cheat can put any number
/// in any place, whatever the wires say.
#[allow(clippy::too_many_arguments)]
pub fn prove_columns(
    c: &Circuit,
    setup: &Setup,
    vk: &VerifyingKey,
    cols: [Vec<Big>; 3],
    public: &[Big],
    dice: &mut Dice,
    force: bool,
    say: Say,
) -> Result<Proof, String> {
    let p = rounds(c, setup, vk, cols, public, dice, force, say, None)?;
    Ok(p.0)
}

/// Chapter 16's forger against a careless transcript, one that leaves the
/// public numbers out of beta's hash (`Hashing::LeavesOutPublic`). She
/// proves her true public numbers, but adds `shift` to the quotient T;
/// once the hash has given xi, she moves public number `which` by just
/// enough to make up for it, which she can do because no hash saw it.
/// Returns the forged proof and the public numbers it passes for, under
/// the careless check only.
#[allow(clippy::too_many_arguments)]
pub fn forge_weak(
    c: &Circuit,
    setup: &Setup,
    vk: &VerifyingKey,
    witness: &[Big],
    dice: &mut Dice,
    shift: &Big,
    which: usize,
    say: Say,
) -> Result<(Proof, Vec<Big>), String> {
    let values = c.layout.values(&clock(), witness);
    let public: Vec<Big> = values[1..=c.layout.public].to_vec();
    if which >= public.len() {
        return Err(format!("there is no public number {}", which + 1));
    }
    let cols = c.layout.columns(&values);
    let weak = Some((shift, which));
    rounds(c, setup, vk, cols, &public, dice, false, say, weak)
}

/// The five rounds. `weak` is `None` for every real proof.
#[allow(clippy::too_many_arguments)]
fn rounds(
    c: &Circuit,
    setup: &Setup,
    vk: &VerifyingKey,
    mut cols: [Vec<Big>; 3],
    public: &[Big],
    dice: &mut Dice,
    force: bool,
    say: Say,
    weak: Option<(&Big, usize)>,
) -> Result<(Proof, Vec<Big>), String> {
    let k = clock();
    let d = &c.domain;
    let n = d.n;
    for col in cols.iter_mut() {
        col.resize(n, Big::zero());
    }
    let bad = c.layout.failing(&k, &cols, public);
    let rows = c.layout.gates.len();
    say(format!(
        "rows that hold: {} of {}",
        commas(rows - bad.len()),
        commas(rows)
    ));
    if !bad.is_empty() && !force {
        return Err(format!("row {} does not hold: no proof", bad[0]));
    }
    let mut b = Vec::new();
    for _ in 0..11 {
        b.push(dice.hour(&k)?);
    }

    // Round 1: each column as a curve through its n values, sealed.
    let mut abc = Vec::new();
    for (i, col) in cols.iter().enumerate() {
        let mut p = d.coeffs(&k, col);
        blind(&k, &mut p, &[b[2 * i + 1].clone(), b[2 * i].clone()], n);
        abc.push(p);
    }
    let sa = seal(setup, &abc[0])?;
    let sb = seal(setup, &abc[1])?;
    let sc = seal(setup, &abc[2])?;
    let how = match weak {
        None => Hashing::Everything,
        Some(_) => Hashing::LeavesOutPublic,
    };
    let beta = transcript::beta_with(how, vk, public, [&sa, &sb, &sc]);
    let gamma = transcript::gamma(&beta);
    say("round 1: A, B, C sealed; beta and gamma from the hash".into());

    // Round 2: the running product, as a curve z with z(w^0) = 1.
    let seats = gates::seats(&k, &d.hours);
    let steps = running_product(&k, &cols, &seats, &c.plan, &beta, &gamma);
    let end = steps[n - 1].after.clone();
    say(format!(
        "the running product after the last row: {}",
        if end == Big::from_u64(1) {
            "1".into()
        } else {
            format!("{}..., not 1", &end.to_dec()[..8])
        }
    ));
    if end != Big::from_u64(1) && !force {
        return Err("the running product does not come back to 1: \
                    a copy differs, no proof"
            .into());
    }
    let mut zv = vec![Big::from_u64(1)];
    zv.extend(steps[..n - 1].iter().map(|s| s.after.clone()));
    let mut zp = d.coeffs(&k, &zv);
    blind(&k, &mut zp, &[b[8].clone(), b[7].clone(), b[6].clone()], n);
    let sz = seal(setup, &zp)?;
    let alpha = transcript::alpha(&beta, &gamma, &sz);
    say("round 2: Z sealed; alpha from the hash".into());

    // Round 3: fold every check into one curve and divide it by x^n - 1.
    let t = quotient(c, &abc, &zp, public, &beta, &gamma, &alpha)?;
    let top = 3 * n + 6;
    let over = t.iter().skip(top).filter(|v| !v.is_zero()).count();
    if over > 0 && !force {
        return Err("x^n - 1 does not divide the checks: no proof".into());
    }
    let mut t = t;
    t.resize(top, Big::zero());
    let mut t1 = t[..n].to_vec();
    if let Some((shift, _)) = weak {
        // the forger's T is T + shift: still a curve she can open
        t1[0] = k.add(&t1[0], shift);
    }
    t1.push(b[9].clone());
    let mut t2 = t[n..2 * n].to_vec();
    t2[0] = k.sub(&t2[0], &b[9]);
    t2.push(b[10].clone());
    let mut t3 = t[2 * n..].to_vec();
    t3[0] = k.sub(&t3[0], &b[10]);
    let st = [seal(setup, &t1)?, seal(setup, &t2)?, seal(setup, &t3)?];
    let xi = transcript::xi(&alpha, &st);
    say("round 3: T1, T2, T3 sealed; xi from the hash".into());
    // The forger, now that xi is fixed: T(xi) grew by shift, so Z(xi)·T
    // grew by shift·Z(xi). PI(xi) = -(public i)·L_i(xi) must grow by the
    // same, so public i moves by -shift·Z(xi) / L_i(xi), which is
    // -shift·n·(xi - w^i) / w^i.
    let mut public = public.to_vec();
    if let Some((shift, i)) = weak {
        let wi = k.pow(&d.w, &Big::from_u64(i as u64));
        let nn = Big::from_u64(n as u64);
        let step = k.div(&k.mul(&nn, &k.sub(&xi, &wi)), &wi).expect("w^i");
        public[i] = k.sub(&public[i], &k.mul(shift, &step));
    }
    let public = &public[..];

    // Round 4: six values at xi.
    let xiw = k.mul(&xi, &d.w);
    let evals = [
        eval(&k, &abc[0], &xi),
        eval(&k, &abc[1], &xi),
        eval(&k, &abc[2], &xi),
        eval(&k, &c.s[0], &xi),
        eval(&k, &c.s[1], &xi),
        eval(&k, &zp, &xiw),
    ];
    let v = transcript::v(&xi, &evals);
    say("round 4: a, b, c, S1, S2 at xi and z at xi·w; v from the hash".into());

    // Round 5: the folded curve (the linearisation), and two receipts.
    let r = folded(
        c,
        &zp,
        [&t1, &t2, &t3],
        public,
        &evals,
        &beta,
        &gamma,
        &alpha,
        &xi,
    );
    if !eval(&k, &r, &xi).is_zero() && !force {
        return Err("the folded curve is not 0 at xi".into());
    }
    let minus = |p: &[Big], y: &Big| {
        let mut p = p.to_vec();
        p[0] = k.sub(&p[0], y);
        p
    };
    let parts = [
        minus(&abc[0], &evals[0]),
        minus(&abc[1], &evals[1]),
        minus(&abc[2], &evals[2]),
        minus(&c.s[0], &evals[3]),
        minus(&c.s[1], &evals[4]),
    ];
    let mut terms: Vec<(&[Big], Big)> = vec![(&r, Big::from_u64(1))];
    for (p, vi) in parts.iter().zip(v.iter()) {
        terms.push((p, vi.clone()));
    }
    let w_all = mix(&k, &terms);
    let (q1, _) = kzg::divide(&k, &Poly::new(w_all), &xi);
    let (q2, _) = kzg::divide(&k, &Poly::new(zp.clone()), &xiw);
    let wxi = kzg::commit(setup, &q1)?;
    let wxiw = kzg::commit(setup, &q2)?;
    say("round 5: the two receipts Wxi and Wxiw sealed".into());
    let proof = Proof {
        a: sa,
        b: sb,
        c: sc,
        z: sz,
        t: st,
        wxi,
        wxiw,
        evals,
    };
    Ok((proof, public.to_vec()))
}

/// The public numbers' curve, PI(x) = -(public number i) at row i.
pub fn pi_curve(d: &Domain, public: &[Big]) -> Vec<Big> {
    let k = clock();
    let mut v = vec![Big::zero(); d.n];
    for (i, x) in public.iter().enumerate() {
        v[i] = k.sub(&Big::zero(), x);
    }
    d.coeffs(&k, &v)
}

/// Round 3's curve: the gates, alpha times the running product's step,
/// alpha^2 times "z starts at 1", all divided by x^n - 1. Worked out at
/// 8n shifted hours (the curves are up to 4n + 5 long), then back to
/// coefficients with the FFT.
#[allow(clippy::too_many_arguments)]
fn quotient(
    c: &Circuit,
    abc: &[Vec<Big>],
    zp: &[Big],
    public: &[Big],
    beta: &Big,
    gamma: &Big,
    alpha: &Big,
) -> Result<Vec<Big>, String> {
    let k = clock();
    let n = c.domain.n;
    let big = Domain::new(&k, c.domain.log + 3)?;
    let g = Big::from_u64(7); // any shift off the rows' hours
    let at = |p: &[Big]| big.values_at_shift(&k, p, &g);
    let q: Vec<Vec<Big>> = c.q.iter().map(|p| at(p)).collect();
    let s: Vec<Vec<Big>> = c.s.iter().map(|p| at(p)).collect();
    let w: Vec<Vec<Big>> = abc.iter().map(|p| at(p)).collect();
    let z = at(zp);
    let pi = at(&pi_curve(&c.domain, public));
    let mut l1 = vec![Big::zero(); n];
    l1[0] = Big::from_u64(1);
    let l1 = at(&c.domain.coeffs(&k, &l1));
    // x^n - 1 takes only 8 values on these hours
    let one = Big::from_u64(1);
    let gn = k.pow(&g, &Big::from_u64(n as u64));
    let mut zh_inv = Vec::new();
    for i in 0..8 {
        let v = k.sub(&k.mul(&gn, &big.hours[i * n]), &one);
        zh_inv.push(k.inv(&v).ok_or("the shift hit a row")?);
    }
    let (k1, k2) = (Big::from_u64(K1), Big::from_u64(K2));
    let alpha2 = k.mul(alpha, alpha);
    let m = 8 * n;
    let mut t = Vec::with_capacity(m);
    for i in 0..m {
        let x = k.mul(&g, &big.hours[i]);
        let (a, b, cc) = (&w[0][i], &w[1][i], &w[2][i]);
        let mut gate = k.mul(&q[0][i], &k.mul(a, b));
        gate = k.add(&gate, &k.mul(&q[1][i], a));
        gate = k.add(&gate, &k.mul(&q[2][i], b));
        gate = k.add(&gate, &k.mul(&q[3][i], cc));
        gate = k.add(&gate, &k.add(&q[4][i], &pi[i]));
        let f =
            |v: &Big, seat: &Big| k.add(&k.add(v, &k.mul(beta, seat)), gamma);
        let own = k.mul(
            &k.mul(&f(a, &x), &f(b, &k.mul(&k1, &x))),
            &f(cc, &k.mul(&k2, &x)),
        );
        let sent =
            k.mul(&k.mul(&f(a, &s[0][i]), &f(b, &s[1][i])), &f(cc, &s[2][i]));
        let step = k.sub(&k.mul(&own, &z[i]), &k.mul(&sent, &z[(i + 8) % m]));
        let start = k.mul(&k.sub(&z[i], &one), &l1[i]);
        let all =
            k.add(&k.add(&gate, &k.mul(alpha, &step)), &k.mul(&alpha2, &start));
        t.push(k.mul(&all, &zh_inv[i % 8]));
    }
    Ok(big.coeffs_from_shift(&k, &t, &g))
}

/// Round 5's folded curve (snarkjs's r(x)): round 3's check with every
/// curve Peggy has already opened replaced by its value at xi, so that
/// only the switches, S3, z and the quotient stay curves. It is 0 at xi.
#[allow(clippy::too_many_arguments)]
fn folded(
    c: &Circuit,
    zp: &[Big],
    t: [&Vec<Big>; 3],
    public: &[Big],
    e: &[Big; 6],
    beta: &Big,
    gamma: &Big,
    alpha: &Big,
    xi: &Big,
) -> Vec<Big> {
    let k = clock();
    let d = &c.domain;
    let n = Big::from_u64(d.n as u64);
    let one = Big::from_u64(1);
    let [a, b, cc, s1, s2, zw] = e;
    let f = |v: &Big, seat: &Big| k.add(&k.add(v, &k.mul(beta, seat)), gamma);
    let xin = k.pow(xi, &n);
    let zh = k.sub(&xin, &one);
    let l1 = k
        .div(&zh, &k.mul(&n, &k.sub(xi, &one)))
        .expect("xi is not a row");
    let pi = eval(&k, &pi_curve(d, public), xi);
    let own = k.mul(
        &k.mul(&f(a, xi), &f(b, &k.mul(&Big::from_u64(K1), xi))),
        &f(cc, &k.mul(&Big::from_u64(K2), xi)),
    );
    let sent2 = k.mul(&k.mul(&f(a, s1), &f(b, s2)), zw);
    let alpha2 = k.mul(alpha, alpha);
    let zero = Big::zero();
    let mut r = mix(
        &k,
        &[
            (&c.q[0], k.mul(a, b)),
            (&c.q[1], a.clone()),
            (&c.q[2], b.clone()),
            (&c.q[3], cc.clone()),
            (&c.q[4], one.clone()),
            (zp, k.add(&k.mul(alpha, &own), &k.mul(&alpha2, &l1))),
            (&c.s[2], k.sub(&zero, &k.mul(&k.mul(alpha, beta), &sent2))),
            (t[0], k.sub(&zero, &zh)),
            (t[1], k.sub(&zero, &k.mul(&zh, &xin))),
            (t[2], k.sub(&zero, &k.mul(&zh, &k.mul(&xin, &xin)))),
        ],
    );
    // the plain numbers: PI(xi), minus alpha·(c + gamma)·..., minus
    // alpha^2·L1(xi)
    let plain = k.sub(
        &k.sub(&pi, &k.mul(alpha, &k.mul(&f(cc, &zero), &sent2))),
        &k.mul(&alpha2, &l1),
    );
    if r.is_empty() {
        r.push(Big::zero());
    }
    r[0] = k.add(&r[0], &plain);
    r
}
