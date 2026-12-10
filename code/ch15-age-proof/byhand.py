#!/usr/bin/env python3
"""Chapter 15's by-hand numbers, worked again in Python: a second,
independent calculator (standard library only), so that a bug in mum's
Rust cannot both make a number and confirm it. One line per worked step,
labelled with its section.

    python3 ch15-age-proof/byhand.py
"""

R = 21888242871839275222246405745257275088548364400416034343698204186575808495617
L = 2736030358979909402780800718157159386076813972158567259200215660948447373041
A_CURVE, D_CURVE = 168700, 168696

# chapter 7's tiny curve, y^2 = x^3 + 3 on the 7-hour clock: G's walk
WALK = {1: (1, 2), 2: (6, 3), 3: (2, 2), 4: (4, 5), 5: (3, 3), 6: (5, 3),
        7: (5, 4), 8: (3, 4), 9: (4, 2), 10: (2, 5), 11: (6, 4), 12: (1, 5)}
STEPS = 13


def point(k):
    k %= STEPS
    return "O" if k == 0 else WALK[k]


def mod(big, n):
    if big < n:
        return f"{big}"
    return f"{big} = {big // n} * {n} + {big % n}, so {big % n}"


# 15.2: a signature on the tiny curve
used = [1, 3, 5, 6, 9]
assert all((WALK[k][1] ** 2 - WALK[k][0] ** 3 - 3) % 7 == 0 for k in used)
print("§15.2 chapter 7's walk, the rows used: "
      + ", ".join(f"[{k}]G = {WALK[k]}" for k in used))
a, r, m = 3, 5, 4
A, Rp = point(a), point(r)
print(f"§15.2 issuer's secret a = {a}: public key A = [{a}]G = {A}")
print(f"§15.2 issuer's nonce r = {r}: R = [{r}]G = {Rp}")
h = (Rp[0] + A[0] + m) % STEPS
print(f"§15.2 toy challenge h = Rx + Ax + M = {Rp[0]} + {A[0]} + {m} = "
      f"{mod(Rp[0] + A[0] + m, STEPS)}")
s_big = r + h * a
s = s_big % STEPS
print(f"§15.2 S = r + h * a = {r} + {h} * {a} = {mod(s_big, STEPS)}")
print(f"§15.2 door, left: [S]G = [{s}]G = {point(s)}")
ha = h * a
print(f"§15.2 door, right: R + [h]A = [{r}]G + [{h} * {a}]G = [{r}]G + "
      f"[{mod(ha, STEPS)}]G = [{(r + ha) % STEPS}]G = {point(r + ha)}")
print(f"§15.2 the two sides agree: {point(s) == point(r + ha)}")
m2 = 5
h2 = (Rp[0] + A[0] + m2) % STEPS
print(f"§15.2 the same (R, S) on M = {m2}: h = {Rp[0]} + {A[0]} + {m2} = "
      f"{mod(Rp[0] + A[0] + m2, STEPS)}; R + [h]A = [{r} + {h2 * a}]G = "
      f"{point(r + h2 * a)}, not {point(s)}")

# 15.3: Baby Jubjub's sizes
n = 8 * L
print(f"§15.3 r has {R.bit_length()} bits; l has {L.bit_length()} bits")
print(f"§15.3 points on the curve: 8 * l = {n}")
print(f"§15.3 a = {A_CURVE} is a square on r's clock: "
      f"{pow(A_CURVE, (R - 1) // 2, R) == 1}; d = {D_CURVE} is not: "
      f"{pow(D_CURVE, (R - 1) // 2, R) == R - 1}")
G = (995203441582195749578291179787384436505546430278305826713579947235728471134,
     5472060717959818805561601436314318772137091100104008585924551046643952123905)


def add(p, q):
    (x1, y1), (x2, y2) = p, q
    t = D_CURVE * x1 * x2 * y1 * y2 % R
    x3 = (x1 * y2 + y1 * x2) * pow(1 + t, -1, R) % R
    y3 = (y1 * y2 - A_CURVE * x1 * x2) * pow(1 - t, -1, R) % R
    return (x3, y3)


def mul(k, p):
    acc = (0, 1)
    for bit in bin(k)[2:]:
        acc = add(acc, acc)
        if bit == "1":
            acc = add(acc, p)
    return acc


B8 = mul(8, G)
print(f"§15.3 B8 = 8 * G = ({str(B8[0])[:8]}..., {str(B8[1])[:8]}...)")
print(f"§15.3 [l]B8 = {mul(L, B8)}, the starting point")
x, y = B8
print(f"§15.3 B8 on the curve: "
      f"{(A_CURVE * x * x + y * y - 1 - D_CURVE * x * x * y * y) % R == 0}")

