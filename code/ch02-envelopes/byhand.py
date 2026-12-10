#!/usr/bin/env python3
"""Chapter 2's numbers, worked again in Python (standard library only).

A second calculator that shares no code with mum: every number the chapter
works by hand, in the order the chapter shows it. Optional for the reader:
python3 code/ch02-envelopes/byhand.py
"""
import hashlib
import itertools
import math
from fractions import Fraction

M64 = (1 << 64) - 1


def splitmix(seed):
    """Chapter 1's seeded generator (SplitMix64), written again."""
    state = seed
    while True:
        state = (state + 0x9E3779B97F4A7C15) & M64
        z = state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M64
        yield z ^ (z >> 31)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def commas(n):
    return f"{n:,}"


# §2.2 fingerprints
print("§2.2 SHA-256('abc')   =", sha(b"abc"))
print("§2.2 SHA-256('abd')   =", sha(b"abd"))
a, b = hashlib.sha256(b"abc").digest(), hashlib.sha256(b"abd").digest()
diff = sum(bin(x ^ y).count("1") for x, y in zip(a, b))
print(f"§2.2 'abc' and 'abd' fingerprints differ in {diff} of 256 bits")
print("§2.2 SHA-256('green') =", sha(b"green"))
print(f"§2.2 32 bytes = 32 · 8 = 256 bits; 2^256 = {2**256:.3e}, "
      f"a number with {len(str(2**256))} digits")
for c in ["red", "green", "blue"]:
    print(f"§2.2 Victor's guess {c:<5} -> {sha(c.encode())[:16]}...")

# §2.2 the salted envelope, with the book's seed
g = splitmix(20261210)
salt = b"".join(next(g).to_bytes(8, "big") for _ in range(4))
print("§2.2 salt (seed 20261210) =", salt.hex())
print("§2.2 SHA-256(salt + 'green') =", sha(salt + b"green"))
print("§2.2 Victor would need to guess 2^256 salts for each colour")
print(f"§2.2 1,000,000 tries: expect a best match of about log2(1,000,000) "
      f"= {math.log2(1e6):.2f} leading bits")
print("§2.2 one salt matches the first k bits with chance 1/2^k: "
      + ", ".join(f"k = {k}: {Fraction(1, 2**k)}" for k in (1, 2, 3)) +
      f", k = 20: 1/{2**20:,}; so among 2^20 = {2**20:,} tries, about one "
      "matches 20 bits")
print(f"§2.2 a match of all 256 bits: 1 in 2^256 per try")

# §2.3 the maps
aus = [("WA", "NT"), ("WA", "SA"), ("NT", "SA"), ("NT", "QLD"), ("SA", "QLD"),
       ("SA", "NSW"), ("SA", "VIC"), ("QLD", "NSW"), ("NSW", "VIC"),
       ("NSW", "ACT")]
regions = ["WA", "NT", "SA", "QLD", "NSW", "VIC", "ACT", "TAS"]
print(f"§2.3 Australia: {len(regions)} regions, {len(aus)} borders")
proper = 0
for cols in itertools.product(range(3), repeat=len(regions)):
    c = dict(zip(regions, cols))
    proper += all(c[x] != c[y] for x, y in aus)
print(f"§2.3 3^8 = {3**8} colourings to try; proper ones: {proper}")
print(f"§2.3 by hand: WA, NT, SA all different: 3 · 2 · 1 = 6; then QLD, NSW, "
      f"VIC forced; ACT 2 ways; TAS 3 ways: 6 · 2 · 3 = {6 * 2 * 3}")
nev = [("NV", "OR"), ("NV", "ID"), ("NV", "UT"), ("NV", "AZ"), ("NV", "CA"),
       ("OR", "ID"), ("ID", "UT"), ("UT", "AZ"), ("AZ", "CA"), ("CA", "OR")]
states = ["NV", "OR", "ID", "UT", "AZ", "CA"]
best, good = 99, 0
for cols in itertools.product(range(3), repeat=len(states)):
    c = dict(zip(states, cols))
    bad = sum(c[x] == c[y] for x, y in nev)
    best, good = min(best, bad), good + (bad == 0)
