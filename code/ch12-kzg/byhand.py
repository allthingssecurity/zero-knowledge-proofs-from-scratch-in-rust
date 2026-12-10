#!/usr/bin/env python3
"""Chapter 12's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them. It shares no code with
mum's Rust: the toy curve and its pairing are chapter 11's byhand.py (which
is chapter 8's, one line per step of P's walk), loaded from that folder.

With --referee FILE PTAU it is also a second calculator for mum's run on
BN254: it reads the curve, the hour, the value and the two points mum wrote
(`mum kzg run ... --out DIR` writes DIR/kzg-open.txt), reads the hidden
powers from the .ptau file itself, works out the commitment and the receipt
again, and checks the pairing equation with chapter 9's byhand.py pairing
(py_ecc's way, rewritten there). A few seconds."""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def load(folder, name):
    path = os.path.join(HERE, "..", folder, "byhand.py")
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


toy = load("ch11-ceremony", "ch11_byhand")
R, PH = 17, 67  # hidden numbers count on the 17-hour clock; points on the 67


def wrap(v, n=R):
    """'720 = 42 × 17 + 6, so 6' when v goes round the clock, else 'v'."""
    if 0 <= v < n:
        return str(v)
    q, rem = divmod(v, n)
    return f"{v} = {q} × {n} + {rem}, so {rem}"


def point(k):
    return toy.hide(k % R, PH)


def show(q):
    return toy.plain(q)


def padd(u, v):
    """Two points of the toy curve added with the ruler rule (chapter 7)."""
    s = toy.add(toy.pt(u, PH), toy.pt(v, PH), PH)
    return None if s is None else (s[0].a, s[1].a)


def pmul(k, u):
    acc = None
    for _ in range(k % R):
        acc = padd(acc, u)
    return acc


def which(q):
    return toy.steps(q, PH)


def hand(a, b):
    """The hand for two points: e(a, b) on the 67-hour curve."""
    return toy.pairing(a, b, R, PH)


def notches(a, b):
    return toy.e(a, b)


def divide(coeffs, z, n=R):
    """f(x) / (x - z) the short way: (quotient, remainder = f(z))."""
    q, carry = [0] * (len(coeffs) - 1), 0
    for i in range(len(coeffs) - 1, -1, -1):
        carry = (coeffs[i] + carry * z) % n
        if i > 0:
            q[i - 1] = carry
    return q, carry


def text(c):
    parts = []
    for i in range(len(c) - 1, -1, -1):
        if c[i] == 0:
            continue
        x = "" if i == 0 else ("x" if i == 1 else f"x^{i}")
        parts.append(x if c[i] == 1 and i > 0 else f"{c[i]}{x}")
    return " + ".join(parts) or "0"


def ev(c, x, n=R):
    return sum(k * x ** i for i, k in enumerate(c)) % n


def line(s):
    print(s)


