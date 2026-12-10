#!/usr/bin/env python3
"""Chapter 8's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them. A second calculator that
shares no code with mum's Rust, and computes the pairing another way: mum
goes through r's bits (double-and-add); this file walks P one step at a
time, multiplying in one line per step.

With --table P it prints every e([a]P, [b]P) on the p-hour toy curve in
the same format as `mum pairing table P`, so the two can be compared
line by line (run.sh does)."""
import sys

O = None  # the point at infinity

# The toy curves: p -> (r, P). y^2 = x^3 + x on the p-hour clock.
TOYS = {11: (3, (5, 3)), 23: (3, (18, 10)), 59: (5, (35, 31)), 67: (17, (62, 65))}


class Two:
    """a + b·i on the p-hour clock, with i·i = -1."""

    def __init__(self, a, b, p):
        self.a, self.b, self.p = a % p, b % p, p

    def __add__(self, o):
        o = lift(o, self.p)
        return Two(self.a + o.a, self.b + o.b, self.p)

    def __sub__(self, o):
        o = lift(o, self.p)
        return Two(self.a - o.a, self.b - o.b, self.p)

    def __neg__(self):
        return Two(-self.a, -self.b, self.p)

    def __mul__(self, o):
        o = lift(o, self.p)
        return Two(self.a * o.a - self.b * o.b, self.a * o.b + self.b * o.a, self.p)

    __rmul__ = __mul__

    def inv(self):
        n = pow(self.a * self.a + self.b * self.b, -1, self.p)
        return Two(self.a * n, -self.b * n, self.p)

    def __truediv__(self, o):
        return self * lift(o, self.p).inv()

    def __pow__(self, e):
        acc, x = Two(1, 0, self.p), self
        while e:
            if e & 1:
                acc = acc * x
            x, e = x * x, e >> 1
        return acc

    def __eq__(self, o):
        o = lift(o, self.p)
        return (self.a, self.b) == (o.a, o.b)

    def __hash__(self):
        return hash((self.a, self.b))

    def is_zero(self):
        return self.a == 0 and self.b == 0

    def __repr__(self):
        if self.b == 0:
            return str(self.a)
        if self.a == 0:
            return f"{self.b}i"
        return f"{self.a} + {self.b}i"


def lift(v, p):
    return v if isinstance(v, Two) else Two(v, 0, p)


# ---- the curve, for points whose numbers may have two parts -------------


def add(u, v, p):
    """The ruler rule on y^2 = x^3 + x; slope (3x^2 + 1) / (2y) for a tangent."""
    if u is O:
        return v
    if v is O:
        return u
    (x1, y1), (x2, y2) = u, v
    if x1 == x2 and (y1 + y2).is_zero():
        return O
    if x1 == x2:
        m = (3 * x1 * x1 + 1) / (2 * y1)
    else:
        m = (y2 - y1) / (x2 - x1)
    x3 = m * m - x1 - x2
    return (x3, m * (x1 - x3) - y1)


def mul(k, u, p):
    acc = O
    for _ in range(k):
        acc = add(acc, u, p)
    return acc


def pt(q, p):
    return O if q is O else (Two(q[0], 0, p), Two(q[1], 0, p))


def plain(q):
    return "O" if q is O else f"({q[0]}, {q[1]})"


def twin(q, p):
    return O if q is O else (-q[0], q[1] * Two(0, 1, p))


def line_value(t, q, s, p):
    """Line through t and q (tangent if equal) at s, over the upright line
    through t + q at s."""
    (xt, yt), (xs, ys) = t, s
    if q != O and t[0] == q[0] and not (t[1] == q[1] and not t[1].is_zero()):
        return xs - xt  # upright: t + q = O
    if t[0] == q[0]:
        m = (3 * xt * xt + 1) / (2 * yt)
    else:
        m = (q[1] - yt) / (q[0] - xt)
    value = ys - yt - m * (xs - xt)
    sum_ = add(t, q, p)
    return value if sum_ is O else value / (xs - sum_[0])