print(f"§2.3 Nevada map: {len(nev)} borders; 3^6 = {3**6} colourings, "
      f"{good} proper, the best has {best} bad border")

# §2.4 one round, and many
print("§2.4 a cheat with 1 bad border of 10: caught 1/10, passes 9/10 a round")
p = Fraction(1)
for k in range(1, 8):
    p *= Fraction(9, 10)
    print(f"§2.4 0.9^{k} = {float(p):.7g}")
print("§2.4 0.9^7 < 1/2: every 7 rounds at least halve the cheat's chance")
print(f"§2.4 7 · 20 = 140 rounds: 0.9^140 < (1/2)^20 = 1/{2**20:,}")
n = 0
while Fraction(9, 10) ** n * 10**6 > 1:
    n += 1
print(f"§2.4 fewest rounds for 1 in a million: {n} "
      f"(0.9^{n - 1} = {0.9 ** (n - 1):.3e}, 0.9^{n} = {0.9 ** n:.3e})")
print(f"§2.4 one round on the wire: 8 · 32 + 4 + 2 · 33 = {8 * 32 + 4 + 2 * 33} "
      "bytes")
games = 100_000
for k in [1, 2, 3, 4, 5, 10, 20, 50]:
    print(f"§2.6 of {commas(games)} games, expected caught in round {k}: "
          f"{games * 0.9 ** (k - 1) / 10:.1f}")
print(f"§2.6 expected to survive all 132: {games * 0.9 ** 132:.2f}")
print("§2.6 average round a cheat is caught: 1 / (1/10) = 10")
print("§2.7 a sly Victor: the faker guesses his border right 1 time in 10, "
      "so about 10 tries a round")

# §2.7 the simulator's tapes
N = 60_000
print(f"§2.7 {commas(N)} rounds: expected {commas(N // 10)} per border, "
      f"{commas(N // 6)} per ordered colour pair (3 · 2 = 6 pairs)")
print("§2.7 a fake border: first colour 3 ways, second 2 ways: 6 pairs, 1/6 each")

# §2.8 the Sudoku as a map
for size, box in [(4, 2), (9, 3)]:
    nb = (size - 1) + (size - 1) + (box - 1) * (box - 1)
    print(f"§2.8 {size} · {size}: a cell has {size - 1} + {size - 1} + "
          f"{(box - 1) * (box - 1)} = {nb} neighbours; "
          f"{size * size} · {nb} / 2 = {size * size * nb // 2} borders")


def rounds(E, odds):
    lo = Fraction(E - 1, E)
    n = math.floor(math.log(odds) / -math.log(1 - 1 / E)) - 2
    while lo ** n * odds > 1:
        n += 1
    return n


for E in [56, 57, 810, 811]:
    print(f"§2.8 challenges {E}: rounds for 1 in a million "
          f"{commas(rounds(E, 10**6))}, for 1 in 2^40 {commas(rounds(E, 2**40))}")
print(f"§2.8 2^40 = {commas(2**40)}, about {2**40:.1e} (one in a trillion "
      f"is 1 in 10^12)")
E = 811
print(f"§2.8 from §2.4: 7 rounds halve a cheat with 1 bad border in 10: "
      f"7 / 10 = {7 / 10} rounds per border")
print(f"§2.8 ln 2 = {math.log(2):.4f}, a little under 0.7")
print(f"§2.8 halving rule: (810/811)^562 = {(810 / 811) ** 562:.4f}, "
      f"0.69 · 811 = {0.69 * 811:.0f}")
print(f"§2.8 9 · 9: 81 · 20 = {81 * 20}, counted twice: {81 * 20} / 2 = {81 * 10}")
print(f"§2.8 40 halvings: 40 · 0.69 · 811 = {40 * 0.69 * 811:.1f}")
print(f"§2.8 givens checks expected in 22,472 rounds: 22,472 / 811 = "
      f"{22472 / 811:.1f}")
print(f"§2.8 mini round: 16 · 32 + 4 + 2 · 33 = {16 * 32 + 4 + 66}; "
      f"givens check: 16 · 32 + 4 + 5 · 33 = {16 * 32 + 4 + 5 * 33}")
