//! The answers to chapter 3's "Your turn", in code/ch03-one-message/answers/,
//! must pass the same checks the example runs.

#[path = "../examples/ch03_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

const NUMBERS: &str =
    include_str!("../../ch03-one-message/answers/numbers.txt");

fn numbers() -> Vec<u64> {
    NUMBERS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .flat_map(|l| l.split_whitespace())
        .map(|w| w.parse().unwrap())
        .collect()
}

#[test]
fn exercise_1_a_proof_by_hand() {
    let v = numbers();
    assert!(yourturn::check_schnorr(v[0], v[1]).is_ok());
    assert!(yourturn::check_schnorr(v[0], v[1] + 1).is_err());
}

#[test]
fn exercise_2_rewinding() {
    let x = numbers()[2];
    assert!(yourturn::check_rewind(x).is_ok());
    assert!(yourturn::check_rewind(x + 1).is_err());
}

#[test]
fn exercise_3_the_forgery_fools_only_the_careless_server() {
    let (weak, full) = yourturn::try_forgery(yourturn::answers::forge);
    assert!(weak);
    assert!(!full);
}

/// The proof `mum proof --save` wrote, in the chapter's folder, verifies
/// (byhand.py checks the same bytes with Python's own whole numbers).
#[test]
fn the_books_saved_proof_verifies() {
    use mum::clock::Setting;
    use mum::schnorr::{self, About, Hashing, Proof};
    use veil::bignum::Big;
    let text = include_str!("../../ch03-one-message/proof.txt");
    let field = |k: &str| {
        let line = text.lines().find(|l| l.starts_with(k)).unwrap();
        line.split_whitespace().nth(1).unwrap().to_string()
    };
    let bytes = |k: &str| Big::from_hex(&field(k)).unwrap();
    let set = Setting::ffdhe2048();
    let (y, t, s) = (bytes("y "), bytes("t "), bytes("s "));
    let session = Big::from_hex(&field("session")).unwrap();
    let session = session.to_be_bytes(32).unwrap();
    let user = field("user");
    let about = About {
        y: &y,
        who: user.as_bytes(),
        context: &session,
    };
    let p = Proof { t, s };
    assert!(schnorr::verify(&set, Hashing::Everything, &p, &about));
}