def main():
    s = 5
    one, sp, s2p = point(1), point(s), point(s * s)
    # §12.1: blobs, as an example of the scale (EIP-4844's constants)
    line(f"§12.1 a blob: 4,096 numbers of 32 bytes = {4096 * 32:,} bytes = {4096 * 32 // 1024} KiB; "
         f"commitment and proof 48 bytes each")
    # §12.2: the toolbox and the commitment
    line(f"§12.2 the toolbox, s = 5: [1]P = {show(one)}, [s]P = {show(sp)}, "
         f"[s^2]P = [{wrap(25)}]P = {show(s2p)}")
    line(f"§12.2 A(x) = 10x^2 + 10x; A(5) = 10 × 25 + 10 × 5 = {wrap(300)}")
    p2, p1 = pmul(10, s2p), pmul(10, sp)
    line(f"§12.2 10 × [8]P = [{wrap(80)}]P = {show(p2)}; "
         f"10 × [5]P = [{wrap(50)}]P = {show(p1)}")
    c = padd(p2, p1)
    line(f"§12.2 the sum: [12 + 16]P = [{wrap(28)}]P = {show(c)} = [{which(c)}]P")
    line(f"§12.2 chapter 7's table: 0 × [1]P + 10 × [s]P + 10 × [s^2]P = [{which(c)}]P")
    # §12.3: the opening at the hour 8
    z, a = 8, [0, 10, 10]
    y = ev(a, z)
    line(f"§12.3 A(8) = 10 × 64 + 10 × 8 = {wrap(720)}")
    line(f"§12.3 A(x) - 6: the plain number 0 - 6 = -6 = 11, so 10x^2 + 10x + 11")
    line("§12.3 round 1: 10x^2 / x = 10x; 10x × (x - 8) = 10x^2 - 80x; "
         f"take away: 10x - (-80x) = 90x, and {wrap(90)}: 5x; left 5x + 11")
    line("§12.3 round 2: 5x / x = 5; 5 × (x - 8) = 5x - 40; "
         f"take away: 11 - (-40) = {wrap(51)}; left 0")
    q, rem = divide([(-y) % R, 10, 10], z)
    line(f"§12.3 quotient q(x) = {text(q)}, remainder {rem}")
    line(f"§12.3 check: (10x + 5)(x - 8) = 10x^2 - 80x + 5x - 40 = 10x^2 - 75x - 40; "
         f"-75 = {(-75) % R}, -40 = {(-40) % R}: 10x^2 + 10x + 11")
    w = padd(pmul(10, sp), pmul(5, one))
    line(f"§12.3 q(5) = 10 × 5 + 5 = {wrap(55)}; the receipt 10 × [s]P + 5 × [1]P "
         f"= [{wrap(50 + 5)}]P = {show(w)}")
    assert which(w) == ev(q, s) == 4
    # §12.4: Victor's check
    left = padd(c, pmul(R - y, one))
    right = padd(sp, pmul(R - z, one))
    line(f"§12.4 C - [6]P = [11 - 6]P = [5]P = {show(left)}")
    line(f"§12.4 [s]P - [8]P = [5 - 8]P = [-3]P = [{(-3) % R}]P = {show(right)}")
    line(f"§12.4 left: e([5]P, [1]P), 5 × 1 = 5 notches: {hand(left, one)}")
    line(f"§12.4 right: e([4]P, [14]P), 4 × 14 = {wrap(56)} notches: {hand(w, right)}")
    line(f"§12.4 in numbers: A(5) - 6 = 11 - 6 = 5; q(5) × (5 - 8) = 4 × (-3) = -12 = {(-12) % R}")
    line(f"§12.4 table of hands: 1 notch {notches(1, 1)}, 4 notches {notches(4, 1)}, "
         f"5 notches {notches(5, 1)}, 10 notches {notches(10, 1)}")
    # §12.5: the lie
    lie = 7
    q7, rem7 = divide([(-lie) % R, 10, 10], z)
    line(f"§12.5 A(x) - 7 = 10x^2 + 10x + {(-7) % R}; divided by (x - 8): {text(q7)}, "
         f"remainder 6 - 7 = -1 = {rem7}")
    l7 = padd(c, pmul(R - lie, one))
    line(f"§12.5 her receipt [4]P: left e([11 - 7]P, [1]P) = e([{which(l7)}]P, [1]P), "
         f"{hand(l7, one)}; right 5 notches, {hand(w, right)}")
    inv14 = pow(14, -1, R)
    need = (11 - lie) * inv14 % R
    line(f"§12.5 one over 14: 14 × {inv14} = {wrap(14 * inv14)}; "
         f"the passing receipt hides (11 - 7) / (5 - 8) = 4 × {inv14} = {wrap(4 * inv14)}")
    passing = [k for k in range(R) if hand(l7, one) == hand(point(k), right)]
    line(f"§12.5 of the 17 points [0]P to [16]P, the ones that pass: {passing}")
    assert passing == [need]
    line(f"§12.5 the passing receipt, checked: {need} × 14 = {wrap(need * 14)} notches, "
         f"the left hand's 11 - 7 = 4")
    assert need * 14 % R == 4
    # §12.6: two curves, one receipt
    b = [1, 3, 16]
    yb = ev(b, z)
    line(f"§12.6 B(x) = 16x^2 + 3x + 1: B(5) = 16 × 25 + 3 × 5 + 1 = {wrap(416)}; "
         f"B(8) = 16 × 64 + 3 × 8 + 1 = {wrap(1049)}")
    cb = point(ev(b, s))
    v = 3
    mixed = [(x + v * t) % R for x, t in zip(a, b)]
    line(f"§12.6 A + 3 × B: x^2: 10 + 48 = {wrap(58)}; x: 10 + 9 = {wrap(19)}; "
         f"plain: 0 + 3 = 3; so {text(mixed)}")
    ym = (y + v * yb) % R
    line(f"§12.6 the mixed value: 6 + 3 × 12 = {wrap(42)}; check: "
         f"7 × 64 + 2 × 8 + 3 = {wrap(7 * 64 + 16 + 3)}")
    mq, mrem = divide([(mixed[0] - ym) % R] + mixed[1:], z)
    line(f"§12.6 minus 8: 3 - 8 = -5 = {(-5) % R}: 7x^2 + 2x + 12")
    line("§12.6 round 1: 7x; 7x × (x - 8) = 7x^2 - 56x; take away: "
         f"2x - (-56x) = 58x, and {wrap(58)}: 7x; left 7x + 12")
    line(f"§12.6 round 2: 7; 7 × (x - 8) = 7x - 56; take away: 12 + 56 = {wrap(68)}; "
         f"quotient {text(mq)}, remainder {mrem}")
    qb, _ = divide([(1 - yb) % R, 3, 16], z)
    line(f"§12.6 the two receipts' curves: A's {text(q)}, B's {text(qb)}; "
         f"10x + 5 + 3 × (16x + 12) = 58x + 41 = {text([(5 + 36) % R, (10 + 48) % R])}")
    wm = point(ev(mq, s))
    line(f"§12.6 one receipt: q(5) = 7 × 5 + 7 = {wrap(42)}: [{which(wm)}]P = {show(wm)}")
    cm = padd(c, pmul(v, cb))
    line(f"§12.6 Victor mixes the seals: [11]P + 3 × [8]P = [{wrap(35)}]P = {show(cm)}")
    lm = padd(cm, pmul(R - ym, one))
    line(f"§12.6 left: [1 - 8]P = [-7]P = [{which(lm)}]P, 10 notches: {hand(lm, one)}; "
         f"right: e([8]P, [14]P), 8 × 14 = {wrap(112)}: {hand(wm, right)}")
    ya, ybad = 7, 11
    for vv in (1, 3):
        line(f"§12.6 two lies, weight {vv}: {ya} + {vv} × {ybad} = {wrap(ya + vv * ybad)}; "
             f"the truth 6 + {vv} × 12 = {wrap(6 + vv * 12)}")
    through = [vv for vv in range(R) if (ya + vv * ybad - 6 - vv * 12) % R == 0]
    line(f"§12.6 the lies differ by 1 - weight; weights that let them through: {through}")
    # §12.7: the check with z moved to the left, first on the toy numbers
    line(f"§12.7 in the open: 11 - 6 = 4 × (5 - 8) = 4 × 5 - 4 × 8 = 20 - 32 = -12 = {(-12) % R}; "
         f"add 4 × 8 to both sides: 11 - 6 + 8 × 4 = 5 × 4")
    line(f"§12.7 moved: A(5) - 6 + 8 × q(5) = 11 - 6 + 32 = {wrap(37)}; "
         f"5 × q(5) = {wrap(20)}")
    line(f"§12.7 Hermez 2^12: 2 × 4,096 - 1 = {2 * 4096 - 1:,} G1 powers, "
         f"curves up to degree {2 * 4096 - 2:,}")
    # §12.9: costs
    line(f"§12.9 degree 4,095: 4,096 points multiplied for the seal, "
         f"4,095 for the receipt")
    # §12.10 and §12.11: sizes
    n = 1701
    line(f"§12.10 the 9-by-9 Sudoku's curve A: {n:,} coefficients × 32 bytes = {n * 32:,} bytes "
         f"= {n * 32 / 1024:.1f} KiB")
    line(f"§12.11 what travels: 64 + 32 + 64 = {64 + 32 + 64} bytes; "
         f"the opening alone 64 + 32 = {64 + 32}")
    line(f"§12.11 {n * 32:,} / 160 = {n * 32 / 160:.1f}")
    line(f"§12.11 a blob: {4096 * 32:,} bytes against 48 + 32 + 48 = {48 + 32 + 48}")
    # §12.13: Your turn
    f2 = [3, 2]
    c2 = point(ev(f2, s))
    q2, y2 = divide(f2, 4)
    line(f"§12.13 f(x) = 2x + 3: f(5) = {ev(f2, s)}, seal 2 × [s]P + 3 × [1]P = "
         f"[13]P = {show(padd(pmul(2, sp), pmul(3, one)))}")
    line(f"§12.13 f(4) = 2 × 4 + 3 = {y2}; quotient {text(q2)}, receipt [2]P = {show(point(2))}")
    l2 = padd(c2, pmul(R - y2, one))
    r2 = padd(sp, pmul(R - 4, one))
    line(f"§12.13 left e([13 - 11]P, [1]P) = {hand(l2, one)}; right e([2]P, [5 - 4]P) = "
         f"{hand(point(2), r2)}")
    zs = padd(sp, pmul(R - s, one))
    line(f"§12.13 z = s = 5: [s]P - [5]P = {show(zs)}; every receipt's hand: "
         f"{sorted({str(hand(point(k), zs)) for k in range(R)})}")
    l5 = padd(c, pmul(R - ev(a, 5), one))
    line(f"§12.13 z = 5, y = A(5) = 11: left [11 - 11]P = {show(l5)}, hand {hand(l5, one)}: "
         f"all 17 receipts pass")


