//! Chapter 14, your turn: exercise 4, which says right or wrong.
//!   cargo run -q --release --example ch14_yourturn             # yours
//!   cargo run -q --release --example ch14_yourturn -- --answers
//! Exercises 1 and 2 are for a pencil (byhand.py checks them), exercise 3
//! is circom's. Answers: code/ch14-membership/answers/ (mum's tests check
//! them). To stay quick, this check does not make PLONK proofs: a ballot
//! whose circuit rows all hold is one Peggy's prover would prove (section
//! 14.7 makes the real proofs), and Victor's box screens the rest.

use mum::merkle::{self, Ballot, Tree};
use mum::poll::{BallotBox, Verdict};
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch14-membership/answers/mine.rs"]
pub mod answers;

/// YOUR CODE, exercise 4a: your club. Each member's secret, any whole
/// numbers you like, all different; 4, 8 or 16 of them (a tree needs a
/// power of two).
fn my_members() -> Vec<u64> {
    vec![] // your members here
}

/// YOUR CODE, exercise 4b: two cheats, refused for two different
/// reasons. You get the club's secrets (pretend you have stolen them all),
/// its tree and the poll's number, and every member has already voted.
/// Build two ballots (`merkle::Ballot`: root, nullifier, poll, vote,
/// secret, path) that try to get one more vote counted. `tree.path(i)`
/// gives member i's path, `merkle::nullifier(secret, poll)` a stub.
fn my_cheats(secrets: &[Big], tree: &Tree<Big>, poll: &Big) -> [Ballot; 2] {
    let _ = (secrets, poll);
    let honest = |_| Ballot {
        root: tree.root().clone(),
        nullifier: Big::zero(),
        poll: Big::zero(),
        vote: Big::zero(),
        secret: Big::zero(),
        path: tree.path(0),
    };
    [honest(0), honest(1)] // your two cheats here
}

pub type Members = fn() -> Vec<u64>;
pub type Cheats = fn(&[Big], &Tree<Big>, &Big) -> [Ballot; 2];

fn public(v: &Ballot) -> Vec<Big> {
    vec![
        v.root.clone(),
        v.nullifier.clone(),
        v.poll.clone(),
        v.vote.clone(),
    ]
}

/// What happens to one ballot: Peggy's own prover first (do the circuit's
/// rows hold?), then Victor's box (root, poll, stub).
fn judge(bx: &mut BallotBox, v: &Ballot) -> String {
    let b = merkle::circuit(v);
    let bad = b.r1cs.failing(&b.values);
    if let Some(r) = bad.first() {
        return format!("no proof: row {r} ({}) fails", b.r1cs.rows[*r].what);
    }
    let p = public(v);
    let verdict = bx.screen(&p);
    if verdict == Verdict::Counted {
        bx.seen.push(p[1].clone());
    }
    verdict.says().to_string()
}

pub fn check_all(members: Members, cheats: Cheats) -> Result<String, String> {
    let secrets: Vec<u64> = members();
    let n = secrets.len();
    if ![4, 8, 16].contains(&n) {
        return Err(format!("4a: {n} members; give 4, 8 or 16"));
    }
    if (1..n).any(|i| secrets[..i].contains(&secrets[i])) {
        return Err("4a: two members share a secret".into());
    }
    let secrets: Vec<Big> = secrets.iter().map(|&s| Big::from_u64(s)).collect();
    let leaves: Vec<Big> = secrets.iter().map(merkle::leaf).collect();
    let tree = Tree::build(leaves, merkle::pair);
    let poll = Big::from_u64(5);
    println!(
        "your club: {n} members, root {}...",
        &tree.root().to_dec()[..8]
    );
    let mut bx = BallotBox::new(tree.root().clone(), poll.clone());
    let mut rng = Seeded::new(14);
    for (i, s) in secrets.iter().enumerate() {
        let v = Ballot {
            root: tree.root().clone(),
            nullifier: merkle::nullifier(s, &poll),
            poll: poll.clone(),
            vote: Big::from_u64(rng.next_u64() % 2),
            secret: s.clone(),
            path: tree.path(i),
        };
        let said = judge(&mut bx, &v);
        if said != "counted" {
            return Err(format!("member {i}'s honest ballot: {said}"));
        }
    }
    println!("  every member votes once: {n} ballots counted");
    let mut reasons = Vec::new();
    for (i, v) in cheats(&secrets, &tree, &poll).iter().enumerate() {
        let said = judge(&mut bx, v);
        println!("  cheat {}: {said}", i + 1);
        if said == "counted" {
            return Err(format!("4b: cheat {} was counted", i + 1));
        }
        // "no proof: row 17 ..." and "no proof: row 400 ..." are one reason
        reasons.push(if said.starts_with("no proof") {
            "no proof".to_string()
        } else {
            said
        });
    }
    if reasons[0] == reasons[1] {
        return Err("4b: both cheats were refused for the same reason".into());
    }
    Ok(
        "2 right: your club's poll counts every member once, and your two \
        cheats are refused for two different reasons"
            .into(),
    )
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let r = if answers {
        check_all(answers::members, answers::cheats)
    } else {
        check_all(my_members, my_cheats)
    };
    match r {
        Ok(s) => println!("{s}"),
        Err(e) => {
            println!("not yet: {e}");
            std::process::exit(1);
        }
    }
}
