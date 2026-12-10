//! Chapter 14: a list of members as one fingerprint. Ralph Merkle's tree
//! (1979): hash each pair of fingerprints into one, then each pair of
//! those, up to a single root. To show "my fingerprint is in the list",
//! a member needs only her neighbour at each level on the way up: her
//! path, log2(n) fingerprints for n members.
//!
//! The tree is written once for any hash: the toy one on the 17-hour
//! clock that the chapter works by hand, and Poseidon.

use crate::circuit::Builder;
use crate::poseidon;
use crate::r1cs::Sum;
use crate::toolbox;
use veil::bignum::Big;

/// The chapter's toy hash on the 17-hour clock: h(a, b) = 3a + 5b + 7.
/// A toy only: anyone can run it backwards (it has no fifth power).
pub fn toy(a: u64, b: u64) -> u64 {
    (3 * a + 5 * b + 7) % 17
}

/// A tree: level 0 is the leaves, the last level is the root alone.
#[derive(Clone, Debug)]
pub struct Tree<T> {
    pub levels: Vec<Vec<T>>,
}

/// A member's way up: at each level, her neighbour and which side she
/// is on (false: she is on the left).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path<T> {
    pub neighbours: Vec<T>,
    pub right: Vec<bool>,
}

impl<T: Clone> Tree<T> {
    /// Hash pairs, level by level. The number of leaves must be a power
    /// of two (pad a short list with a filler leaf nobody owns).
    pub fn build(leaves: Vec<T>, h: impl Fn(&T, &T) -> T) -> Tree<T> {
        assert!(leaves.len().is_power_of_two(), "2, 4, 8, ... leaves");
        let mut levels = vec![leaves];
        while levels.last().map_or(0, Vec::len) > 1 {
            let below = levels.last().expect("a level");
            let up = below.chunks(2).map(|p| h(&p[0], &p[1])).collect();
            levels.push(up);
        }
        Tree { levels }
    }

    pub fn root(&self) -> &T {
        &self.levels[self.levels.len() - 1][0]
    }

    /// Leaf i's path: its neighbour at each level, bottom first.
    pub fn path(&self, mut i: usize) -> Path<T> {
        let mut p = Path {
            neighbours: Vec::new(),
            right: Vec::new(),
        };
        for level in &self.levels[..self.levels.len() - 1] {
            p.neighbours.push(level[i ^ 1].clone());
            p.right.push(i % 2 == 1);
            i /= 2;
        }
        p
    }
}

/// Climb from a leaf with a path: what Victor recomputes. The result
/// equals the root only if the leaf and the path are really in the tree.
pub fn climb<T: Clone>(leaf: &T, p: &Path<T>, h: impl Fn(&T, &T) -> T) -> T {
    let mut cur = leaf.clone();
    for (nb, &right) in p.neighbours.iter().zip(&p.right) {
        cur = if right { h(nb, &cur) } else { h(&cur, nb) };
    }
    cur
}

/// The real thing: Poseidon of a pair.
pub fn pair(a: &Big, b: &Big) -> Big {
    poseidon::hash(&[a.clone(), b.clone()])
}

/// A member's leaf: Poseidon of her secret alone.
pub fn leaf(secret: &Big) -> Big {
    poseidon::hash(std::slice::from_ref(secret))
}

/// Her stub for one poll: Poseidon(secret, poll). The same member in the
/// same poll always gets the same number; another poll, another number.
pub fn nullifier(secret: &Big, poll: &Big) -> Big {
    pair(secret, poll)
}

/// What a voter puts in the circuit: her secret and her path, and the
/// four public numbers.
#[derive(Clone, Debug)]
pub struct Ballot {
    pub root: Big,
    pub nullifier: Big,
    pub poll: Big,
    pub vote: Big,
    pub secret: Big,
    pub path: Path<Big>,
}

/// The membership circuit, with chapter 4's builder: "Poseidon(secret)
/// climbs with this path to the root; the stub is Poseidon(secret, poll);
/// the vote is 0 or 1". Public, in this order: root, nullifier, poll,
/// vote (as circom orders them in `membership.circom`).
pub fn circuit(v: &Ballot) -> Builder {
    let mut b = Builder::new(poseidon::clock());
    let root = b.public_big("root", v.root.clone());
    let stub = b.public_big("nullifier", v.nullifier.clone());
    let poll = b.public_big("poll", v.poll.clone());
    let vote = b.public_big("vote", v.vote.clone());
    let secret = b.private_big("secret", v.secret.clone());
    let mut cur = poseidon::in_circuit(&mut b, &[Sum::wire(secret)], "leaf");
    for (i, (nb, &right)) in
        v.path.neighbours.iter().zip(&v.path.right).enumerate()
    {
        let nb = b.private_big(&format!("path[{i}]"), nb.clone());
        let side = b.private(&format!("side[{i}]"), right as u64);
        let (cs, ns, ss) = (Sum::wire(cur), Sum::wire(nb), Sum::wire(side));
        toolbox::is_bit(&mut b, &ss, &format!("side[{i}] is 0 or 1"));
        // left = cur, or the neighbour when we are on the right
        let left =
            toolbox::select(&mut b, &ss, &ns, &cs, &format!("left[{i}]"));
        let rest = toolbox::sub(&b, &toolbox::add(&cs, &ns), &Sum::wire(left));
        cur = poseidon::in_circuit(
            &mut b,
            &[Sum::wire(left), rest],
            &format!("up[{i}]"),
        );
    }
    toolbox::equal(&mut b, &Sum::wire(cur), &Sum::wire(root), "the root");
    let h = poseidon::in_circuit(
        &mut b,
        &[Sum::wire(secret), Sum::wire(poll)],
        "stub",
    );
    toolbox::equal(&mut b, &Sum::wire(h), &Sum::wire(stub), "the stub");
    toolbox::is_bit(&mut b, &Sum::wire(vote), "the vote is 0 or 1");
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toy_tree_by_hand() {
        // §14.2: eight members' secrets, leaves h(s, 0), the root
        let secrets = [2u64, 5, 11, 4, 9, 13, 6, 15];
        let leaves: Vec<u64> = secrets.iter().map(|&s| toy(s, 0)).collect();
        let t = Tree::build(leaves.clone(), |a, b| toy(*a, *b));
        let p = t.path(4);
        assert_eq!(climb(&leaves[4], &p, |a, b| toy(*a, *b)), *t.root());
        assert_eq!(p.neighbours.len(), 3);
    }

    #[test]
    fn a_wrong_leaf_climbs_elsewhere() {
        let leaves: Vec<Big> =
            (1..=4u64).map(|s| leaf(&Big::from_u64(s))).collect();
        let t = Tree::build(leaves.clone(), pair);
        let p = t.path(2);
        assert_eq!(climb(&leaves[2], &p, pair), *t.root());
        assert_ne!(climb(&leaf(&Big::from_u64(9)), &p, pair), *t.root());
    }
}
