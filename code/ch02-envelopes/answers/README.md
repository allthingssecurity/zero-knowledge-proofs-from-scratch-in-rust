# Chapter 2, your turn: answers

Try each exercise before you read its answer. `mum/tests/ch02_yourturn.rs`
checks the answers in `open.txt`, `rounds.txt` and the two New England files
(`cargo test -p mum`), and `byhand.py` prints every number below (its
section 2.10 lines).

## 1. Open an envelope

**Opening 3** is Peggy's: SHA-256 of its salt followed by the letters `blue`
gives Victor's envelope, `2d03a708...`. The other two give other bytes.

In Python, from the `code` folder:

    python3 -c '
    import hashlib
    env = "2d03a7082f6eb65d10a98be4466725393b9e171bfa92a016afed8911cfe0fb3c"
    s1 = "db9c559891948d2378bc927ded35455daad71e75cde2b88e6280938ad5a104f2"
    s2 = "caa69c1e0798ff49b9f5a07176645a03f3f8751c656739aecdf6c4e563d8e22d"
    for n, (s, c) in enumerate([(s1, "blue"), (s2, "red"), (s2, "blue")], 1):
        print(n, hashlib.sha256(bytes.fromhex(s) + c.encode()).hexdigest() == env)
    '

It prints `1 False`, `2 False`, `3 True`.

In Rust, `open.rs` (in this folder) does the same with `mum::commit::opens`.
Copy it to `mum/examples/open.rs` and run
`cargo run -q --release --example open`:

    opening 1: blue  no
    opening 2: red   no
    opening 3: blue  gives the envelope

What the three openings teach:

- Opening 1 claims the right colour, blue, with the wrong salt. Without
  Peggy's salt nobody can make the envelope's bytes, even knowing what is
  inside: that is why a guess of the colour alone tells Victor nothing
  (hiding comes from the salt).
- Openings 2 and 3 share a salt and differ only in the colour. The same salt
  with "red" gives different bytes, so Peggy cannot keep the envelope and
  change her story from blue to red: that is binding.

## 2. Count rounds with a pencil

**90 rounds.** With 7 borders and one bad one, the cheat passes a round with
probability 6/7.

1. Find how many rounds halve her chance, multiplying by 6/7 each time:
   (6/7)^2 = 0.7347, (6/7)^3 = 0.6297, (6/7)^4 = 0.5398,
   (6/7)^5 = 0.4627. That is below 1/2, so every 5 rounds at least halve it.
2. One in a million needs 20 halvings (2^20 = 1,048,576, as in chapter 1), so
   5 × 20 = 100 rounds are certainly enough. That is the safe pencil answer.
3. Close in on the fewest with a calculator, Python or the checker:
   (6/7)^89 = 1.101 × 10^-6 = 1.10 in a million, still too much;
   (6/7)^90 = 9.436 × 10^-7 = 0.94 in a million, below one in a million.

The checker agrees: `-- rounds 7 100` says "enough, but not the fewest",
`-- rounds 7 89` "too few", and `-- rounds 7 90` "right". It writes 9.436e-7
for 9.436 × 10^-7.

## 3. Colour a map of your own

`new-england.txt` is the map (seven borders) and `new-england-colouring.txt`
one colouring; `-- map` with the two files says "right: 6 regions, 7 borders;
Victor accepted all 90 rounds".

How to find a colouring by hand, as in section 2.3:

1. Start with Massachusetts (MA): it touches four states (NH, VT, RI, CT), the
   most of any. Colour it red.
2. NH and VT touch MA and each other, so they need the other two colours:
   NH green, VT blue.
3. RI and CT touch MA and each other too: RI green, CT blue (or the other way
   round).
4. Maine (ME) touches only NH (green), so it may be red or blue: a free
   choice. The answer file takes red.

Break it on purpose, for example by making CT green like RI, and Victor
catches the bad border CT-RI within a few rounds: with one bad border in 7,
each round catches it with probability 1/7.
