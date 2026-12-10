# Chapter 10, "Your turn": answers

Try each exercise first. `python3 ch10-groth16/byhand.py` prints the
pencil numbers (the lines marked `§10.14`); `mum/tests/ch10_yourturn.rs`
checks every answer here.

## 1. A second proof by hand

The same setup as section 10.5 (on the 17-hour clock: s = 5, alpha = 3,
beta = 2, gamma = 4, delta = 6), the same Peggy (A(5) = 11, B(5) = 8, the
private part 14, the public part 4), but the masks swapped: m = 2, n = 1.

1. A = alpha + A(5) + m × delta = 3 + 11 + 2 × 6 = 26, and 26 − 17 = 9.
2. B = beta + B(5) + n × delta = 2 + 8 + 1 × 6 = 16.
3. C = private + n × A + m × B − m × n × delta
   = 14 + 1 × 9 + 2 × 16 − 2 × 1 × 6 = 14 + 9 + 32 − 12 = 43,
   and 43 − 34 = 9.
4. Left: A × B = 9 × 16 = 144 = 8 × 17 + 8, so 8.
5. Right: alpha × beta + public × gamma + C × delta
   = 3 × 2 + 4 × 4 + 9 × 6 = 6 + 16 + 54 = 76 = 4 × 17 + 8, so 8.

Both sides are 8: Victor accepts. The proof (9, 16, 9) looks nothing like
section 10.5's (3, 5, 13), yet it proves the same thing: that is what the
masks are for.

## 2. Your own circuit, proved by mum and checked by snarkjs

Chapter 5's "my secret number is between 18 and 120" is
`ch05-your-circuits/between.circom`, with the public numbers lo = 18 and
hi = 120 and the secret x = 19. From the `code` folder:

    sh ch10-groth16/prove.sh between

The script compiles it with circom (and circomlib's Num2Bits and
LessThan), makes the witness, runs mum's setup, proof and check, and asks
snarkjs. Expect two public numbers, `18, 120`, mum's `OK!`, snarkjs's
`OK!`, and then mum's `OK!` for snarkjs's own proof. Try x = 17 in the
script's input line: circom's witness program stops with `Assert Failed`
(17 is not above 17), so Peggy has no witness to prove with.

## 3. One byte in each part

Predictions first. A is a G1 point, so changing its last byte (31, the end
of x) moves x, and y² = x³ + 3 no longer holds: refused before any
pairing. The same for C (byte 255, the end of its y). B's byte 95 is the
last byte of x's i part: the G2 point leaves its curve, also refused. Run:

    cargo run -q --release -- groth16 anatomy lab/out/ch10/sudoku9-vk.json \
        lab/out/ch10/sudoku9-public.json lab/out/ch10/sudoku9-proof.json \
        --flip 31

and the same with `--flip 95` and `--flip 255`:

    byte 31 (in A) changed: refused: A not on the curve: y^2 is not x^3 + 3
    byte 95 (in B) changed: refused: B not on the twisted curve
    byte 255 (in C) changed: refused: C not on the curve: y^2 is not x^3 + 3

No single changed byte ever reaches the pairings (section 10.11 tries all
256). To get past the first checks a change must give a real point, such
as −A or C + G1, and then the pairing check rejects it.

## 4. The waste proves "x = 4"

`mine.rs`, `forge`: take the cheat's own A and B, the ones her prover
would make from x = 4 without masks (alpha + A(s) and beta + B(s), each a
sum of her wire values times the wires' pieces), and solve Victor's
check for C in the open:

    C × delta = A × B − alpha × beta − (1 × tie of one + 35 × tie of out)

Dividing by delta is the step only the waste allows. Victor accepts a
proof for 35 made from x = 4: `cargo run -q --release --example
ch10_yourturn -- --answers` prints

    4 right: Victor accepts your proof for 35, made from x = 4 and the waste

Her x played no part in it: the forger of section 10.13 picks A and B at
random and gets the same result.
