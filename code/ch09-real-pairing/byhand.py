#!/usr/bin/env python3
"""Chapter 9's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them.

It is also a second calculator for the whole BN254 pairing, sharing no code
with mum and built another way. mum stacks its numbers in floors (two-part,
six-part, twelve-part); this file follows the logic of py_ecc's bn128
(github.com/ethereum/py_ecc, MIT; rewritten here, not copied): one flat
kind of 12-part number, polynomials in w with w^12 = 18·w^6 - 82, G2's
points moved onto it as (x·w^2, y·w^3), lines through those points, and the
final power taken in one piece, (p^12 - 1) / r.

With --vectors DIR it also runs go-ethereum's 14 published pairing cases
(bn256Pairing.json) through this calculator (about a minute)."""
import json
import sys
from fractions import Fraction
from math import gcd

P = 21888242871839275222246405745257275088696311157297823662689037894645226208583
R = 21888242871839275222246405745257275088548364400416034343698204186575808495617
U = 4965661367192848881
G2X = (10857046999023057135944570762232829481370756359578518086990519993285655852781,
       11559732032986387107991004021392285783925812861821192530917403151452391805634)
G2Y = (8495653923123431417604973247489272438418190587263600148770280649306958101930,
       4082367875863433681332203403145435568316851327593401208105741076214120093531)
# research/facts.md, section 3: py_ecc's e(G1, G2), coefficients of w^0..w^11
PUBLISHED = [
    18443897754565973717256850119554731228214108935025491924036055734000366132575,
    10734401203193558706037776473742910696504851986739882094082017010340198538454,
    5985796159921227033560968606339653189163760772067273492369082490994528765680,
    4093294155816392700623820137842432921872230622290337094591654151434545306688,
    642121370160833232766181493494955044074321385528883791668868426879070103434,
    4527449849947601357037044178952942489926487071653896435602814872334098625391,
    3758435817766288188804561253838670030762970764366672594784247447067868088068,
    18059168546148152671857026372711724379319778306792011146784665080987064164612,
    14656606573936501743457633041048024656612227301473084805627390748872617280984,
    17918828665069491344039743589118342552553375221610735811112289083834142789347,
    19455424343576886430889849773367397946457449073528455097210946839000147698372,
    7484542354754424633621663080190936924481536615300815203692506276894207018007,
]


def cut(n):
    s = str(n)
    return s[:8] + "..." if len(s) > 12 else s


def wrap(v, p):
    """'34 -> 1' when v wraps round the p-hour clock, else 'v'."""
    return f"{v} -> {v % p}" if v % p != v else str(v)


# ---- two-part numbers (a, b) = a + b·i on a p-hour clock ----

def m2(x, y, p):
    return ((x[0] * y[0] - x[1] * y[1]) % p, (x[0] * y[1] + x[1] * y[0]) % p)


def add2(x, y, p):
    return ((x[0] + y[0]) % p, (x[1] + y[1]) % p)


def sub2(x, y, p):
    return ((x[0] - y[0]) % p, (x[1] - y[1]) % p)


def inv2(x, p):
    n = pow(x[0] * x[0] + x[1] * x[1], -1, p)
    return (x[0] * n % p, -x[1] * n % p)


def pow2(x, e, p):
    acc = (1, 0)
    while e:
        if e & 1:
            acc = m2(acc, x, p)
        x, e = m2(x, x, p), e >> 1
    return acc


def s2(x):
    a, b = x
    return f"{a} + {b}i" if b != 1 else f"{a} + i"


# ---- G2 on the twisted curve y^2 = x^3 + 3/(9 + i), affine, two-part ----

B2 = m2((3, 0), inv2((9, 1), P), P)


def g2_add(t, q):
    if t is None:
        return q
    if q is None:
        return t
    (x1, y1), (x2, y2) = t, q
    if x1 == x2:
        if y1 != y2 or y1 == (0, 0):
            return None
        m = m2(m2((3, 0), m2(x1, x1, P), P), inv2(add2(y1, y1, P), P), P)
    else:
        m = m2(sub2(y2, y1, P), inv2(sub2(x2, x1, P), P), P)
    x3 = sub2(sub2(m2(m, m, P), x1, P), x2, P)
    y3 = sub2(m2(m, sub2(x1, x3, P), P), y1, P)
    return (x3, y3)


