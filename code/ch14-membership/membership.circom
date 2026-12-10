pragma circom 2.0.0;
// Chapter 14: "I am on the list, this is my vote, and this is my stub for
// this poll", without saying which member. circomlib's Poseidon (GPL-3.0,
// used, not copied) and a small Merkle check written here.
include "poseidon.circom";

// One step up the tree: put the running fingerprint on the left or the
// right of its neighbour (bit 0: we are on the left), and hash the pair.
template Up() {
    signal input cur;
    signal input sibling;
    signal input bit;
    signal output out;
    bit * (bit - 1) === 0;
    signal left;
    left <== cur + bit * (sibling - cur);
    component h = Poseidon(2);
    h.inputs[0] <== left;
    h.inputs[1] <== cur + sibling - left;
    out <== h.out;
}

template Membership(depth) {
    signal input root;          // public: the list's one fingerprint
    signal input nullifier;     // public: the stub, Poseidon(secret, poll)
    signal input poll;          // public: which poll
    signal input vote;          // public: 0 (no) or 1 (yes)
    signal input secret;        // Peggy's alone
    signal input path[depth];   // her neighbours on the way up
    signal input side[depth];   // 0: she is on the left at that level

    component leaf = Poseidon(1);
    leaf.inputs[0] <== secret;
    component up[depth];
    for (var i = 0; i < depth; i++) {
        up[i] = Up();
        up[i].cur <== i == 0 ? leaf.out : up[i - 1].out;
        up[i].sibling <== path[i];
        up[i].bit <== side[i];
    }
    root === up[depth - 1].out;

    component stub = Poseidon(2);
    stub.inputs[0] <== secret;
    stub.inputs[1] <== poll;
    nullifier === stub.out;

    vote * (vote - 1) === 0;    // the vote is a yes or a no, and is bound
}

component main {public [root, nullifier, poll, vote]} = Membership(3);