print(f"§2.8 mini transcript, 1,567 rounds with 25 givens checks: "
      f"{commas(1542 * 582 + 25 * 681)} bytes")
br, gr = 81 * 32 + 4 + 66, 81 * 32 + 4 + 24 * 33
print(f"§2.8 9 · 9 round: 81 · 32 + 4 + 2 · 33 = {br}; "
      f"givens check: 81 · 32 + 4 + 24 · 33 = {gr}")
tot = (22472 - 27) * br + 27 * gr
print(f"§2.8 22,445 · 2,662 = {commas(22445 * br)}; 27 · 3,388 = "
      f"{commas(27 * gr)}; sum {commas(tot)}")
print(f"§2.8 9 · 9 transcript, 22,472 rounds with 27 givens checks: "
      f"{commas(tot)} bytes = {tot / 2**20:.1f} MiB")
print(f"§2.8 envelopes sealed: 81 · 22,472 = {commas(81 * 22472)}")
print(f"§2.8 the stuck grid: 2 bad borders of 811, caught 2/811 a round, "
      f"on average in round {811 / 2}")
print(f"§2.9 if each round trip took 50 ms: 22,472 · 0.05 = "
      f"{22472 * 0.05:.1f} s = {22472 * 0.05 / 60:.1f} minutes")

# §2.9 the textbook route through 3 colours (research/facts.md, 8)
V, E = 38_397, 87_834
r = rounds(E, 2**40)
per = 32 * V + 4 + 66
print(f"§2.9 3-colour map of the 9 · 9 grid: {commas(V)} regions, {commas(E)} borders, "
      f"{commas(r)} rounds")
print(f"§2.9 one round: {commas(V)} · 32 + 4 + 66 = {commas(per)} bytes; "
      f"all: {commas(per * r)} bytes = {per * r / 2**40:.2f} TiB")
print(f"§2.9 envelopes sealed: {commas(V)} · {commas(r)} = {commas(V * r)}")
print(f"§2.9 sealing alone at 273 ns an envelope (measured, §2.8): "
      f"{commas(V * r)} · 273 ns = {V * r * 273e-9:,.0f} s = "
      f"{V * r * 273e-9 / 3600:.1f} hours")
print(f"§2.9 a TiB is 2^40 = {commas(2**40)} bytes; a MiB is 2^20 = "
      f"{commas(2**20)} bytes")
print(f"§2.9 compared with the direct map: {r / 22472:.0f} times the rounds, "
      f"{per * r / tot:,.0f} times the bytes")

# §2.10 your turn (answers: try them first)
# 1. the three openings ch02_yourturn prints: salts from seed 2026, as in mum
g = splitmix(2026)
s1, s2 = (b"".join(next(g).to_bytes(8, "big") for _ in range(4))
          for _ in range(2))
env = hashlib.sha256(s2 + b"blue").digest()
print(f"§2.10 exercise 1: Victor's envelope {env.hex()}")
for i, (salt, colour) in enumerate([(s1, "blue"), (s2, "red"), (s2, "blue")]):
    ok = hashlib.sha256(salt + colour.encode()).digest() == env
    print(f"§2.10 exercise 1: opening {i + 1}: {salt.hex()[:16]}... {colour}: "
          f"{'gives the envelope' if ok else 'no'}")
# 2. the pencil steps for 7 borders
q = Fraction(6, 7)
print("§2.10 exercise 2: a cheat with 1 bad border of 7 passes 6/7 a round: "
      + "; ".join(f"(6/7)^{k} = {float(q ** k):.4f}" for k in range(1, 6)))
print(f"§2.10 exercise 2: (6/7)^5 < 1/2, so 5 rounds halve; 5 · 20 = {5 * 20} "
      f"rounds are safe: (6/7)^100 = {float(q ** 100) * 1e6:.3f} in a million")
for k in (89, 90):
    print(f"§2.10 exercise 2: (6/7)^{k} = {float(q ** k):.3e} = "
          f"{float(q ** k) * 1e6:.2f} in a million")
print(f"§2.10 New England, 7 borders: rounds for 1 in a million = "
      f"{rounds(7, 10**6)}")
