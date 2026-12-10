//! Chapter 4, your turn: three exercises that say right or wrong.
//!   cargo run -q --release --example ch04_yourturn            # all three
//!   cargo run -q --release --example ch04_yourturn -- rows FILE
//!   cargo run -q --release --example ch04_yourturn -- broken a WIRE
//!   cargo run -q --release --example ch04_yourturn -- broken b NUMBER
//!   cargo run -q --release --example ch04_yourturn -- --answers
//! Exercise 3 is the function `my_rule` below: write it, then run the
//! example. Answers: code/ch04-circuits/answers/ (tests check them).

use mum::circuit::{self, Builder};
use mum::r1cs::{R1cs, Row, Sum};
use veil::bignum::Big;

#[path = "../../ch04-circuits/answers/diagonal.rs"]
pub mod answers;

/// YOUR RULE for a diagonal Sudoku: add the rows that make both long
/// diagonals (r1c1 to r9c9, and r1c9 to r9c1) hold 1 to 9. `cell[i]` is
/// the wire of cell i, numbered 0 to 80 row by row. The tools:
/// `b.diff(w1, w2)` is the sum w1 - w2, and `b.not_zero(&sum, name, what)`
/// adds a wire holding 1 / sum and the row sum * (1 / sum) = 1.
fn my_rule(b: &mut Builder, cell: &[usize]) {
    let _ = (b, cell); // write your rows here
}

pub const WIRES: [&str; 8] = ["one", "n", "x", "y", "t0", "t1", "t2", "t3"];

/// Exercise 1's wires for x and y, with the helpers as the text defines
/// them: t0 = (x - 2)(x - 3), t1 = t0 (x - 4), t2 = t1 (x - 5),
/// t3 = t2 (x - 6).
pub fn witness(x: i64, y: i64) -> Vec<i64> {
    let t0 = (x - 2) * (x - 3);
    let (t1, t2) = (t0 * (x - 4), t0 * (x - 4) * (x - 5));
    vec![1, 91, x, y, t0, t1, t2, t2 * (x - 6)]
}

/// A number, negative ones included, as an hour on the 254-bit clock.
fn hour(v: i64) -> Big {
    let c = circuit::clock254();
    let a = Big::from_u64(v.unsigned_abs());
    if v < 0 { c.sub(&Big::zero(), &a) } else { a }
}

/// Rows written as in answers/rows.txt: 8 weights | 8 | 8 per line.
pub fn read_rows(text: &str) -> Result<R1cs, String> {
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut sums = Vec::new();
        for part in line.split('|') {
            let mut sum = Sum::default();
            let words: Vec<&str> = part.split_whitespace().collect();
            if words.len() != 8 {
                return Err(format!(
                    "line {}: each part needs 8 weights",
                    i + 1
                ));
            }
            for (w, word) in words.iter().enumerate() {
                // the book prints minus as −; accept it as well as -
                let k: i64 =
                    word.replace('\u{2212}', "-").parse().map_err(|_| {
                        format!("line {}: not a number: {word}", i + 1)
                    })?;
                if k != 0 {
                    sum.0.push((w, hour(k)));
                }
            }
            sums.push(sum);
        }
        if sums.len() != 3 {
            return Err(format!("line {}: expected a | b | c", i + 1));
        }
        let c = sums.pop().expect("three");
        let b = sums.pop().expect("three");
        let a = sums.pop().expect("three");
        rows.push(Row {
            a,
            b,
            c,
            what: format!("your row {}", rows.len() + 1),
        });
    }
    Ok(R1cs {
        clock: circuit::clock254(),
        names: WIRES.iter().map(|s| s.to_string()).collect(),
        public: 1,
        rows,
    })
}

fn values(w: &[i64]) -> Vec<Big> {
    w.iter().map(|&v| hour(v)).collect()
}

/// Exercise 1: Peggy's witness must pass every row, and each cheat
/// (a factor 1, an x outside 2 to 7, or a good x with a wrong y) must
/// fail at least one.
pub fn check_rows(text: &str) -> Result<String, String> {
    let r = read_rows(text)?;
    if r.rows.is_empty() {
        return Err("no rows yet".into());
    }
    let bad = r.failing(&values(&witness(7, 13)));
    if let Some(&i) = bad.first() {
        return Err(format!("Peggy's x = 7, y = 13 fails your row {}", i + 1));
    }
    for (x, y) in [(1, 91), (91, 1), (13, 7), (7, 12)] {
        let mut cheats = vec![witness(x, y)];
        let mut zero = witness(x, y);
        zero[7] = 0; // a cheat may write any helper value she likes
        cheats.push(zero);
        for w in cheats {
            if r.failing(&values(&w)).is_empty() {
                return Err(format!(
                    "a cheat with x = {x}, y = {y} passes every row \
                     (helpers {:?})",
                    &w[4..]
                ));
            }
        }
    }
    Ok(format!(
        "right: {} rows; Peggy's witness passes them all, and the cheats \
         x = 1, 91 and 13, and x = 7 with y = 12, each fail one",
        r.rows.len()
    ))
}

