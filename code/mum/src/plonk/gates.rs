//! PLONK's rows. Every row has the same shape, five switches and three
//! places a, b, c:
//!
//!   qL·a + qR·b + qO·c + qM·a·b + qC = 0
//!
//! Switches on the clock pick what the row does: qL = qR = 1, qO = -1 is
//! a + b = c; qM = 1, qO = -1 is a × b = c; qL = 1 alone, with Victor's
//! number brought in, says "a is this public number".
//!
//! Chapter 4's rows are (a sum) × (a sum) = (a sum), and a sum may hold
//! any number of wires. A PLONK row has room for one wire on each side,
//! so a longer sum is first added up two wires at a time, each addition a
//! row of its own with a new helper wire. That is why the same circuit
//! has more PLONK rows than R1CS rows. The order follows snarkjs's count
//! (`snarkjs plonk setup` prints it): the public rows first, then each
//! R1CS row's additions and the row itself.

use crate::clock::Clock;
use crate::r1cs::{R1cs, Sum};
use veil::bignum::Big;

/// A place with no wire in it: its value is 0 and it is copied nowhere.
pub const NONE: usize = usize::MAX;

/// What a row is for, so the chapter can count them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// "a is public number i"
    Public,
    /// a helper: c = (weight)·a + (weight)·b, to shorten a long sum
    Add,
    /// an R1CS row with a multiplication
    Mul,
    /// an R1CS row with none (circom's linear rows)
    Sum,
}

/// One row: the five switches and the wires in places a, b, c.
#[derive(Clone, Debug)]
pub struct Gate {
    pub ql: Big,
    pub qr: Big,
    pub qo: Big,
    pub qm: Big,
    pub qc: Big,
    pub wires: [usize; 3],
    pub kind: Kind,
}

/// A helper wire made by an addition row: wire = k1·w1 + k2·w2.
#[derive(Clone, Debug)]
pub struct Helper {
    pub wire: usize,
    pub parts: [(usize, Big); 2],
}

/// A whole circuit as PLONK rows.
#[derive(Clone, Debug)]
pub struct Layout {
    pub gates: Vec<Gate>,
    pub public: usize,
    /// circom's wires plus the helpers
    pub wires: usize,
    pub helpers: Vec<Helper>,
}

struct Builder<'a> {
    k: &'a Clock,
    gates: Vec<Gate>,
    helpers: Vec<Helper>,
    wires: usize,
}

/// A sum split into its plain number (wire 0, which holds 1) and its
/// wires with their weights.
fn split(k: &Clock, s: &Sum) -> (Big, Vec<(usize, Big)>) {
    let mut plain = Big::zero();
    let mut ws = Vec::new();
    for (w, c) in &s.0 {
        if *w == 0 {
            plain = k.add(&plain, c);
        } else if !c.is_zero() {
            ws.push((*w, c.clone()));
        }
    }
    (plain, ws)
}

