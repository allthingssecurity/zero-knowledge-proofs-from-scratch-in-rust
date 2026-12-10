#!/usr/bin/env python3
"""Chapter 3's numbers, worked again in Python (standard library only).

A second calculator that shares no code with mum: every number the chapter
works by hand, in the order the chapter shows it. At the end it checks
RFC 7919's 2048-bit clock and the book's login proof (proof.txt, written by
`mum proof --save`) with Python's own whole numbers.
Optional for the reader: python3 code/ch03-one-message/byhand.py
"""
import hashlib
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def show(label, a, op, b, n):
    """One clock step written out: 15 + 12 = 27 = 1 · 23 + 4, so 4."""
    raw = a + b if op == "+" else a * b
    q, r = divmod(raw, n)
    print(f"{label} {a} {op} {b} = {raw} = {q} · {n} + {r}, so {r} "
          f"on the {n}-hour clock")
    return r


# §3.1 the wall, from chapter 2
print("§3.1 chapter 2: 22,472 round trips at 0.05 s:",
      f"{22472 * 0.05:.1f} s = {22472 * 0.05 / 60:.1f} minutes")
print("§3.1 one round: cave 1/2, Sudoku map 1/811; "
      "rounds for 1 in 2^40 with 811 challenges: 22,472")

# §3.2 clock arithmetic
show("§3.2 12-hour clock:", 9, "+", 5, 12)
show("§3.2", 15, "+", 12, 23)
print(f"§3.2 27 mod 23 = {27 % 23}")
print(f"§3.2 3 - 5: 3 + 23 - 5 = {3 + 23 - 5}; check 21 + 5 = 26 = 23 + 3")
show("§3.2", 5, "·", 7, 23)
print(f"§3.2 2^5 = 32 = 1 · 23 + 9, so {pow(2, 5, 23)}")
show("§3.2 one third:", 3, "·", 8, 23)
show("§3.2 12 / 3 = 12 · 8:", 12, "·", 8, 23)
print(f"§3.2 check: 3 · 4 = 12")
print("§3.2 12-hour clock, 2 · k for k = 1..11:",
      [2 * k % 12 for k in range(1, 12)], "(never 1)")
print(f"§3.2 12-hour clock: 3 · 4 = 12 = 1 · 12 + 0, so {3 * 4 % 12}")
row = [3 * k % 23 for k in range(1, 23)]
print("§3.2 23-hour clock, 3 · k for k = 1..22:", row)
print(f"§3.2   every hour 1..22 once: {sorted(row) == list(range(1, 23))}; "
      f"3 · 8 = 1")
