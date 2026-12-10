//! Chapter 5, your turn: the Rust exercises, which say right or wrong.
//!   cargo run -q --release --example ch05_yourturn             # yours
//!   cargo run -q --release --example ch05_yourturn -- --answers
//! Write the three functions below, then run the example. Exercise 1 is
//! for a pencil (byhand.py checks it). Answers:
//! code/ch05-your-circuits/answers/ (mum's tests check them).

use mum::circuit::{Builder, clock254};
use mum::r1cs::Sum;
use mum::toolbox::{bits, equal, select};
use veil::bignum::Big;

#[path = "../../ch05-your-circuits/answers/mine.rs"]
pub mod answers;

/// YOUR CIRCUIT for 2a: "x is not zero, and x times x is 49". `x` is the
/// wire of Peggy's secret number. Tools: `b.not_zero(&sum, name, what)`,
/// `b.require(&a, &b, &c, what)`, `mum::toolbox::number(b, 49)`.
fn my_square(b: &mut Builder, x: usize) {
    let _ = (b, x); // write your rows here
}

/// YOUR CIRCUIT for 2b: the larger of x and y, two 8-bit numbers (their
/// bits are checked already). Return the wire that holds the larger one.
/// Tools: `mum::toolbox::less_than` and `mum::toolbox::select`.
fn my_max(b: &mut Builder, x: usize, y: usize) -> usize {
    let _ = (b, y); // write your rows here
    x
}

/// YOUR FIX for 3: the rows the shop's circuit is missing. `member` is
/// the wire of Peggy's secret "am I a member?".
fn my_fix(b: &mut Builder, member: usize) {
    let _ = (b, member); // write the missing rows here
}

pub type Square = fn(&mut Builder, usize);
pub type Max = fn(&mut Builder, usize, usize) -> usize;

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

fn holds(b: &Builder) -> bool {
    b.r1cs.failing(&b.values).is_empty()
}

/// The square circuit with x as Peggy's secret: does every row hold?
pub fn square_holds(rule: Square, x: Big) -> (usize, bool) {
    let mut b = Builder::new(clock254());
    let w = b.private_big("x", x);
    rule(&mut b, w);
    (b.r1cs.rows.len(), holds(&b))
}

pub fn check_square(rule: Square) -> Result<String, String> {
    let minus_7 = clock254().sub(&Big::zero(), &n(7));
    let (rows, seven) = square_holds(rule, n(7));
    if rows == 0 {
        return Err("2a: no rows yet".into());
    }
    if !seven {
        return Err("2a: Peggy's x = 7 fails a row".into());
    }
    for x in [0, 1, 8, 49] {
        if square_holds(rule, n(x)).1 {
            return Err(format!("2a: a cheat with x = {x} passes"));
        }
    }
    let other = if square_holds(rule, minus_7).1 {
        "; x = -7 passes too: is that a bug? (see the answers)"
    } else {
        ""
    };
    Ok(format!(
        "2a right: {rows} rows; x = 7 passes, x = 0, 1, 8 and 49 fail{other}"
    ))
}

/// The max circuit on two 8-bit numbers: (rows, every row holds, the
/// value of the returned wire, rows that fail if that wire lies).
pub fn max_run(rule: Max, x: u64, y: u64) -> (usize, bool, Big, usize) {
    let mut b = Builder::new(clock254());
    let (xw, yw) = (b.private("x", x), b.private("y", y));
    bits(&mut b, &Sum::wire(xw), 8, "xbits");
    bits(&mut b, &Sum::wire(yw), 8, "ybits");
    let before = b.r1cs.rows.len();
    let out = rule(&mut b, xw, yw);
    let mut lie = b.values.clone();
    lie[out] = n(x.max(y) + 1);
    let caught = b.r1cs.failing(&lie).len();
    let value = b.values[out].clone();
    (b.r1cs.rows.len() - before, holds(&b), value, caught)
}