impl Builder<'_> {
    fn gate(&mut self, q: [Big; 5], wires: [usize; 3], kind: Kind) {
        let [ql, qr, qo, qm, qc] = q;
        self.gates.push(Gate {
            ql,
            qr,
            qo,
            qm,
            qc,
            wires,
            kind,
        });
    }

    /// Add the first two wires of a sum into a new helper wire, with one
    /// row: k1·w1 + k2·w2 - helper = 0.
    fn shorten(&mut self, ws: &mut Vec<(usize, Big)>) {
        let (w2, k2) = ws.remove(1);
        let (w1, k1) = ws.remove(0);
        let h = self.wires;
        self.wires += 1;
        let minus_one = self.k.sub(&Big::zero(), &Big::from_u64(1));
        let z = Big::zero();
        self.gate(
            [k1.clone(), k2.clone(), minus_one, z.clone(), z],
            [w1, w2, h],
            Kind::Add,
        );
        self.helpers.push(Helper {
            wire: h,
            parts: [(w1, k1), (w2, k2)],
        });
        ws.insert(0, (h, Big::from_u64(1)));
    }

    /// One R1CS row, A × B = C.
    fn row(&mut self, a: &Sum, b: &Sum, c: &Sum) {
        let k = self.k;
        let (ka, mut wa) = split(k, a);
        let (kb, mut wb) = split(k, b);
        let (kc, mut wc) = split(k, c);
        let z = Big::zero();
        if wa.is_empty() || wb.is_empty() {
            // no multiplication of wires: kA·B - C (or kB·A - C) is a sum
            // that must be 0, with room for three wires in one row
            let (kk, side, kside) = if wa.is_empty() {
                (ka, wb, kb)
            } else {
                (kb, wa, ka)
            };
            let mut ws: Vec<(usize, Big)> =
                side.into_iter().map(|(w, c)| (w, k.mul(&kk, &c))).collect();
            for (w, c) in wc {
                ws.push((w, k.sub(&z, &c)));
            }
            let plain = k.sub(&k.mul(&kk, &kside), &kc);
            while ws.len() > 3 {
                self.shorten(&mut ws);
            }
            let mut q = [z.clone(), z.clone(), z.clone(), z.clone(), plain];
            let mut wires = [NONE; 3];
            for (i, (w, c)) in ws.into_iter().enumerate() {
                q[i] = c;
                wires[i] = w;
            }
            self.gate(q, wires, Kind::Sum);
            return;
        }
        while wa.len() > 1 {
            self.shorten(&mut wa);
        }
        while wb.len() > 1 {
            self.shorten(&mut wb);
        }
        while wc.len() > 1 {
            self.shorten(&mut wc);
        }
        // (ca·a + ka)(cb·b + kb) - (cc·c + kc) = 0, multiplied out
        let (a, ca) = wa.remove(0);
        let (b, cb) = wb.remove(0);
        let (c, cc) = wc.pop().unwrap_or((NONE, z.clone()));
        let q = [
            k.mul(&ca, &kb),
            k.mul(&ka, &cb),
            k.sub(&z, &cc),
            k.mul(&ca, &cb),
            k.sub(&k.mul(&ka, &kb), &kc),
        ];
        self.gate(q, [a, b, c], Kind::Mul);
    }
}

/// Chapter 4's rows as PLONK rows: one per public number, then each R1CS
/// row with the additions it needs.
pub fn layout(r1cs: &R1cs) -> Layout {
    let k = &r1cs.clock;
    let mut b = Builder {
        k,
        gates: Vec::new(),
        helpers: Vec::new(),
        wires: r1cs.wires(),
    };
    let (one, z) = (Big::from_u64(1), Big::zero());
    for i in 1..=r1cs.public {
        // qL·a + PI = 0, with PI = -(public number i): "a is that number"
        b.gate(
            [one.clone(), z.clone(), z.clone(), z.clone(), z.clone()],
            [i, NONE, NONE],
            Kind::Public,
        );
    }
    for row in &r1cs.rows {
        b.row(&row.a, &row.b, &row.c);
    }
    Layout {
        gates: b.gates,
        public: r1cs.public,
        wires: b.wires,
        helpers: b.helpers,
    }
}

impl Layout {
    pub fn count(&self, kind: Kind) -> usize {
        self.gates.iter().filter(|g| g.kind == kind).count()
    }

    /// circom's witness, with the helper wires worked out and added.
    pub fn values(&self, k: &Clock, witness: &[Big]) -> Vec<Big> {
        let mut v = witness.to_vec();
        v.resize(self.wires, Big::zero());
        for h in &self.helpers {
            let [(w1, k1), (w2, k2)] = &h.parts;
            v[h.wire] = k.add(&k.mul(k1, &v[*w1]), &k.mul(k2, &v[*w2]));
        }
        v
    }

    /// The three columns, a, b and c, row by row: each place's wire value,
    /// 0 for an empty place.
    pub fn columns(&self, values: &[Big]) -> [Vec<Big>; 3] {
        let col = |i: usize| {
            self.gates
                .iter()
                .map(|g| match g.wires[i] {
                    NONE => Big::zero(),
                    w => values[w].clone(),
                })
                .collect()
        };
        [col(0), col(1), col(2)]
    }