def g2_mul(q, k):
    acc = None
    for bit in bin(k)[2:]:
        acc = g2_add(acc, acc)
        if bit == "1":
            acc = g2_add(acc, q)
    return acc


def g2_on(q):
    x, y = q
    return m2(y, y, P) == add2(m2(m2(x, x, P), x, P), B2, P)


# ---- flat 12-part numbers: polynomials in w, w^12 = 18·w^6 - 82 ----

def f12(c):
    return [v % P for v in c]


ONE12 = [1] + [0] * 11


def mul12(a, b):
    t = [0] * 23
    for i, x in enumerate(a):
        if x:
            for j, y in enumerate(b):
                t[i + j] += x * y
    for k in range(22, 11, -1):  # w^k = 18·w^(k-6) - 82·w^(k-12)
        t[k - 6] += 18 * t[k]
        t[k - 12] -= 82 * t[k]
    return [v % P for v in t[:12]]


def inv12(a):
    """One over a: extended Euclid on polynomials in w, as py_ecc does."""
    mod = [82, 0, 0, 0, 0, 0, P - 18, 0, 0, 0, 0, 0, 1]
    lm, hm = [1] + [0] * 12, [0] * 13
    low, high = list(a) + [0], mod[:]

    def deg(v):
        d = len(v) - 1
        while d and v[d] % P == 0:
            d -= 1
        return d

    while deg(low):
        # quotient of high / low, as polynomials
        q = [0] * 13
        h = high[:]
        dl, dh = deg(low), deg(h)
        lead = pow(low[dl], -1, P)
        for i in range(dh - dl, -1, -1):
            q[i] = h[dl + i] * lead % P
            for j in range(dl + 1):
                h[i + j] -= q[i] * low[j]
        nm, new = hm[:], high[:]
        for i in range(13):
            for j in range(13 - i):
                nm[i + j] -= lm[i] * q[j]
                new[i + j] -= low[i] * q[j]
        nm, new = [v % P for v in nm], [v % P for v in new]
        lm, low, hm, high = nm, new, lm, low
    k = pow(low[0], -1, P)
    return [v * k % P for v in lm[:12]]


def pow12(a, e):
    acc = ONE12
    while e:
        if e & 1:
            acc = mul12(acc, a)
        a, e = mul12(a, a), e >> 1
    return acc


def from2(x):
    """a + b·i as a flat 12-part number: i = w^6 - 9."""
    c = [0] * 12
    c[0], c[6] = (x[0] - 9 * x[1]) % P, x[1]
    return c


W2 = [0, 0, 1] + [0] * 9
W3 = [0, 0, 0, 1] + [0] * 8


def untwist(q):
    return (mul12(from2(q[0]), W2), mul12(from2(q[1]), W3))


def line(t, q, pt):
    """py_ecc's linefunc: the line through t and q, measured at pt."""
    (x1, y1), (x2, y2), (xt, yt) = t, q, pt
    sub = lambda a, b: [(u - v) % P for u, v in zip(a, b)]
    if x1 != x2:
        m = mul12(sub(y2, y1), inv12(sub(x2, x1)))
    elif y1 == y2:
        top = mul12([3] + [0] * 11, mul12(x1, x1))
        m = mul12(top, inv12(mul12([2] + [0] * 11, y1)))
    else:
        return sub(xt, x1)
    return sub(mul12(m, sub(xt, x1)), sub(yt, y1))


def add12pt(t, q):
    (x1, y1), (x2, y2) = t, q
    sub = lambda a, b: [(u - v) % P for u, v in zip(a, b)]
    if x1 == x2:
        m = mul12(mul12([3] + [0] * 11, mul12(x1, x1)), inv12(mul12([2] + [0] * 11, y1)))
    else:
        m = mul12(sub(y2, y1), inv12(sub(x2, x1)))
    x3 = sub(sub(mul12(m, m), x1), x2)
    return (x3, sub(mul12(m, sub(x1, x3)), y1))


LOOP = 6 * U + 2


def miller(p1, q):
    """py_ecc's miller_loop, before the final power. p1 in G1, q in G2."""
    if p1 is None or q is None:
        return ONE12
    pt = ([p1[0]] + [0] * 11, [p1[1]] + [0] * 11)
    Q = untwist(q)
    T, f = Q, ONE12
    for i in range(LOOP.bit_length() - 2, -1, -1):
        f = mul12(mul12(f, f), line(T, T, pt))
        T = add12pt(T, T)
        if LOOP >> i & 1:
            f = mul12(f, line(T, Q, pt))
            T = add12pt(T, Q)
    Q1 = (pow12(Q[0], P), pow12(Q[1], P))
    nQ2 = (pow12(Q1[0], P), [(-v) % P for v in pow12(Q1[1], P)])
    f = mul12(f, line(T, Q1, pt))
    T = add12pt(T, Q1)
    return mul12(f, line(T, nQ2, pt))