def walk_lines(u, s, r, p):
    """One step at a time: T = P, [2]P, ..., [r-1]P; at each step multiply
    in the line through T and P, measured at s."""
    f, t = Two(1, 0, p), u
    for _ in range(r - 1):
        f = f * line_value(t, u, s, p)
        t = add(t, u, p)
    assert t is O
    return f


def pairing(u, v, r, p):
    """Tate's, with the twin: lines along u's walk at v's twin, then the
    final power (p^2 - 1) / r."""
    if u is O or v is O:
        return Two(1, 0, p)
    return walk_lines(pt(u, p), twin(pt(v, p), p), r, p) ** ((p * p - 1) // r)


def curve_points(p):
    return [(x, y) for x in range(p) for y in range(p) if (y * y - x ** 3 - x) % p == 0]


def hide(k, p):
    r, g = TOYS[p]
    acc = O
    for _ in range(k % r):
        acc = add(acc, pt(g, p), p)
    return O if acc is O else (acc[0].a, acc[1].a)


def steps(q, p):
    r, _ = TOYS[p]
    return next(k for k in range(r) if hide(k, p) == q)


def line(s):
    print(s)


def main():
    # ---- 8.2 the hand ----------------------------------------------------
    line(f"§8.2 the hand has 17 positions: 3 * 5 = {3 * 5}, turns 15; a cheat's 14 turns 14")
    line(f"§8.2 hidden numbers count on the 17-hour clock: 5 * 5 = 25 -> {25 % 17}")

    # ---- 8.3 two-part numbers -------------------------------------------
    p = 11
    sq = sorted({y * y % p for y in range(p)})
    line(f"§8.3 squares on the 11-hour clock: {sq}; -1 = 10 is not one of them")
    cubes = [a ** 3 % p for a in range(1, p)]
    line(f"§8.3 cubes of 1..10 on the 11-hour clock: {cubes}; only 1 cubes to 1")
    i = Two(0, 1, p)
    line(f"§8.3 i * i = {i * i} (that is, -1)")
    x, y = Two(5, 3, p), Two(2, 9, p)
    line(f"§8.3 (5 + 3i) + (2 + 9i) = 7 + 12i -> {x + y}")
    line(f"§8.3 (5 + 3i) * (2 + 9i): 5*2 = 10, 5*9i = 45i, 3i*2 = 6i, 3i*9i = 27(i*i) = -27; "
         f"10 - 27 = {10 - 27} -> {(10 - 27) % p}, 45 + 6 = 51 -> {51 % p}: {x * y}")
    g = Two(5, 3, p)
    line(f"§8.3 (5 + 3i)^2: 25 - 9 = 16 -> 5, 15 + 15 = 30 -> 8: {g * g}")
    line(f"§8.3 (5 + 3i)^3 = (5 + 8i)(5 + 3i): 25 - 24 = 1, 15 + 40 = 55 -> 0: {g ** 3}")
    table = []
    for a, b in ((3, 5), (6, 8), (5, 8), (1, 3), (10, 3)):
        z = Two(a, b, p)
        table.append(f"({z})^2 = {z * z}")
    line("§8.3 squares of two-part numbers: " + "; ".join(table))
    line(f"§8.3 one over (5 + 3i) is (5 - 3i) / (25 + 9) = {g.inv()}; check: {g * g.inv()}")
    line(f"§8.3 11 * 11 - 1 = {p * p - 1} = 3 * 40; 11 - 1 = 10 is not a multiple of 3")
    k7 = next(k for k in range(1, 13) if (7 ** k - 1) % 13 == 0)
    line(f"§8.3 chapter 7's tiny curve: 7^k - 1 is first a multiple of 13 at k = {k7}: "
         + ", ".join(f"7^{k} -> {pow(7, k, 13)}" for k in range(1, 13)) + " (on the 13-hour clock)")

    # ---- 8.4 the toy curve ------------------------------------------------
    pts = curve_points(p)
    line(f"§8.4 y^2 on the 11-hour clock, y = 0..10: {[y * y % p for y in range(p)]}")
    line(f"§8.4 x^3 + x on the 11-hour clock, x = 0..10: {[(x ** 3 + x) % p for x in range(p)]}")
    line(f"§8.4 {len(pts)} points and O, {len(pts) + 1} in all: "
         + " ".join(f"({a}, {b})" for a, b in pts))
    line(f"§8.4 P = (5, 3): 3^2 = 9; 5^3 + 5 = 130 = 11 * 11 + 9 -> {130 % p}")
    line(f"§8.4 tangent at P: (3 * 25 + 1) / (2 * 3) = 76 / 6; 76 -> {76 % p}; 1/6 = {pow(6, -1, p)}; "
         f"m = 10 * 2 = 20 -> {20 % p}")
    line(f"§8.4 [2]P: x = 81 - 5 - 5 = 71 -> {71 % p}; y = 9 * (5 - 5) - 3 = -3 -> {-3 % p}: "
         f"{hide(2, p)}; [3]P = {plain(hide(3, p))}")
    tw = twin(pt((5, 3), p), p)
    line(f"§8.4 P's twin: (-5, 3i) = ({tw[0]}, {tw[1]}); (3i)^2 = {tw[1] * tw[1]}, "
         f"6^3 + 6 = 222 -> {222 % p}")

    # ---- 8.5 e(P, P) by hand -----------------------------------------------
    s = tw
    for q in ((5, 3), (5, 8), (7, 3)):
        sc = q[1] - 3 - 9 * (q[0] - 5)
        line(f"§8.5 the tangent's recipe at {q}: {q[1]} - 3 - 9 * ({q[0]} - 5) = {sc} -> {sc % p}")
    v = s[1] - 3 - 9 * (s[0] - 5)
    line(f"§8.5 the tangent's value at the twin: 3i - 3 - 9 * (6 - 5) = -12 + 3i -> {v}")
    acc, k = v, 1
    while k * 2 <= 40:
        prev = acc
        acc, k = acc * acc, k * 2
        pa, pb = prev.a, prev.b
        line(f"§8.5 (10 + 3i)^{k} = ({prev})^2: {pa} * {pa} - {pb} * {pb} = {pa * pa - pb * pb} -> {acc.a}; "
             f"{pa} * {pb} + {pb} * {pa} = {2 * pa * pb} -> {acc.b}: {acc}")
    line(f"§8.5 (10 + 3i)^40 = (10 + 3i)^32 * (10 + 3i)^8 = ({v ** 32}) * ({v ** 8}) = {v ** 40}")
    line(f"§8.5 Fermat on the 11-hour clock: 2^10 = {2 ** 10} = {2 ** 10 // p} * 11 + {2 ** 10 % p}; "
         f"11 * 11 = {p * p} two-part numbers, {p * p - 1} besides 0; 40 = 32 + 8")
    line(f"§8.5 why 40: 121 - 1 = 120 two-part numbers besides 0, 120 = 3 * 40; (10 + 3i)^120 = {v ** 120}; "
         f"every nonzero x: x^120 = 1 on {sum((Two(a, b, p) ** 120) == 1 for a in range(p) for b in range(p)) } of 120")
    line(f"§8.5 a plain hour to the power 40: " + ", ".join(f"{a}^40 = {pow(a, 40, p)}" for a in range(1, p))
         + " (40 = 10 * 4, and a^10 = 1)")
    e1 = pairing((5, 3), (5, 3), 3, p)
    line(f"§8.5 e(P, P) = {e1}, one step at a time; the hand: 1, {e1}, {e1 ** 2}; "
         f"(5 + 3i)^3 = {e1 ** 3}")
    v2 = s[1] - 8 - 2 * (s[0] - 5)
    line(f"§8.5 e([2]P, P): tangent at (5, 8): 76 / 16; 16 -> 5, 1/5 = {pow(5, -1, p)}, "
         f"m = 10 * 9 = 90 -> {90 % p}; at the twin: 3i - 8 - 2 * 1 = -10 + 3i -> {v2}")
    acc, k, sqs = v2, 1, []
    while k * 2 <= 40:
        acc, k = acc * acc, k * 2
        sqs.append(f"^{k} = {acc}")
    line("§8.5 (1 + 3i) squared and squared again: " + ", ".join(sqs))
    line(f"§8.5 (1 + 3i)^40 = {v2 ** 40}; e([2]P, P) = {pairing((5, 8), (5, 3), 3, p)}")
    for a in (1, 2):
        row = [f"e([{a}]P, [{b}]P) = {pairing(hide(a, p), hide(b, p), 3, p)}"
               f" vs e(P, P)^{a * b} = {e1 ** (a * b)}" for b in (1, 2)]
        line("§8.5 " + "; ".join(row))

    # ---- 8.6 multiplying in the dark ----------------------------------------
    p, r = 67, 17
    first = next(q for q in range(5, 1000) if q % 4 == 3 and all(q % d for d in range(2, q)) and (q + 1) % 17 == 0)
    line(f"§8.6 the first prime that leaves 3 when divided by 4 and has p + 1 a multiple of 17: {first} "
         f"(68 = 4 * 17); final power (67 * 67 - 1) / 17 = {(67 * 67 - 1) // 17}")
    line(f"§8.6 67 * 67 = {67 * 67} two-part numbers, {67 * 67 - 1} besides 0; "
         f"{67 * 67 - 1} / 17 = {(67 * 67 - 1) // 17}")
    g67 = pairing((62, 65), (62, 65), r, p)
    line(f"§8.6 67-hour curve: {len(curve_points(p)) + 1} points, P = (62, 65), r = {r}, "
         f"e(P, P) = {g67}")
    pa, pb, pc = hide(3, p), hide(5, p), hide(15, p)
    left, right = pairing(pa, pb, r, p), pairing(pc, (62, 65), r, p)
    line(f"§8.6 [3]P = {pa}, [5]P = {pb}, [15]P = {pc}; e([3]P, [5]P) = {left}, "
         f"e([15]P, P) = {right}")
    line(f"§8.6 cheat: [14]P = {hide(14, p)}, e([14]P, P) = {pairing(hide(14, p), (62, 65), r, p)}")
    hand = [f"{k}: {g67 ** k}" for k in range(r)]
    line("§8.6 the hand e(P, P)^k: " + ", ".join(hand))

    def at5(c):
        return sum(ci * 5 ** j for j, ci in enumerate(c)) % r

    line(f"§8.6 s = 5: [1]P = {hide(1, p)}, [5]P = {hide(5, p)}, [25]P = [{25 % r}]P = {hide(25, p)}")
    line(f"§8.6 Z(5) = (5 - 1)(5 - 2)(5 - 3) = 24 -> {24 % r}")
    for who, cs in (("Peggy", ([0, 10, 10], [1, 3, 16], [15, 16, 12], [11, 7])),
                    ("cheat", ([3, 4, 14], [1, 13, 7], [10, 2, 4], [16, 13]))):
        a, b, c, h = (at5(x) for x in cs)
        line(f"§8.6 {who}: A(5) = {a}, B(5) = {b}, C(5) = {c}, H(5) = {h}; "
             f"A * B = {a * b} -> {a * b % r}; C + 7 * H = {c + 7 * h} -> {(c + 7 * h) % r}")
        hid = [hide(x, p) for x in (a, b, c, h)]
        rhs = add(pt(hid[2], p), mul(7, pt(hid[3], p), p), p)
        rhs = (rhs[0].a, rhs[1].a)
        el = pairing(hid[0], hid[1], r, p)
        er = pairing(rhs, (62, 65), r, p)
        line(f"§8.6 {who}: [A]P = {hid[0]}, [B]P = {hid[1]}, [C]P = {hid[2]}, [H]P = {hid[3]}; "
             f"[C]P + 7 * [H]P = {rhs}; e([A]P, [B]P) = {el}, e(.., P) = {er}: "
             f"{'equal' if el == er else 'different'}")

    line(f"§8.6 Victor's step 3 by labels: 7 * [12]P = [84]P, 84 = 4 * 17 + {84 % r} -> [{84 % r}]P; "
         f"[4]P + [16]P = [20]P -> [{20 % r}]P = {hide(20 % r, p)}")
    gap = add(pt(hide(6, p), p), mul(7, O, p), p)  # [C]P + 7 * [H]P with H = O
    gl, gr = pairing(hide(2, p), hide(3, p), r, p), pairing((gap[0].a, gap[1].a), (62, 65), r, p)
    line(f"§8.6 the gap: [2]P, [3]P, [6]P and O for H: 2 * 3 = 6; 6 + 7 * 0 = 6; "
         f"e([2]P, [3]P) = {gl}, e([6]P + 7 * O, P) = {gr}, e(P, P)^6 = {g67 ** 6}")

    # ---- 8.7 every pair, every curve -----------------------------------------
    for p, (r, g) in TOYS.items():
        e = pairing(g, g, r, p)
        good = sum(pairing(hide(a, p), hide(b, p), r, p) == e ** (a * b)
                   for a in range(r) for b in range(r))
        line(f"§8.7 p = {p}: r = {r}, e(P, P) = {e}, e(P, [2]P) = {pairing(g, hide(2, p), r, p)}; "
             f"{good} of {r * r} pairs equal e(P, P)^(a*b)")

    # ---- 8.8 anatomy ----------------------------------------------------------
    p = 11
    for z in (Two(5, 3, p), Two(5, 4, p), Two(6, 3, p), Two(3, 5, p)):
        line(f"§8.8 ({z})^3 = {z ** 3}")

    # ---- 8.9 the wall ---------------------------------------------------------
    bp = 21888242871839275222246405745257275088696311157297823662689037894645226208583
    br = 21888242871839275222246405745257275088548364400416034343698204186575808495617
    fp = (bp ** 12 - 1) // br
    line(f"§8.9 BN254's final power (p^12 - 1) / r: {fp.bit_length()} bits, {len(str(fp))} digits; "
         f"p^12: {(bp ** 12).bit_length()} bits")
    line(f"§8.9 BN254's hand: 12 parts of 254 bits, p^12 has about 12 * 254 = {12 * 254} bits; "
         f"a 3-step walk: r = 3 = {bin(3)[2:]} in binary, {(3).bit_length()} bits")
    line(f"§8.9 walking back on the 11-hour curve: (5, 8) is [{steps((5, 8), 11)}]P")
    for q in ((9, 1), (17, 21), (36, 23)):
        line(f"§8.9 67-hour curve: {q} is [{steps(q, 67)}]P")
    e = pairing((36, 23), (62, 65), 17, 67)
    line(f"§8.9 the hand: e([c]P, P) = {e} = e(P, P)^{next(k for k in range(17) if g67 ** k == e)}")

    # ---- 8.10 your turn ---------------------------------------------------------
    p = 11
    x, y = Two(2, 5, p), Two(3, 4, p)
    line(f"§8.10 1: (2 + 5i)(3 + 4i): 6 - 20 = -14 -> {-14 % p}, 8 + 15 = 23 -> {23 % p}: {x * y}")
    line(f"§8.10 1: (5 + 3i)(5 + 8i): 25 - 24 = 1, 40 + 15 = 55 -> 0: {Two(5, 3, p) * Two(5, 8, p)}")
    p, r = 59, 5
    g59 = pairing((35, 31), (35, 31), r, p)
    line("§8.10 59-hour hand: " + ", ".join(f"e(P, P)^{k} = {g59 ** k}" for k in range(r)))
    line(f"§8.10 2: e([2]P, [3]P) = {pairing(hide(2, p), hide(3, p), r, p)}; 6 -> {6 % r}; "
         f"e(P, P)^2 * e(P, P)^4 = (46 + 3i)(42 + 40i): 1932 - 120 = 1812 -> {1812 % p}, "
         f"1840 + 126 = 1966 -> {1966 % p}: {g59 ** 2 * g59 ** 4}")
    line(f"§8.10 3: c = 7 -> {7 % r}: e([7]P, P) = {pairing(hide(7, p), (35, 31), r, p)}, "
         f"not {pairing(hide(2, p), hide(3, p), r, p)}; [7]P = {hide(7, p)} = [2]P")
    line(f"§8.10 3: c = 11 -> {11 % r}: [11]P = {hide(11, p)} = [1]P, the same point as [6]P = {hide(6, p)}")


def table(p):
    r, _ = TOYS[p]
    for a in range(r):
        for b in range(r):
            e = pairing(hide(a, p), hide(b, p), r, p)
            print(p, a, b, e.a, e.b)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--table":
        table(int(sys.argv[2]))
    else:
        main()