    /// The rows that do not hold for these columns, with the public
    /// numbers brought in on the public rows.
    pub fn failing(
        &self,
        k: &Clock,
        cols: &[Vec<Big>; 3],
        public: &[Big],
    ) -> Vec<usize> {
        let mut bad = Vec::new();
        for (i, g) in self.gates.iter().enumerate() {
            let (a, b, c) = (&cols[0][i], &cols[1][i], &cols[2][i]);
            let mut t = k.add(&k.mul(&g.ql, a), &k.mul(&g.qr, b));
            t = k.add(&t, &k.mul(&g.qo, c));
            t = k.add(&t, &k.mul(&g.qm, &k.mul(a, b)));
            t = k.add(&t, &g.qc);
            if i < self.public {
                t = k.sub(&t, &public[i]);
            }
            if !t.is_zero() {
                bad.push(i);
            }
        }
        bad
    }

    /// For each wire, the places that hold it, in row order: (column,
    /// row), column 0, 1, 2 for a, b, c. These are the copies.
    pub fn copies(&self) -> Vec<Vec<(usize, usize)>> {
        let mut at = vec![Vec::new(); self.wires];
        for (row, g) in self.gates.iter().enumerate() {
            for (col, &w) in g.wires.iter().enumerate() {
                if w != NONE {
                    at[w].push((col, row));
                }
            }
        }
        at
    }
}

/// Seat numbers: place (column, row) is seat w^row in column a, k1·w^row
/// in b and k2·w^row in c, so all 3n seats differ (k1 = 2 and k2 = 3, as
/// snarkjs's key says).
pub fn seats(k: &Clock, hours: &[Big]) -> [Vec<Big>; 3] {
    let times =
        |m: u64| hours.iter().map(|h| k.mul(h, &Big::from_u64(m))).collect();
    [hours.to_vec(), times(2), times(3)]
}

/// The plan for the shuffle: each place is sent to the seat of the next
/// place holding the same wire, round in a circle; an empty place, or a
/// wire used once, stays in its own seat.
pub fn plan(layout: &Layout, seats: &[Vec<Big>; 3]) -> [Vec<Big>; 3] {
    let mut sigma = seats.clone();
    for places in layout.copies() {
        for (i, &(col, row)) in places.iter().enumerate() {
            let (ncol, nrow) = places[(i + 1) % places.len()];
            sigma[col][row] = seats[ncol][nrow].clone();
        }
    }
    sigma
}

/// One row of the running product: the row's own factors multiplied,
/// the factors after the shuffle multiplied, and the running product
/// after this row.
#[derive(Clone, Debug)]
pub struct Step {
    pub own: Big,
    pub sent: Big,
    pub after: Big,
}

/// The running product, row by row. Each place turns into one number,
/// value + beta·seat + gamma; the row's own seats go on top, the seats the
/// plan sends its places to go underneath. Start at 1, multiply by each
/// row's top and divide by its bottom. If every copy holds, the tops and
/// the bottoms are the same numbers in another order, and the product
/// comes back to 1 after the last row.
pub fn running_product(
    k: &Clock,
    cols: &[Vec<Big>; 3],
    seats: &[Vec<Big>; 3],
    plan: &[Vec<Big>; 3],
    beta: &Big,
    gamma: &Big,
) -> Vec<Step> {
    let one = Big::from_u64(1);
    let factor =
        |v: &Big, seat: &Big| k.add(&k.add(v, &k.mul(beta, seat)), gamma);
    let mut z = one.clone();
    let mut steps = Vec::with_capacity(cols[0].len());
    for i in 0..cols[0].len() {
        let (mut own, mut sent) = (one.clone(), one.clone());
        for c in 0..3 {
            own = k.mul(&own, &factor(&cols[c][i], &seats[c][i]));
            sent = k.mul(&sent, &factor(&cols[c][i], &plan[c][i]));
        }
        // a bottom of 0 has no "one over": the product stops at 0
        z = match k.inv(&sent) {
            Some(s) => k.mul(&k.mul(&z, &own), &s),
            None => Big::zero(),
        };
        steps.push(Step {
            own,
            sent,
            after: z.clone(),
        });
    }
    steps
}
