//! The answers to chapter 4's "Your turn", in code/ch04-circuits/answers/,
//! must pass the same checks the example runs.

#[path = "../examples/ch04_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

const ROWS: &str = include_str!("../../ch04-circuits/answers/rows.txt");
const BROKEN: &str = include_str!("../../ch04-circuits/answers/broken.txt");

#[test]
fn exercise_1_the_rows_hold_and_catch_the_cheats() {
    assert!(yourturn::check_rows(ROWS).is_ok());
    // without its last row, the range check lets x = 1 through
    let short: String = ROWS
        .lines()
        .take(ROWS.lines().count() - 1)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(yourturn::check_rows(&short).is_err());
    // without the product row, x = 7 and y = 12 would pass the range
    let first = ROWS.lines().position(|l| !l.starts_with('#')).unwrap();
    let no_product: String = ROWS
        .lines()
        .enumerate()
        .filter(|&(i, _)| i != first)
        .map(|(_, l)| l)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(no_product.lines().count(), ROWS.lines().count() - 1);
    assert!(yourturn::check_rows(&no_product).is_err());
    // the book's minus sign reads like the ASCII one
    assert!(yourturn::check_rows(&ROWS.replace("-2", "\u{2212}2")).is_ok());
}

#[test]
fn exercise_2_the_broken_witnesses() {
    let a: Vec<&str> = BROKEN.lines().filter(|l| !l.starts_with('#')).collect();
    assert!(yourturn::check_broken("a", a[0]).is_ok());
    assert!(yourturn::check_broken("b", a[1]).is_ok());
    assert!(yourturn::check_broken("a", "t2").is_err());
    // the witnesses really are broken where the answers say
    let r = yourturn::read_rows(ROWS).unwrap();
    let v = |w: &[i64]| -> Vec<veil::bignum::Big> {
        let c = mum::circuit::clock254();
        w.iter()
            .map(|&x| {
                let a = veil::bignum::Big::from_u64(x.unsigned_abs());
                if x < 0 {
                    c.sub(&veil::bignum::Big::zero(), &a)
                } else {
                    a
                }
            })
            .collect()
    };
    assert_eq!(r.failing(&v(&yourturn::BROKEN_A)), vec![4]);
    assert_eq!(r.failing(&v(&yourturn::BROKEN_B)), vec![5]);
}

#[test]
fn exercise_3_the_diagonal_rule() {
    let (added, x_bad, peggy_bad) =
        yourturn::try_rule(yourturn::answers::diagonals);
    assert_eq!(added, 72);
    assert_eq!(x_bad, 0);
    assert!(peggy_bad > 0);
}
