#!/usr/bin/env python3
"""Chapter 1's numbers, worked again by a second calculator (python3, standard
library only), in the order the chapter shows them. Every number the chapter
works by hand is printed here; the text and the figures must match it.
Lines marked "measured" repeat a count that mum printed and only redo the
arithmetic on it."""
import os
from fractions import Fraction as F
from math import comb, factorial

HERE = os.path.dirname(os.path.abspath(__file__))


def grid(name):
    rows = [l.strip() for l in open(os.path.join(HERE, name)) if l.strip() and not l.startswith("#")]
    return [0 if ch == "." else int(ch) for ch in "".join(rows)]


UNITS = ([[r * 9 + c for c in range(9)] for r in range(9)]
         + [[r * 9 + c for r in range(9)] for c in range(9)]
         + [[(b // 3 * 3 + i // 3) * 9 + b % 3 * 3 + i % 3 for i in range(9)] for b in range(9)])
PEERS = [set().union(*[u for u in UNITS if c in u]) - {c} for c in range(81)]


def count_solutions(g, limit=2):
    """Backtracking: fill the empty cell with the fewest fitting digits."""
    empty = [c for c in range(81) if g[c] == 0]
    if not empty:
        return 1
    fits = {c: [d for d in range(1, 10) if all(g[p] != d for p in PEERS[c])] for c in empty}
    c = min(empty, key=lambda c: len(fits[c]))
    n = 0
    for d in fits[c]:
        g[c] = d
        n += count_solutions(g, limit - n)
        g[c] = 0
        if n >= limit:
            break
    return n


def pencil_rules(g):
    """The two first rules of pencil solving: a cell with one fitting digit;
    a digit with one place left in a row, column or box. How many cells do
    they fill before they get stuck?"""
    g, filled = list(g), 0
    while True:
        progress = False
        for c in range(81):
            fits = [d for d in range(1, 10) if all(g[p] != d for p in PEERS[c])]
            if g[c] == 0 and len(fits) == 1:
                g[c], filled, progress = fits[0], filled + 1, True
        for u in UNITS:
            for d in range(1, 10):
                if d in [g[c] for c in u]:
                    continue
                spots = [c for c in u if g[c] == 0 and all(g[p] != d for p in PEERS[c])]
                if len(spots) == 1:
                    g[spots[0]], filled, progress = d, filled + 1, True
        if not progress:
            return filled


def one_in(p):
    return f"1 in {1 / p:,.0f}" if p.numerator == 1 else f"{p}"


puzzle = grid("sudoku.txt")
given = sum(1 for d in puzzle if d)
print(f"§intro puzzle: {given} given digits, {81 - given} empty cells")
print(f"§intro solutions of the puzzle: {count_solutions(list(puzzle))}")
print(f"§1.1 the two pencil rules fill {pencil_rules(puzzle)} of {81 - given} empty cells, then get stuck")
peggy = grid("peggy.txt")
assert all(sorted(peggy[c] for c in u) == list(range(1, 10)) for u in UNITS)
assert all(p == 0 or p == s for p, s in zip(puzzle, peggy))
print("§intro peggy.txt solves the puzzle: True")

# §1.1 a written proof: two odd numbers add up to an even number
a, b = 7, 9
m, n = (a - 1) // 2, (b - 1) // 2
print(f"§1.1 a = {a} = 2 · {m} + 1, b = {b} = 2 · {n} + 1; a + b = {a + b} = 2 · ({m} + {n} + 1) = 2 · {m + n + 1}")
odd = range(1, 100, 2)
assert all((x + y) % 2 == 0 and x + y == 2 * ((x - 1) // 2 + (y - 1) // 2 + 1) for x in odd for y in odd)
print(f"§1.1 every pair of odd numbers below 100 ({len(odd)} · {len(odd)} = {len(odd) ** 2:,} pairs) adds up to an even number")
print(f"§1.1 checking a filled grid: 27 groups · 9 cells = {27 * 9} cells read, and {given} given digits compared")
# measured by `cargo run -q --release --example ch01_check_vs_solve`
# (results/raw/ch01-check-vs-solve.txt); only the arithmetic is redone here
check_us, solve_ms, tries = 0.160, 3.5, 89_132
print(f"§1.1 measured: check {check_us:.3f} us, solve {solve_ms} ms: {solve_ms * 1000 / check_us:,.0f} times as long "
      f"(from the medians as printed, rounded); the solver wrote {tries:,} digits to keep {81 - given}")

# §1.3 the cheat's odds, halving every round
print("§1.3 rounds  cheat survives")
for k in range(1, 21):
    p = F(1, 2) ** k
    if k <= 5 or k >= 18 or k == 10:
        print(f"§1.3 {k:>2}  1/2^{k} = {p} = {one_in(p)}")
print(f"§1.3 1/2 · 1/2 = {F(1, 2) * F(1, 2)}; 1/4 · 1/2 = {F(1, 4) * F(1, 2)}; "
      f"1/8 · 1/2 = {F(1, 8) * F(1, 2)}; 1/16 · 1/2 = {F(1, 16) * F(1, 2)}")
print(f"§1.3 2^10 = {2**10:,}; 2^20 = 2^10 · 2^10 = {2**10:,} · {2**10:,} = {2**20:,}")
need = next(k for k in range(1, 64) if 2**k >= 10**6)
print(f"§1.3 fewest rounds for one in a million: {need} (2^{need - 1} = {2**(need - 1):,} is not enough)")
print(f"§1.3 guessing a six-digit code at the first try: 1 in 10^6 = 1 in {10**6:,}")
lotto = comb(59, 6)
need = next(k for k in range(1, 64) if 2**k >= lotto)
print(f"§1.3 a 6-from-59 lottery jackpot: 59 choose 6 = {lotto:,}; rounds to be rarer: {need} "
      f"(2^{need - 1} = {2**(need - 1):,}, 2^{need} = {2**need:,})")
print(f"§1.3 Peggy who knows the word: passes each round with probability 1, so 20 of 20")

# §1.4 the seeded generator, checked from a second implementation
M = 2**64
s = 0
outs = []
for _ in range(3):
    s = (s + 0x9E3779B97F4A7C15) % M
    z = s
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % M
    outs.append(f"{z ^ (z >> 31):016x}")
print(f"§1.4 SplitMix64 from seed 0: {', '.join(outs)}")

# §1.6 measuring the cave
games = 100 * 2**20
print(f"§1.6 games = 100 · 2^20 = {games:,}")
for k in (1, 2, 3, 10, 20):
    print(f"§1.6 expected caught in round {k}: {games:,} / 2^{k} = {games // 2**k:,}")
print(f"§1.6 expected survivors of 20 rounds: {games:,} / {2**20:,} = {games // 2**20}")
print(f"§1.6 measured 119 survivors: 1 in {games / 119:,.0f}")
seeds = [119, 98, 87, 113, 91, 88]
print(f"§1.6 measured six seeds: {' + '.join(map(str, seeds))} = {sum(seeds)} survivors in "
      f"6 · {games:,} = {6 * games:,} games, expected {6 * games // 2**20}: 1 in {6 * games / sum(seeds):,.0f}")

# §1.7 the cards
print(f"§1.7 attempt 1, one named unit, stuck grid with 2 bad rows of 27 units: caught {F(2, 27)}, "
      f"survives {F(25, 27)}")
k = next(k for k in range(1, 1000) if F(25, 27) ** k <= F(1, 10**6))
print(f"§1.7 attempt 1 repeated: (25/27)^{k - 1} = {float(F(25, 27) ** (k - 1)):.3g} is not yet one in a million, "
      f"(25/27)^{k} = {float(F(25, 27) ** k):.3g} is: {k} rounds")
print(f"§1.7 cards: 3 · 81 = {3 * 81}; packets: 9 rows + 9 columns + 9 boxes = {9 + 9 + 9}")
print(f"§1.7 cards of each digit: 3 · 9 = {3 * 9}; a pack has 4 of each, so {-(-27 // 4)} packs "
      f"({-(-27 // 4)} · 4 = {-(-27 // 4) * 4})")
pk = [2, 9, 1, 7, 5, 3, 4, 8, 6]
print(f"§1.7 measured packet, row 1 in §1.8's run: {' '.join(map(str, pk))} holds 1 to 9: {sorted(pk) == list(range(1, 10))}")
print(f"§1.7 orders of a packet of nine cards: 9! = 9 · 8 · ... · 1 = {factorial(9):,}")

# §1.9 the split cards: Victor deals 7, 7, 2 to row, column, box
cards = ["7", "7'", "2"]  # the two 7s are different cards
deals = [(a, b, c) for a in cards for b in cards for c in cards if len({a, b, c}) == 3]
print(f"§1.9 ways to deal three cards to row, column, box: 3 · 2 · 1 = {len(deals)}")
good = [d for d in deals if d[0] == "2"]
print(f"§1.9 deals that send the 2 to the row (which needs it): {len(good)} of {len(deals)}, {len(good)}/{len(deals)} = "
      f"{F(len(good), len(deals))}")
p = F(1, 3) * F(1, 3)
print(f"§1.9 both cells dealt right: 1/3 · 1/3 = {p}; caught {1 - p}")
runs = 900_000
print(f"§1.9 expected passes in {runs:,} runs: {runs:,} / 9 = {runs // 9:,}")
print(f"§1.9 measured 100,228 passes: 1 in {runs / 100_228:.3f}")
for k in (2, 6, 7):
    print(f"§1.9 {k} runs: (1/9)^{k} = {one_in(F(1, 9) ** k)}")

# §1.5 and §1.8 the anatomy of the two proofs
print(f"§1.5 one cave round: Victor's call (1 bit: left or right) and Peggy's exit (1 bit); "
      f"20 rounds = 20 · 2 = {20 * 2} bits = {20 * 2 // 8} bytes")
print(f"§1.8 one card run: Victor's deal, one of 3 · 2 · 1 = 6 orders on each of 81 cells, and 27 packets · 9 = "
      f"{27 * 9} cards turned up; written one value per byte, 81 + {27 * 9} = {81 + 27 * 9} bytes")

# §1.11 your turn
# 1. the broken "proof" that 2 = 1, line by line at a = b = 3: the first line whose two sides differ is the broken step
a = b = 3
lines = [
    (2, "a^2 = ab", a * a, a * b),
    (3, "a^2 - b^2 = ab - b^2", a * a - b * b, a * b - b * b),
    (4, "(a + b) · (a - b) = b · (a - b)", (a + b) * (a - b), b * (a - b)),
    (5, "a + b = b", a + b, b),
    (6, "2b = b", 2 * b, b),
    (7, "2 = 1", 2, 1),
]
for no, text, left, right in lines:
    print(f"§1.11 exercise 1, line {no} at a = b = 3: {text}: {left} = {right} {'true' if left == right else 'FALSE'}")
first = next(no for no, _, left, right in lines if left != right)
print(f"§1.11 exercise 1: the first false line is line {first}; line 4's a - b is {a - b}, and nobody may divide by 0")
assert first == 5
m, n = 3, 2
print(f"§1.11 exercise 1, your own proof, odd + even: 2 · {m} + 1 + 2 · {n} = {2 * m + 1 + 2 * n} = 2 · ({m} + {n}) + 1")
# 2. cave rounds for one in a billion
need = next(k for k in range(1, 64) if 2**k >= 10**9)
print(f"§1.11 exercise 2: one in a billion = 1 in 10^9 = 1 in {10**9:,}; fewest rounds {need} "
      f"(2^{need - 1} = {2**(need - 1):,} is not enough, 2^{need} = {2**need:,} is)")
# 3. a cheat's layout, against 1 in 9
print(f"§1.11 exercise 3: 90,000 runs at 1 in 9 = {90_000 // 9:,} passes expected; the best cheat passes 2 · 2 = 4 "
      f"of 6 · 6 = 36 deals = {F(4, 36)}")
print(f"§1.11 exercise 3: cards of each digit on the table: 9 cells · 3 = {9 * 3}; 27 packets of 1 to 9 hold "
      f"27 · 1 = 27 of each")