FINAL = (P ** 12 - 1) // R


def pairing(p1, q):
    return pow12(miller(p1, q), FINAL)


def g1_mul(k, pt=(1, 2)):
    acc = None
    for bit in bin(k)[2:]:
        acc = g1_add(acc, acc)
        if bit == "1":
            acc = g1_add(acc, pt)
    return acc


def g1_add(a, b):
    if a is None:
        return b
    if b is None:
        return a
    (x1, y1), (x2, y2) = a, b
    if x1 == x2:
        if (y1 + y2) % P == 0:
            return None
        m = 3 * x1 * x1 * pow(2 * y1, -1, P) % P
    else:
        m = (y2 - y1) * pow(x2 - x1, -1, P) % P
    x3 = (m * m - x1 - x2) % P
    return (x3, (m * (x1 - x3) - y1) % P)


def interpolate(ys, r):
    """Coefficients (lowest first) of the curve through (1, y1), (2, y2),
    (3, y3) on the r-hour clock: chapter 6's helpers."""
    xs = [1, 2, 3]
    out = [0, 0, 0]
    for j, yj in enumerate(ys):
        others = [x for k, x in enumerate(xs) if k != j]
        a, b = others
        bottom = (xs[j] - a) * (xs[j] - b)
        k = yj * pow(bottom, -1, r) % r
        for d, c in enumerate([a * b, -(a + b), 1]):
            out[d] = (out[d] + k * c) % r
    return out


def signed(v, r):
    return f"-{r - v}" if r - v < 10 ** 12 else cut(v)


