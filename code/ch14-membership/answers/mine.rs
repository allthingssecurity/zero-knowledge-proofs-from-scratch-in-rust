// The answers to chapter 14's Rust exercise (mum/examples/ch14_yourturn.rs
// includes this file; mum/tests/ch14_yourturn.rs checks it).

use mum::merkle::{self, Ballot, Tree};
use veil::bignum::Big;

/// Exercise 4a: the 4-member club of exercise 1, secrets 8, 2, 11 and 14.
pub fn members() -> Vec<u64> {
    vec![8, 2, 11, 14]
}

/// Exercise 4b: two ways to try for one more vote, both refused.
/// 1. Member 3 votes again, the other way: the same secret and poll give
///    the same stub, and Victor has kept it.
/// 2. A newcomer (secret 99) makes her own list with herself on it: her
///    proof would be fine, but for a root that is not the club's.
pub fn cheats(secrets: &[Big], tree: &Tree<Big>, poll: &Big) -> [Ballot; 2] {
    let again = Ballot {
        root: tree.root().clone(),
        nullifier: merkle::nullifier(&secrets[2], poll),
        poll: poll.clone(),
        vote: Big::from_u64(1),
        secret: secrets[2].clone(),
        path: tree.path(2),
    };
    let newcomer = Big::from_u64(99);
    let mut own: Vec<Big> = secrets.iter().map(merkle::leaf).collect();
    own[0] = merkle::leaf(&newcomer);
    let own_tree = Tree::build(own, merkle::pair);
    let outsider = Ballot {
        root: own_tree.root().clone(),
        nullifier: merkle::nullifier(&newcomer, poll),
        poll: poll.clone(),
        vote: Big::from_u64(1),
        secret: newcomer,
        path: own_tree.path(0),
    };
    [again, outsider]
}