pub fn check_max(rule: Max) -> Result<String, String> {
    let mut rows = 0;
    for (x, y) in [(3, 9), (9, 3), (5, 5), (200, 100), (0, 255)] {
        let (r, ok, value, caught) = max_run(rule, x, y);
        rows = r;
        if r == 0 {
            return Err("2b: no rows yet".into());
        }
        if !ok {
            return Err(format!("2b: max({x}, {y}): a row fails"));
        }
        if value != n(x.max(y)) {
            return Err(format!("2b: max({x}, {y}) is {}", value.to_dec()));
        }
        if caught == 0 {
            return Err(format!(
                "2b: max({x}, {y}): a cheat writes another answer and \
                 every row still holds"
            ));
        }
    }
    Ok(format!(
        "2b right: {rows} rows; max is right on all 5 pairs"
    ))
}

/// The shop's circuit: members pay 80, everyone else 100, and Peggy
/// proves the price she pays without saying whether she is a member.
pub fn shop(member: u64, price: u64, fix: Square) -> Builder {
    let mut b = Builder::new(clock254());
    let price = b.public("price", price);
    let member = b.private("member", member);
    let (eighty, hundred) = (mum::toolbox::number(&b, 80), {
        mum::toolbox::number(&b, 100)
    });
    let m = Sum::wire(member);
    let out = select(&mut b, &m, &eighty, &hundred, "pays");
    equal(&mut b, &Sum::wire(out), &Sum::wire(price), "pays the price");
    fix(&mut b, member);
    b
}

pub fn check_fix(fix: Square) -> Result<String, String> {
    for (member, price) in [(1, 80), (0, 100)] {
        if !holds(&shop(member, price, fix)) {
            return Err(format!(
                "3: a real shopper (member {member}, price {price}) \
                 fails a row now"
            ));
        }
    }
    for (member, price) in [(5, 0), (2, 60), (3, 40)] {
        if holds(&shop(member, price, fix)) {
            return Err(format!(
                "3: a cheat with member = {member} pays {price}, and every \
                 row holds"
            ));
        }
    }
    let rows = shop(1, 80, fix).r1cs.rows.len();
    Ok(format!(
        "3 right: {rows} rows; the cheats who pay 0, 60 or 40 fail"
    ))
}

fn no_fix(_: &mut Builder, _: usize) {}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (sq, mx, fx): (Square, Max, Square) = if args.is_empty() {
        (my_square, my_max, my_fix)
    } else if args == ["--answers"] {
        (answers::square, answers::max, answers::fix)
    } else {
        eprintln!("usage: ch05_yourturn [--answers]");
        std::process::exit(2);
    };
    println!("3. The shop's circuit as it stands: a cheat says member = 5");
    let b = shop(5, 0, no_fix);
    let clock = clock254();
    let show = |v: &Big| {
        let neg = clock.sub(&Big::zero(), v);
        if v.bits() < 64 {
            v.to_dec()
        } else {
            format!("-{}", neg.to_dec())
        }
    };
    for (i, row) in b.r1cs.rows.iter().enumerate() {
        let [x, y, z] = b.r1cs.sides(row, &b.values);
        let ok = if b.r1cs.holds(row, &b.values) {
            "holds"
        } else {
            "FAILS"
        };
        let (x, y, z) = (show(&x), show(&y), show(&z));
        // the select row in the shop's own names
        let what = if i == 0 {
            "member * (80 - 100) = price - 100"
        } else {
            row.what.as_str()
        };
        println!("   row {}: {what}: {x} * {y} = {z}  {ok}", i + 1);
    }
    println!("   and pays 0");
    let mut wrong = 0;
    for r in [check_square(sq), check_max(mx), check_fix(fx)] {
        match r {
            Ok(s) => println!("{s}"),
            Err(e) => {
                println!("not yet: {e}");
                wrong += 1;
            }
        }
    }
    if wrong > 0 {
        std::process::exit(1);
    }
}