tries = [1 + 23 * k for k in range(5)]
print("§3.2 inverse of 7: 1 + 23k =", tries,
      "-> 70 = 7 · 10, so 1/7 =", 70 // 7, f"(check {pow(7, -1, 23)})")
print(f"§3.2 7 · 10 = 70 = 3 · 23 + 1")
inv = {a: pow(a, -1, 23) for a in range(1, 23)}
print("§3.2 every inverse on the 23-hour clock:", inv)
print(f"§3.2 Fermat: 3^22 mod 23 = {pow(3, 22, 23)}, "
      f"3^21 mod 23 = {pow(3, 21, 23)} = 1/3")

# §3.3 generators and going backward
at, walk = 1, []
for k in range(1, 12):
    nxt = at * 2
    q, r = divmod(nxt, 23)
    step = f"{at} · 2 = {nxt}" + (f" = {q} · 23 + {r}" if q else "")
    print(f"§3.3 2^{k} = {step}, so {r}")
    walk.append(r)
    at = r
print("§3.3 powers of 2:", walk, f"order {walk.index(1) + 1}")
fives = [pow(5, k, 23) for k in range(1, 23)]
print("§3.3 powers of 5:", fives, f"order {fives.index(1) + 1}")
print(f"§3.3 23 = 2 · 11 + 1; 2^13 = 2^(13 - 11) = 2^2 = {pow(2, 13, 23)}")
print(f"§3.3 backward: 2^x = 13 -> x = {walk.index(13) + 1}")
print(f"§3.3 2^2047 steps: log10 = {2047 * math.log10(2):.1f}; "
      f"a year is 10^{math.log10(365.25 * 24 * 3600):.3f} s")
for rate in (1.6e8, 3.0e8):
    years = 2047 * math.log10(2) - math.log10(rate) \
        - math.log10(365.25 * 24 * 3600)
    years103 = 2 ** 103 / rate / (365.25 * 24 * 3600)
    years63 = 2 ** 63 / rate / (365.25 * 24 * 3600)
    print(f"§3.3 at {rate:.1e} steps/s: 2^63 steps {years63:.0f} years; "
          f"2^2047 steps 10^{years:.0f} years; "
          f"2^103 steps {years103:.1e} years")
for bits, p in [(16, 65063), (20, 1048343), (24, 16774679),
                (28, 268434263)]:
    q = (p - 1) // 2
    ok = pow(2, q, p) == 1 and p % 8 == 7 and p < 2 ** bits
    print(f"§3.3 {bits}-bit clock p = {p:,}: q = {q:,}, 2^q = 1: {ok}; "
          f"the hour before 1 is (p + 1)/2 = {(p + 1) // 2:,} = "
          f"2^{q - 1}: {pow(2, q - 1, p) == (p + 1) // 2}")

# §3.4 Schnorr by hand: x = 7, r = 5, c = 3
p, q, g = 23, 11, 2
x, r, c = 7, 5, 3
y, t = pow(g, x, p), pow(g, r, p)
print(f"§3.4 y = 2^7 = {y}; t = 2^5 = {t}")
s = r + c * x
print(f"§3.4 s = 5 + 3 · 7 = {s} = {s // q} · 11 + {s % q}, so {s % q}")
s %= q
print(f"§3.4 left: 2^{s} = {pow(g, s, p)}")
print(f"§3.4 13^2 = 169 = {169 // 23} · 23 + {169 % 23}; "
      f"13^3 = 8 · 13 = 104 = {104 // 23} · 23 + {104 % 23}")
print(f"§3.4 right: 9 · 12 = 108 = {108 // 23} · 23 + {108 % 23}; "
      f"t·y^c = {t * pow(y, c, p) % p}")
print(f"§3.4 2^26 = 2^4: {pow(2, 26, 23)} = {pow(2, 4, 23)}")
print(f"§3.4 walk 3 steps, then 4 more: 2^3 · 2^4 = 8 · 16 = 128 = "
      f"{128 // 23} · 23 + {128 % 23}, so {8 * 16 % 23}; 2^7 = {pow(2, 7, 23)}")
print(f"§3.4 a walk of walks: (2^2)^3 = 4 · 4 · 4 = 64 = "
      f"{64 // 23} · 23 + {64 % 23}, so {4 ** 3 % 23}; 2^6 = {pow(2, 6, 23)}")
print(f"§3.4 line 2: 2^5 · 2^21 = 9 · {pow(2, 21, 23)} = "
      f"{9 * pow(2, 21, 23) % 23}; line 3: 9 · (2^7)^3 = 9 · 13^3 = "
      f"9 · {pow(13, 3, 23)} = {9 * pow(13, 3, 23) % 23}")

# §3.5 rewinding: c' = 8
c2 = 8
s2 = r + c2 * x
print(f"§3.5 s' = 5 + 8 · 7 = {s2} = {s2 // q} · 11 + {s2 % q}, "
      f"so {s2 % q}")
s2 %= q
print(f"§3.5 check: 2^{s2} = {pow(g, s2, p)}; 13^8 = {pow(y, 8, p)}; "
      f"9 · {pow(y, 8, p)} = {9 * pow(y, 8, p)} -> {9 * pow(y, 8, p) % p}")
print(f"§3.5 s' - s = {s2} - {s} = {s2 - s}; c' - c = {c2} - {c} = "
      f"{c2 - c}")
print(f"§3.5 1/5 on the 11-hour clock: 1 + 11k = "
      f"{[1 + 11 * k for k in range(5)]} -> 45 = 5 · 9, so "
      f"{pow(5, -1, 11)}")
print(f"§3.5 x = 2 · 9 = 18 = 1 · 11 + 7, so {(s2 - s) * pow(5, -1, 11) % 11}")
print(f"§3.5 cheat guesses c: passes with 1/11; "
      f"with 256-bit c: 1/2^256")
# with g = 5 (order 22), two secrets 11 apart give the same answers
for xx in (7, 18):
    print(f"§3.5 g = 5, x = {xx}: y = 5^{xx} = {pow(5, xx, 23)}; "
          f"s - s' for c - c' = 2 on the 22-hour clock: {2 * xx % 22}")

# §3.6 the simulator: c = 6, s = 2
cs, ss = 6, 2
y6 = pow(y, cs, p)
print(f"§3.6 13^6 = (13^3)^2 = 12^2 = 144 = {144 // 23} · 23 + "
      f"{144 % 23}, so {y6}")
print(f"§3.6 1/6: 6 · 4 = 24 = 23 + 1, so {pow(6, -1, 23)}")
tf = pow(g, ss, p) * pow(y6, -1, p) % p
print(f"§3.6 t = 2^2 / 13^6 = 4 · 4 = {tf}")
print(f"§3.6 check: 2^2 = {pow(g, ss, p)}; 16 · 6 = 96 = "
      f"{96 // 23} · 23 + {96 % 23}")
rr = (ss - cs * x) % q
print(f"§3.6 the real round with r = {rr}: t = 2^{rr} = {pow(g, rr, p)}, "
      f"s = {rr} + 6 · 7 = {rr + 42} -> {(rr + 42) % q}")
real = sorted((pow(g, a, p), cc, (a + cc * x) % q)
              for a in range(q) for cc in range(q))
fake = sorted((pow(g, sv, p) * pow(pow(y, cc, p), -1, p) % p, cc, sv)
              for cc in range(q) for sv in range(q))
print(f"§3.6 real triples {len(real)}, fake triples {len(fake)}, "
      f"the same list: {real == fake}")

# §3.7 RFC 7919's clock, rebuilt and checked
P_HEX = """
FFFFFFFF FFFFFFFF ADF85458 A2BB4A9A AFDC5620 273D3CF1 D8B9C583 CE2D3695
A9E13641 146433FB CC939DCE 249B3EF9 7D2FE363 630C75D8 F681B202 AEC4617A
D3DF1ED5 D5FD6561 2433F51F 5F066ED0 85636555 3DED1AF3 B557135E 7F57C935
984F0C70 E0E68B77 E2A689DA F3EFE872 1DF158A1 36ADE735 30ACCA4F 483A797A
BC0AB182 B324FB61 D108A94B B2C8E3FB B96ADAB7 60D7F468 1D4F42A3 DE394DF4
AE56EDE7 6372BB19 0B07A7C8 EE0A6D70 9E02FCE1 CDF7E2EC C03404CD 28342F61
9172FE9C E98583FF 8E4F1232 EEF28183 C3FE3B1B 4C6FAD73 3BB5FCBC 2EC22005
C58EF183 7D1683B2 C6F34A26 C1B2EFFA 886B4238 61285C97 FFFFFFFF FFFFFFFF"""
P = int("".join(P_HEX.split()), 16)
# e = 1 + 1/1! + 1/2! + ..., as a whole number scaled by 2^(1918 + 64)
scale, term, total, k = 1 << (1918 + 64), 1 << (1918 + 64), 0, 1
while term:
    total += term
    term //= k
    k += 1
floor_e = total >> 64
P2 = 2 ** 2048 - 2 ** 1984 + (floor_e + 560316) * 2 ** 64 - 1
Q = (P - 1) // 2
print(f"§3.7 p from RFC 7919's formula equals the printed p: {P2 == P}; "
      f"{P.bit_length()} bits, {len(str(P))} decimal digits")


def probably_prime(n, rounds=40):
    """A standard random test for primes (with fixed bases, so the output
    repeats): a prime always passes; anything else fails a round with
    chance at least 3/4."""
    if n < 4:
        return n in (2, 3)
    d, sq = n - 1, 0
    while d % 2 == 0:
        d, sq = d // 2, sq + 1
    for a in range(2, 2 + rounds):
        z = pow(a, d, n)
        if z in (1, n - 1):
            continue
        for _ in range(sq - 1):
            z = z * z % n
            if z == n - 1:
                break
        else:
            return False
    return True


print(f"§3.7 p prime: {probably_prime(P)}; q = (p - 1)/2 prime: "
      f"{probably_prime(Q)}; 2^q mod p = {pow(2, Q, P)}")
print(f"§3.7 Fermat: 3^(p-1) mod p = {pow(3, P - 1, P)}, "
      f"3^(q-1) mod q = {pow(3, Q - 1, Q)}")
print(f"§3.7 RFC 7919's p mod 8 = {P % 8} (7: 2 is on its own walk)")

# §3.8 Fiat-Shamir on the 23-hour clock, the full hash, aiming at c = 3


def item(b):
    return len(b).to_bytes(4, "big") + b


def chal(parts, qq):
    c = int.from_bytes(hashlib.sha256(b"".join(item(b) for b in parts))
                       .digest(), "big")
    return c if c < qq else c % qq


for k in range(4):
    tt = pow(g, k, p) * pow(pow(y, 3, p), -1, p) % p
    cc = chal([bytes([g]), bytes([tt]), bytes([y]), b"peggy",
               b"no session"], q)
    print(f"§3.8 try {k + 1}: s = {k}, t = 2^{k} / 13^3 = {tt}, "
          f"hash says c = {cc}")
squares = sorted({k * k % 23 for k in range(1, 23)})
walk2 = sorted(pow(2, k, 23) for k in range(1, 12))
print(f"§3.8 the squares on the 23-hour clock: {squares}; "
      f"the walk of 2: {walk2}; the same: {squares == walk2}")
print(f"§3.8 5 is not on the walk ({5 in walk2}); 5 · 5 = 25 = 23 + 2, "
      f"so {25 % 23}, on the walk ({25 % 23 in walk2})")
print(f"§3.8 SHA-256 of no bytes: "
      f"{hashlib.sha256(b'').hexdigest()[:16]}...")
print(f"§3.8 each try hits 1 of 11; on average 11 tries")

# §3.10 the book's login proof, from proof.txt, checked with Python ints
fields = {}
for line in open(os.path.join(HERE, "proof.txt")):
    if line.strip() and not line.startswith("#"):
        key, val = line.split()
        fields[key] = val
user = fields["user"].encode()
session = bytes.fromhex(fields["session"])
Y, T, S = (int(fields[k], 16) for k in ("y", "t", "s"))


def full_c(tv, yv, who, ctx):
    parts = [(2).to_bytes(256, "big"), tv.to_bytes(256, "big"),
             yv.to_bytes(256, "big"), who, ctx]
    return chal(parts, Q)


def accepts(tv, sv, yv, who, ctx):
    if not (0 < yv < P and pow(yv, Q, P) == 1 and sv < Q):
        return False
    cv = full_c(tv, yv, who, ctx)
    return pow(2, sv, P) == tv * pow(yv, cv, P) % P


C = full_c(T, Y, user, session)
print(f"§3.10 proof.txt: t {fields['t'][:8]}..., s {fields['s'][:8]}...; "
      f"c = {C:064x}")
print(f"§3.10 Python's check g^s = t·y^c on the same bytes: "
      f"{accepts(T, S, Y, user, session)}")
print(f"§3.10 one bit of t: {accepts(T ^ 1, S, Y, user, session)}; "
      f"one bit of s: {accepts(T, S ^ 1, Y, user, session)}; "
      f"user victor: {accepts(T, S, Y, b'victor', session)}")
TS = pow(2, S, P) * pow(pow(Y, C, P), -1, P) % P
print(f"§3.10 the short form: t rebuilt from (c, s) is the same t: "
      f"{TS == T}")
print(f"§3.10 sizes: t 256 + s 256 = {256 + 256} bytes; "
      f"short form c 32 + s 256 = {32 + 256} bytes")
print(f"§3.10 chapter 2's Sudoku transcript / this proof: "
      f"59,840,066 / 512 = {59840066 / 512:,.0f}")
print(f"§3.10 Privacy Pass type 1: 2 · 48 = {2 * 48} bytes")
print(f"§3.10 the short form saves 512 - 288 = {512 - 288} bytes")
# §3.10 predicting the timings: count squarings and big multiplications
ones_q = bin(Q).count("1")
qc = Q - C
prove_u = Q.bit_length()
verify_u = Q.bit_length() + (Q.bit_length() + ones_q) \
    + (C.bit_length() + bin(C).count("1"))
short_u = Q.bit_length() + (Q.bit_length() + ones_q) \
    + (qc.bit_length() + bin(qc).count("1"))
print(f"§3.10 q has {Q.bit_length()} bits, {ones_q} of them 1; "
      f"this proof's c has {C.bit_length()} bits, {bin(C).count('1')} of them 1; "
      f"q - c has {bin(qc).count('1')} ones")
print(f"§3.10 work in squarings: prove g^r {prove_u:,}; "
      f"verify g^s {Q.bit_length():,} + y^q {Q.bit_length():,} + {ones_q:,} "
      f"+ y^c {C.bit_length()} + {bin(C).count('1')} = {verify_u:,}; "
      f"ratio {verify_u / prove_u:.2f}")
print(f"§3.10 short form: g^s {Q.bit_length():,} + y^q "
      f"{Q.bit_length() + ones_q:,} + y^(q-c) "
      f"{qc.bit_length() + bin(qc).count('1'):,} = {short_u:,}; "
      f"ratio {short_u / prove_u:.2f}; measured 55.5 / 13.9 = "
      f"{55.5 / 13.9:.2f}")
print(f"§3.10 the author's Mac: verify / prove = 37.2 / 13.9 = "
      f"{37.2 / 13.9:.2f}; short 55.5 ms")

# §3.12 your turn (answers in answers/)
print(f"§3.12 ex. 1: y = 2^9 = {pow(2, 9, 23)}, t = 2^4 = {pow(2, 4, 23)}, "
      f"s = 4 + 5 · 9 = 49 -> {49 % 11}; 2^5 = {pow(2, 5, 23)}, "
      f"16 · 6^5 = {16 * pow(6, 5, 23) % 23}")
print(f"§3.12 ex. 2: on the 47-hour clock 2^23 = {pow(2, 23, 47)}; "
      f"answers pass: {pow(2, 8, 47) == 37 * pow(9, 6, 47) % 47} "
      f"{pow(2, 14, 47) == 37 * pow(9, 11, 47) % 47}; "
      f"x = 6 / 5 = 6 · {pow(5, -1, 23)} -> {6 * pow(5, -1, 23) % 23}; "
      f"2^15 = {pow(2, 15, 47)}")