# ---- the second calculator for mum's BN254 run -------------------------


def ptau_powers(path, count):
    """Section 2's first `count` points and section 3's first two, from a
    .ptau file: little-endian, multiplied by 2^256 (chapter 11's anatomy)."""
    p = ch09.P
    rinv = pow(2 ** 256, -1, p)
    data = open(path, "rb").read()
    assert data[:4] == b"ptau"
    nsec = int.from_bytes(data[8:12], "little")
    at, where = 12, {}
    for _ in range(nsec):
        kind = int.from_bytes(data[at:at + 4], "little")
        size = int.from_bytes(data[at + 4:at + 12], "little")
        where[kind] = at + 12
        at += 12 + size
    num = lambda o: int.from_bytes(data[o:o + 32], "little") * rinv % p
    g1 = [(num(where[2] + 64 * i), num(where[2] + 64 * i + 32)) for i in range(count)]
    g2 = []
    for i in range(2):
        o = where[3] + 128 * i
        g2.append(((num(o), num(o + 32)), (num(o + 64), num(o + 96))))
    return g1, g2


def referee(out, ptau):
    vals = {}
    for row in open(out):
        k, v = row.split()
        vals[k] = int(v)
    coeffs = [vals[f"coef{i}"] for i in range(len([k for k in vals if k.startswith("coef")]))]
    z, y = vals["z"], vals["y"]
    c_mum, w_mum = (vals["Cx"], vals["Cy"]), (vals["Wx"], vals["Wy"])
    r = ch09.R
    print(f"byhand.py --referee: a curve of degree {len(coeffs) - 1} from mum's run")
    g1, (g2, s2) = ptau_powers(ptau, len(coeffs))
    print(f"  read {len(g1)} powers [s^i]G1 and [1]G2, [s]G2 from {os.path.basename(ptau)}")
    print(f"  the first power is BN254's starting point (1, 2): {g1[0] == (1, 2)}")
    acc = None
    for k, pnt in zip(coeffs, g1):
        acc = ch09.g1_add(acc, ch09.g1_mul(k, pnt))
    print(f"  the commitment, worked out again: equal to mum's: {acc == c_mum}")
    yy = sum(k * pow(z, i, r) for i, k in enumerate(coeffs)) % r
    print(f"  f(z) by Python's own arithmetic: equal to mum's y: {yy == y}")
    q, rem = divide(coeffs, z, r)
    assert rem == y
    acc = None
    for k, pnt in zip(q, g1):
        acc = ch09.g1_add(acc, ch09.g1_mul(k, pnt))
    print(f"  the receipt from the quotient, worked out again: equal to mum's: {acc == w_mum}")
    neg = lambda pt: (pt[0], (-pt[1]) % ch09.P)

    def check(yv):
        left = ch09.g1_add(ch09.g1_add(c_mum, neg(ch09.g1_mul(yv, g1[0]))),
                           ch09.g1_mul(z, w_mum))
        f = ch09.mul12(ch09.miller(left, g2), ch09.miller(neg(w_mum), s2))
        return ch09.pow12(f, ch09.FINAL) == ch09.ONE12

    print(f"  e(C - [y]G1 + z·W, [1]G2) = e(W, [s]G2), with chapter 9's Python pairing: {check(y)}")
    print(f"  the same with y + 1: {check((y + 1) % r)}")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--referee":
        ch09 = load("ch09-real-pairing", "ch09_byhand")
        referee(sys.argv[2], sys.argv[3])
    else:
        main()