def main():
    # §9.2 floor 1 on the 11-hour clock, then at full size
    p = 11
    print("§9.2 on the 11-hour clock: (5 + 3i) × (2 + 9i)")
    print(f"§9.2   5 × 2 = 10; 5 × 9i = 45i; 3i × 2 = 6i; 3i × 9i = 27 × (i × i) = -27")
    print(f"§9.2   plain: 10 - 27 = -17 -> {(-17) % p}; i part: 45 + 6 = {wrap(51, p)}")
    print(f"§9.2   (5 + 3i) × (2 + 9i) = {s2(m2((5, 3), (2, 9), p))}")
    print("§9.2 one over 5 + 3i = (5 - 3i) / (5 × 5 + 3 × 3)")
    print(f"§9.2   5 × 5 + 3 × 3 = {wrap(34, p)}, so one over it is 1; 5 - 3i = {s2(((5), (-3) % p))}")
    print(f"§9.2   check: (5 + 3i) × (5 + 8i) = {s2(m2((5, 3), (5, 8), p))}")
    print(f"§9.2 p leaves {P % 4} when divided by 4 (as 11 leaves {11 % 4})")
    print(f"§9.2 p has {P.bit_length()} bits; a two-part number is 2 × 32 = 64 bytes")
    # §9.3 G2
    print(f"§9.3 3 / (9 + i) = {cut(B2[0])} + {cut(B2[1])}i")
    print(f"§9.3 G2 = ({cut(G2X[0])} + {cut(G2X[1])}i, {cut(G2Y[0])} + {cut(G2Y[1])}i)")
    g = (G2X, G2Y)
    print(f"§9.3 G2 on y^2 = x^3 + 3/(9 + i): {g2_on(g)}")
    print(f"§9.3 [r]G2 = O: {g2_mul(g, R) is None}")
    print(f"§9.3 [2]G2 + G2 = [3]G2: {g2_add(g2_add(g, g), g) == g2_mul(g, 3)}")
    x1 = (1, 0)
    rhs = add2(m2(m2(x1, x1, P), x1, P), B2, P)
    print(f"§9.3 at x = 1, x^3 + 3/(9 + i) is a square: {pow2(rhs, (P * P - 1) // 2, P) == (1, 0)}")
    print("§9.3 a G2 point is 2 two-part numbers: 4 × 32 = 128 bytes")
    # §9.4 floors 2 and 3
    xi = (9, 1)
    print(f"§9.4 9 + i not a square on p: {pow2(xi, (P * P - 1) // 2, P) != (1, 0)}; "
          f"not a cube: {pow2(xi, (P * P - 1) // 3, P) != (1, 0)}")
    print(f"§9.4 on the 11-hour clock: (9 + i)^60 = {s2(pow2(xi, 60, 11))} (a square there); "
          f"(9 + i)^40 = {s2(pow2(xi, 40, 11))} (not a cube)")
    print("§9.4 (1 + v) × (1 + v^2) = 1 + v^2 + v + v^3 = 1 + (9 + i) + v + v^2 "
          "= (10 + i) + v + v^2")
    print("§9.4 (1 + w) × (1 - w) = 1 - w + w - w × w = 1 - v")
    print("§9.4 parts: 2 × 3 = 6 on floor 2; 6 × 2 = 12 on floor 3; 12 × 32 = 384 bytes")
    print("§9.4 nine products on floor 2: 3 × 3; four on floor 3: 2 × 2; "
          "a floor-3 product is 4 × 9 × 4 = 144 clock products")
    # §9.5 the Miller loop
    print(f"§9.5 u = {U}; 6u + 2 = {LOOP}")
    print(f"§9.5 6u + 2 has {LOOP.bit_length()} bits, {bin(LOOP).count('1')} of them 1")
    k, steps = 1, []
    for bit in bin(LOOP)[3:]:
        k = 2 * k
        if bit == "1":
            k += 1
        steps.append(k)
    print(f"§9.5 T's first steps: [{'], ['.join(map(str, steps[:6]))}]Q ...")
    print(f"§9.5 lines: {LOOP.bit_length() - 1} tangents + {bin(LOOP).count('1') - 1} "
          f"lines to Q = {LOOP.bit_length() - 1 + bin(LOOP).count('1') - 1}, plus 2 = "
          f"{LOOP.bit_length() + bin(LOOP).count('1')}")
    print(f"§9.5 r has {R.bit_length()} bits; 6u + 2 has {LOOP.bit_length()}")
    f = (10, 3)
    print(f"§9.5 on the 11-hour clock, the power 11 is the mirror: (10 + 3i)^11 = {s2(pow2(f, 11, 11))}")
    # §9.6 the final power
    print(f"§9.6 (p^12 - 1) / r has {FINAL.bit_length()} bits ({len(str(FINAL))} digits)")
    k = next(k for k in range(1, 13) if (P ** k - 1) % R == 0)
    print(f"§9.6 the smallest k with r dividing p^k - 1 is {k} (the embedding degree), so (p^12 - 1) / r is whole")
    easy = (P ** 6 - 1) * (P ** 2 + 1)
    hard, rest = divmod(P ** 4 - P ** 2 + 1, R)
    print(f"§9.6 (p^6 - 1)(p^2 + 1)(p^4 - p^2 + 1) = p^12 - 1: "
          f"{easy * (P ** 4 - P ** 2 + 1) == P ** 12 - 1}")
    print(f"§9.6 r divides p^4 - p^2 + 1: {rest == 0}; the hard part has {hard.bit_length()} bits")
    print(f"§9.6 easy part (p^6 - 1)(p^2 + 1) has {easy.bit_length()} bits")
    q = 11
    print(f"§9.6 on the 11-hour clock: 120 = (11 - 1) × (11 + 1) = 10 × 12, so 40 = 120 / 3 = 10 × 4: "
          f"{(q * q - 1) // 3 == (q - 1) * ((q + 1) // 3)}")
    inv = inv2(f, q)
    print(f"§9.6   one over 10 + 3i: 100 + 9 = {wrap(109, q)}, one over 10 is {pow(10, -1, q)}; "
          f"(10 - 3i) × 10 = {s2(inv)}")
    step1 = m2(pow2(f, q, q), inv, q)
    print(f"§9.6   step 1, the power 10: mirror × one over = (10 + 8i) × ({s2(inv)}) = {s2(step1)}; "
          f"(10 + 3i)^10 = {s2(pow2(f, 10, q))}")
    sq = m2(step1, step1, q)
    print(f"§9.6   step 2, the power 4: ({s2(step1)}) squared = {s2(sq)}; squared again = {s2(m2(sq, sq, q))}")
    print(f"§9.6   (10 + 3i)^40 = {s2(pow2(f, 40, q))}, chapter 8's e(P, P)")
    # §9.7 the checks, with this file's own pairing
    e = pairing((1, 2), g)
    print(f"§9.7 e(G1, G2), w^0 part: {cut(e[0])}")
    print(f"§9.7 equal to the published py_ecc value: {e == PUBLISHED}")
    tower0 = ((e[0] + 9 * e[6]) % P, e[6])
    print(f"§9.7 its first two-part number in the floors: {cut(tower0[0])} + {cut(tower0[1])}i")
    print(f"§9.7 e(G1, G2) is not 1: {e != ONE12}; e^r = 1: {pow12(e, R) == ONE12}")
    ark = 12 * U ** 3 + 6 * U ** 2 + 2 * U
    print(f"§9.7 arkworks's power 12u^3 + 6u^2 + 2u = 2u(6u^2 + 3u + 1) = {cut(ark)} "
          f"({ark.bit_length()} bits): {ark == 2 * U * (6 * U * U + 3 * U + 1)}; "
          f"shares no factor with r: {gcd(ark, R) == 1}")
    a, b = 6, 35
    left = pairing(g1_mul(a), g2_mul(g, b))
    print(f"§9.7 e([6]G1, [35]G2) = e(G1, G2)^210: {left == pow12(e, a * b)}")
    print(f"§9.7 on the 11-hour clock, every hand squared: 1 -> {s2(pow2((1, 0), 2, q))}, "
          f"5 + 3i -> {s2(pow2((5, 3), 2, q))}, 5 + 8i -> {s2(pow2((5, 8), 2, q))}")
    print(f"§9.7 one notch forward, one back: (5 + 3i) × (5 + 8i) = {s2(m2((5, 3), (5, 8), q))}")
    # §9.8 anatomy
    print("§9.8 G1 point 2 × 32 = 64 bytes; G2 point 4 × 32 = 128; pairing value 12 × 32 = 384")
    # §9.9 chapter 6's cubic at full size
    for who, x in (("Peggy", 3), ("the cheat", 4)):
        x2, x3 = x * x % R, x ** 3 % R
        first = [x, x2, (x3 + x + 5) % R]
        second = [x, x, 1]
        third = [x2, x3, 35]
        curves = [interpolate(t, R) for t in (first, second, third)]
        names = ", ".join(
            f"{n} = " + " ".join(signed(c, R) for c in reversed(co))
            for n, co in zip("ABC", curves))
        print(f"§9.9 {who}, x = {x}: totals {first} {second} {third}; top power first: {names}")
    print(f"§9.9 one half on the r-hour clock: {cut(pow(2, -1, R))} = (r + 1) / 2: "
          f"{pow(2, -1, R) == (R + 1) // 2}")
    # §9.11 your turn
    q = 11
    print(f"§9.11 (3 + 4i) × (8 + 2i) on the 11-hour clock: 24 - 8 = {wrap(16, q)}; "
          f"6 + 32 = {wrap(38, q)}: {s2(m2((3, 4), (8, 2), q))}")
    print(f"§9.11 one over 3 + 4i on the 11-hour clock: 9 + 16 = {wrap(25, q)}, one over 3 is "
          f"{pow(3, -1, q)}; (3 - 4i) × 4 = {s2(inv2((3, 4), q))}; check {s2(m2((3, 4), inv2((3, 4), q), q))}")


def vectors(d):
    cases = json.load(open(f"{d}/bn256Pairing.json"))
    same = 0
    for c in cases:
        data = bytes.fromhex(c["Input"])
        f = ONE12
        for k in range(0, len(data), 192):
            n = [int.from_bytes(data[k + 32 * j:k + 32 * j + 32], "big") for j in range(6)]
            p1 = None if n[0] == n[1] == 0 else (n[0], n[1])
            q = None if not any(n[2:]) else ((n[3], n[2]), (n[5], n[4]))
            assert p1 is None or (p1[1] ** 2 - p1[0] ** 3 - 3) % P == 0
            assert q is None or (g2_on(q) and g2_mul(q, R) is None)
            f = mul12(f, miller(p1, q))
        got = int(pow12(f, FINAL) == ONE12)
        want = int(c["Expected"], 16)
        same += got == want
        print(f"{c['Name']}: expected {want}, byhand.py {got}")
    print(f"byhand.py: {same} of {len(cases)} equal")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--vectors":
        vectors(sys.argv[2])
    else:
        main()