/// Exercise 2's two witnesses, in the order of WIRES.
pub const BROKEN_A: [i64; 8] = [1, 91, 7, 13, 20, 60, 120, 100];
pub const BROKEN_B: [i64; 8] = [1, 91, 1, 91, 2, -6, 24, -120];

pub fn check_broken(which: &str, answer: &str) -> Result<String, String> {
    match (which, answer.trim()) {
        ("a", "t3") => Ok("right: t2 * (x - 6) = 120 * 1 = 120, but t3 \
                           holds 100, so the row that defines t3 fails"
            .into()),
        ("a", w) if WIRES.contains(&w) => {
            Err(format!("{w} is not the wrong one"))
        }
        ("b", "720") => Ok("right: t3 * (x - 7) = -120 * -6 = 720, not 0: \
                            x = 1 is not one of 2 to 7"
            .into()),
        ("b", _) => Err("not that number: work out t3 * (x - 7)".into()),
        _ => Err("usage: broken a WIRE, or broken b NUMBER".into()),
    }
}

const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
const PEGGY: &str = include_str!("../../ch01-cave/peggy.txt");
const X_PUZZLE: &str = include_str!("../../ch04-circuits/xsudoku.txt");
const X_SOLVED: &str = include_str!("../../ch04-circuits/xsudoku-solution.txt");

/// Exercise 3: the Sudoku circuit plus a rule, on a diagonal Sudoku and on
/// Peggy's grid. Returns (new rows, failing rows on the diagonal grid,
/// failing rows on Peggy's).
pub fn try_rule(rule: fn(&mut Builder, &[usize])) -> (usize, usize, usize) {
    let run = |puzzle: &str, grid: &str| {
        let p = circuit::read_grid(puzzle, 9).expect("grid");
        let g = circuit::read_grid(grid, 9).expect("grid");
        let mut b = circuit::sudoku(9, &p, &g);
        let before = b.r1cs.rows.len();
        let cell: Vec<usize> = (0..81).map(|i| 82 + i).collect();
        rule(&mut b, &cell);
        let bad = b.r1cs.failing(&b.values).len();
        (b.r1cs.rows.len() - before, bad)
    };
    let (added, x_bad) = run(X_PUZZLE, X_SOLVED);
    let (_, peggy_bad) = run(PUZZLE, PEGGY);
    (added, x_bad, peggy_bad)
}

fn report_rule(label: &str, rule: fn(&mut Builder, &[usize])) {
    let (added, x_bad, peggy_bad) = try_rule(rule);
    println!("{label}");
    println!("  rows added: {added} (1,701 before)");
    println!("  a diagonal Sudoku (xsudoku-solution.txt): {x_bad} rows fail");
    println!(
        "  Peggy's grid, whose diagonals repeat digits: {peggy_bad} rows fail"
    );
    if added == 0 {
        println!("  no rows yet: write my_rule");
    } else if x_bad == 0 && peggy_bad > 0 {
        println!("  right: the diagonal grid passes and Peggy's is caught");
    } else {
        println!(
            "  not yet: the diagonal grid must pass and Peggy's must fail"
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match a.as_slice() {
        ["rows", file] => std::fs::read_to_string(file)
            .map_err(|e| format!("{file}: {e}"))
            .and_then(|t| check_rows(&t)),
        ["broken", which, answer] => check_broken(which, answer),
        ["--answers"] => {
            report_rule(
                "The answer's rule (answers/diagonal.rs)",
                answers::diagonals,
            );
            Ok(String::new())
        }
        [] => {
            println!("1. Rows for x * y = 91 with x one of 2 to 7. Wires:");
            println!("   {}", WIRES.join(" "));
            println!(
                "   Peggy's values: 1, 91, 7, 13, and the four helpers \
                 you work out"
            );
            println!("   write them in a file, then: -- rows FILE");
            println!("2. Two broken witnesses for the same wires:");
            println!(
                "   (a) {:?}: which wire is wrong? -- broken a WIRE",
                BROKEN_A
            );
            println!(
                "   (b) {:?}: the failing row's left side? -- broken b N",
                BROKEN_B
            );
            report_rule("3. Your diagonal rule (my_rule)", my_rule);
            Ok(String::new())
        }
        _ => {
            Err("usage: rows FILE | broken a WIRE | broken b N | --answers"
                .into())
        }
    };
    match result {
        Ok(s) if s.is_empty() => {}
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("wrong: {e}");
            std::process::exit(1);
        }
    }
}