# 15.4: why the salt
days = 100 * 365 + 25
print(f"§15.4 birth dates in 100 years: 100 * 365 + 25 leap days = {days:,}")
names = 10_000
print(f"§15.4 with {names:,} common names: {days:,} * {names:,} = "
      f"{days * names:,} guesses, each one Poseidon: no time at all")
print(f"§15.4 with a salt of 254 bits: about 2^254 = {2**254:.2e} more")

# 15.5: rows by step, mum (results/raw/ch15-counts.txt)
MUM = [6582, 7167, 7630]
CIRCOM = [8086, 8727, 9274]
for i in range(1, 3):
    print(f"§15.5 step {i + 1} adds: mum {MUM[i]:,} - {MUM[i - 1]:,} = "
          f"{MUM[i] - MUM[i - 1]}; circom {CIRCOM[i]:,} - {CIRCOM[i - 1]:,} "
          f"= {CIRCOM[i] - CIRCOM[i - 1]}")
print(f"§15.5 fixed point [S]B8: 251 bits * (3 + 2) rows = {251 * 5:,}")
print(f"§15.5 any point [h](8A): 254 bits * (6 + 2) + 253 doublings * 6 + 6 "
      f"+ 2 = {254 * 8 + 253 * 6 + 6 + 2:,}")
print(f"§15.5 any point / fixed point: 3,558 / 1,255 = {3558 / 1255:.1f}")
print(f"§15.5 S's bits and S < l: (251 + 1) + (252 + 1) + 1 = "
      f"{252 + 253 + 1}")
print(f"§15.5 8A: three doublings * 6 + 1 = {3 * 6 + 1}")
print(f"§15.5 born before: 32 + 1 date bits rows, 33 + 1 less-than, 1 equal = "
      f"{33 + 34 + 1}; the nonce 1 = {33 + 34 + 1 + 1}")
sig = 506 + 1255 + 19 + 728 + 516 + 3558
print(f"§15.5 the signature's share of step 3: {sig:,} / {MUM[2]:,} = "
      f"{100 * sig / MUM[2]:.0f} %")
print(f"§15.5 mum step 3 / circom step 3: {MUM[2]:,} / {CIRCOM[2]:,} = "
      f"{MUM[2] / CIRCOM[2]:.2f}")
print(f"§15.5 Groth16 rows: {MUM[2]:,} + 5 public = {MUM[2] + 5:,}, below "
      f"2^13 = {2**13:,}; circom's {CIRCOM[2]:,} + 5 = {CIRCOM[2] + 5:,} "
      f"needs 2^14 = {2**14:,}")
print(f"§15.5 PLONK: mum 16,888 rows, above 2^14 = {2**14:,}: 2^15 = "
      f"{2**15:,}; snarkjs 23,626, also 2^15")

# 15.3: the curve real ID cards use, in a circuit (research/facts-uses.md §2.3)
P256, CIRCOMLIB_SIG = 1_972_905, 7_383
print(f"§15.3 ECDSA P-256 in a circuit: {P256:,} rows / circomlib's signature "
      f"check, {CIRCOMLIB_SIG:,} product rows = {P256 / CIRCOMLIB_SIG:.0f} times")

# 15.6: chapter 11's three walks, one step per row for each power
sudoku = 153 * 256
mia = 8192 * 8192
print(f"§15.6 the 4-by-4 Sudoku: 153 * 256 = {sudoku:,} steps per walk; Mia: "
      f"8,192 * 8,192 = {mia:,}; {mia / sudoku:,.0f} times as many")

# 15.9: what the door receives
pub, proof = 4 * 32, 64 + 128 + 64
print(f"§15.9 public: 4 numbers * 32 bytes = {pub}; proof: 64 + 128 + 64 = "
      f"{proof}; in all {pub + proof} bytes")
print(f"§15.9 PLONK proof: 9 * 64 + 6 * 32 = {9 * 64 + 6 * 32} bytes")

# 15.12, exercise 1: chapter 5's less-than on toy numbers, n = 4 bits
for who, born in (("Mia", 9), ("Leo", 14), ("on the day", 12)):
    d = born + 16 - 12
    top = d >> 4
    print(f"§15.12 ex1 {who} born {born}, cutoff 12: d = {born} + 16 - 12 = "
          f"{d} = {d:05b}; top bit {top}: "
          f"{'before, passes' if top == 0 else 'not before, refused'}")
d = 20070314 + 2**32 - 20081211
print(f"§15.12 ex1 Mia's real dates: 20070314 + 2^32 - 20081211 = {d:,}, "
      f"below 2^32 = {2**32:,}: {d < 2**32}")
d = 20090302 + 2**32 - 20081211
print(f"§15.12 ex1 Leo's: 20090302 + 2^32 - 20081211 = {d:,}, below 2^32: "
      f"{d < 2**32}")
print(f"§15.12 ex3 over 21 on 2026-12-10: born on or before 2005-12-10, "
      f"cutoff {2005_12_11}")
