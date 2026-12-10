#!/usr/bin/env python3
"""Chapter 7's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them. A second calculator that
shares no code with mum's Rust.

With --vectors DIR it also runs go-ethereum's EIP-196 test files
(bn256Add.json, bn256ScalarMul.json) through this file's own curve code."""
import json
import sys
from fractions import Fraction

P7, B = 7, 3
O = None  # the point at infinity

# BN254 (EIP-196): coordinates on the p-hour clock, r points in all
P = 21888242871839275222246405745257275088696311157297823662689037894645226208583
R = 21888242871839275222246405745257275088548364400416034343698204186575808495617


def on(pt, p):
    return pt is O or (pt[1] * pt[1] - pt[0] ** 3 - B) % p == 0


def add(a, b, p):
    if a is O:
        return b
    if b is O:
        return a
    (x1, y1), (x2, y2) = a, b
    if x1 == x2 and (y1 + y2) % p == 0:
        return O
    if a == b:
        s = 3 * x1 * x1 * pow(2 * y1, -1, p) % p
    else:
        s = (y2 - y1) * pow(x2 - x1, -1, p) % p
    x3 = (s * s - x1 - x2) % p
    return (x3, (s * (x1 - x3) - y1) % p)


def mul(k, pt, p):
    acc = O
    for bit in bin(k)[2:] if k else "":
        acc = add(acc, acc, p)
        if bit == "1":
            acc = add(acc, pt, p)
    return acc


def show(pt):
    return "O" if pt is O else f"({pt[0]}, {pt[1]})"


G7, G = (1, 2), (1, 2)


def k_of(pt):
    at, k = O, 0
    while True:
        if at == pt:
            return k
        at, k = add(at, G7, P7), k + 1


def line(s):
    print(s)


def main():
    # ---- 7.1 hiding on chapter 3's clock ------------------------------
    line(f"§7.1 23-hour clock: 2^3 = {pow(2, 3, 23)}, 2^4 = {pow(2, 4, 23)}; 8 * 16 = 128 = 5 * 23 + 13 -> "
         f"{8 * 16 % 23}; 2^7 = {pow(2, 7, 23)}")
    line(f"§7.1 NIST SP 800-57, 128 bits: a 3072-bit clock or a 256-bit curve; 3072 / 256 = {3072 // 256}")

    # ---- 7.2 the curve over ordinary numbers --------------------------
    line("§7.2 y^2 = x^3 + 3 at x = 1: 1 + 3 = 4 = 2^2, so (1, 2) and (1, -2)")
    s = Fraction(3 * 1, 2 * 2)
    x3 = s * s - 2
    y3 = s * (1 - x3) - 2
    line(f"§7.2 tangent at (1, 2): slope 3 * 1^2 / (2 * 2) = {s}; meets again at x = {x3}; "
         f"reflected: ({x3}, {y3})")
    line(f"§7.2 check: ({y3})^2 = {y3 * y3}, ({x3})^3 + 3 = {x3 ** 3} + 12288/4096 = {x3 ** 3 + 3}")
    line(f"§7.2 the curve crosses the x-axis at x = -(3^(1/3)) = {-(3 ** (1 / 3)):.3f}")

    # ---- 7.3 the tiny curve ------------------------------------------
    sq = [y * y % 7 for y in range(7)]
    line(f"§7.3 squares on the 7-hour clock, y = 0..6: {sq}")
    for x in range(7):
        v = x ** 3 + 3
        ys = [y for y in range(7) if y * y % 7 == v % 7]
        line(f"§7.3 x = {x}: x^3 + 3 = {v} -> {v % 7}; y = {ys if ys else 'none'}")
    pts = [(x, y) for x in range(7) for y in range(7) if on((x, y), 7)]
    line(f"§7.3 {len(pts)} points and O, {len(pts) + 1} in all: "
         + " ".join(show(q) for q in pts))
    line("§7.3 (5, 4): 4^2 = 16 -> 2; 5^3 + 3 = 128 = 18 * 7 + 2 -> 2: on the curve")

    # ---- 7.4 adding by hand ------------------------------------------
    line("§7.4 1/4 on the 7-hour clock is 2 (4 * 2 = 8 = 7 + 1); 1/5 is 3 (15 = 14 + 1); "
         "1/3 is 5 (15)")
    hops = [h % 7 for h in range(4, 4 * 7, 4)]
    line(f"§7.4 hops of 4 on the 7-hour clock: 4, 8 -> {hops[1]}: two hops, so one over 4 is 2")
    inv = {a: pow(a, -1, 7) for a in range(1, 7)}
    line("§7.4 one over each hour on the 7-hour clock: "
         + ", ".join(f"1/{a} = {i} ({a} * {i} = {a * i} -> {a * i % 7})" for a, i in inv.items()))
    line("§7.4 [2]G: slope m = 3 * 1 / (2 * 2) = 3/4 = 3 * 2 = 6; x = 36 - 1 - 1 = 34 = 4 * 7 + 6 -> 6; "
         "y = 6 * (1 - 6) - 2 = -32 -> -32 + 35 = 3")
    assert add(G7, G7, 7) == (6, 3)
    line("§7.4 check (6, 3): 3^2 = 9 -> 2; 6^3 + 3 = 219 = 31 * 7 + 2 -> 2")
    line("§7.4 [3]G = (1, 2) + (6, 3): slope (3 - 2) / (6 - 1) = 1/5 = 3; x = 9 - 1 - 6 = 2; "
         "y = 3 * (1 - 2) - 2 = -5 -> 2")
    assert add(G7, (6, 3), 7) == (2, 2)
    line("§7.4 [2]G + [3]G = (6, 3) + (2, 2): slope (2 - 3) / (2 - 6) = -1/-4 = 1/4 = 2; "
         "x = 4 - 6 - 2 = -4 -> 3; y = 2 * (6 - 3) - 3 = 3")
    assert add((6, 3), (2, 2), 7) == (3, 3)
    line("§7.4 G + mirror image (1, 5): the line is upright, the sum is O")

    # ---- 7.5 the walk, double-and-add, going back ---------------------
    walk, at = [], O
    for k in range(1, 14):
        at = add(at, G7, 7)
        walk.append(f"[{k}]G={show(at)}")
    line("§7.5 G's walk: " + " ".join(walk))
    acc, k = O, 0
    steps = []
    for bit in "1011":
        if k:
            acc, k = add(acc, acc, 7), 2 * k
            steps.append(f"double [{k}]G={show(acc)}")
        if bit == "1":
            acc, k = add(acc, G7, 7), k + 1
            steps.append(f"add [{k}]G={show(acc)}")
    line("§7.5 [11]G by double-and-add (1011): " + ", ".join(steps))
    score, scores = 1, [1]
    for move in ("double", "double", "add 1", "double", "add 1"):
        score = 2 * score if move == "double" else score + 1
        scores.append(score)
    line(f"§7.5 the doubling game: {scores}, five moves; adding 1 at a time from 1: {11 - 1} moves")
    line(f"§7.5 11 = 8 + 2 + 1 = {bin(11)[2:]}; the step counts in the table: 1, 2, 5, 11")
    line(f"§7.5 going back: (3, 4) is [{k_of((3, 4))}]G")
    line(f"§7.5 a 254-bit k: at most 253 doublings and 253 additions; one by one: k - 1 additions")

    # ---- 7.6 hiding numbers --------------------------------------------
    h = lambda k: mul(k % 13, G7, 7)
    line(f"§7.6 [2]G + [3]G = {show(add(h(2), h(3), 7))} = [5]G = {show(h(5))}")
    line(f"§7.6 [8]G + [9]G = {show(add(h(8), h(9), 7))}: 8 + 9 = 17 = 13 + 4, [4]G = {show(h(4))}")
    line(f"§7.6 4 * [3]G = {show(mul(4, h(3), 7))} = [12]G")
    line("§7.6 A(x) = 3x^2 + 2x + 5 hidden: [5]G, [2]G, [3]G = "
         f"{show(h(5))} {show(h(2))} {show(h(3))}")
    line(f"§7.6 at hour 4: 4 * [2]G = [8]G = {show(h(8))}; 16 * [3]G = [48]G, 48 = 3 * 13 + 9, "
         f"= [9]G = {show(h(9))}")
    line(f"§7.6 [5]G + [8]G + [9]G = [22]G, 22 = 13 + 9: {show(add(add(h(5), h(8), 7), h(9), 7))}")
    line(f"§7.6 A(4) = 3 * 16 + 2 * 4 + 5 = 48 + 8 + 5 = 61 = 4 * 13 + 9 -> 9")
    line("§7.6 as a receipt: 5 * 1 + 2 * 4 + 3 * 16 = " f"{5 * 1 + 2 * 4 + 3 * 16}")
    line(f"§7.6 Victor hides 4: [1]G, [4]G, [16]G = {show(h(1))} {show(h(4))} {show(h(16))}; "
         f"16 = 13 + 3")
    line("§7.6 Peggy: 5 * [1]G + 2 * [4]G + 3 * [3]G = [5 + 8 + 9]G = [22]G = [9]G")

    # ---- 7.7 the wall ----------------------------------------------------
    line(f"§7.7 want [6]G = {show(h(6))}; adding [2]G + [3]G gives [5]G = {show(h(5))}")
    line(f"§7.7 coordinates multiplied: (6 * 2, 3 * 2) = (12, 6) -> (5, 6); "
         f"6^2 = 36 -> 1, 5^3 + 3 = 128 -> 2: on the curve: {on((5, 6), 7)}")
    line(f"§7.7 2 * [3]G = {show(mul(2, h(3), 7))} = [6]G, but it needs the 2")

    # ---- 7.8 BN254 ---------------------------------------------------------
    line(f"§7.8 p has {P.bit_length()} bits, r has {R.bit_length()} bits; p - r = {P - R}")
    same = next(i for i, (u, v) in enumerate(zip(str(P), str(R))) if u != v)
    line(f"§7.8 p and r share their first {same} digits, {str(P)[:same]}, then p goes on "
         f"{str(P)[same:same + 3]}... and r {str(R)[same:same + 3]}...; p - r has {len(str(P - R))} digits")
    line(f"§7.8 G = (1, 2) on y^2 = x^3 + 3: {on(G, P)}; [r]G = {show(mul(R, G, P))}")
    g2 = add(G, G, P)
    line(f"§7.8 [2]G = ({g2[0]}, {g2[1]})")
    line("§7.8 the universe is about 13.8 billion = 1.4 * 10^10 years old; 7 * 10^64 has 65 digits")
    line(f"§7.8 8 * 10^26 years / 1.4 * 10^10 years = {8e26 / 1.4e10:.2g}, about 57 million billion")
    line(f"§7.8 2^127 * 2^127 = 2^254; r has {R.bit_length()} bits, so its square root is about 2^127")
    line(f"§7.8 out of step: 3 + 4 = 7 -> {(3 + 4) % 7} on the 7-hour clock, but [3]G + [4]G = "
         f"{show(add(h(3), h(4), 7))} = [7]G, not O")
    line(f"§7.8 [r - 1]G = (1, p - 2): {mul(R - 1, G, P) == (1, P - 2)}")
    for k in (5, 61):
        pt = mul(k, G, P)
        line(f"§7.8 [{k}]G = ({str(pt[0])[:8]}..., {str(pt[1])[:8]}...)")

    line(f"§7.9 a 254-bit number fits 32 bytes (256 bits); a point is 2 * 32 = 64 bytes")

    # ---- 7.10 anatomy -------------------------------------------------------
    five = mul(5, G, P)
    b = five[0].to_bytes(32, "big") + five[1].to_bytes(32, "big")
    line(f"§7.10 [5]G x = {b[:32].hex()}")
    line(f"§7.10 [5]G y = {b[32:].hex()}")
    six = mul(6, G, P)
    b6 = six[0].to_bytes(32, "big") + six[1].to_bytes(32, "big")
    diff = sum(bin(u ^ v).count("1") for u, v in zip(b, b6))
    line(f"§7.10 [5]G and [6]G differ in {diff} of 512 bits")
    line(f"§7.10 a coordinate below p < 2^254 leaves the top {256 - P.bit_length()} bits of its 32 bytes zero")
    line(f"§7.10 (x, p - y) is [r - 5]G: {mul(R - 5, G, P) == (five[0], P - five[1])}")

    # ---- 7.11 your turn -------------------------------------------------------
    line(f"§7.11 1. (4, 5) + (5, 3): slope (3 - 5) / (5 - 4) = -2 -> 5; x = 25 - 4 - 5 = 16 -> 2; "
         f"y = 5 * (4 - 2) - 5 = 5: {show(add((4, 5), (5, 3), 7))} = [{k_of(add((4, 5), (5, 3), 7))}]G")
    line(f"§7.11 2. [5]G by double-and-add (101): [2]G = {show(h(2))}, [4]G = {show(h(4))}, "
         f"[4]G + G = {show(add(h(4), G7, 7))}")
    line(f"§7.11 2. [4]G = (6, 3) + (6, 3): slope 3 * 36 / 6 = 108 / 6 -> 3 / 6 = 3 * 6 = 18 -> 4; "
         f"x = 16 - 12 = 4; y = 4 * (6 - 4) - 3 = 5")
    line(f"§7.11 2. [4]G + G = (4, 5) + (1, 2): slope (2 - 5) / (1 - 4) = -3 / -3 = 1; x = 1 - 4 - 1 = -4 -> 3; "
         f"y = 1 * (4 - 3) - 5 = -4 -> 3: {show(add((4, 5), G7, 7))}")
    for q in [(5, 4), (4, 4), (0, 3)]:
        x, y = q
        line(f"§7.11 3. {show(q)}: y^2 = {y * y} -> {y * y % 7}, x^3 + 3 = {x ** 3 + 3} -> "
             f"{(x ** 3 + 3) % 7}: on the curve: {on(q, 7)}")
    line("§7.11 4. B(x) = 4x^2 + x + 6 at hour 2: 16 + 2 + 6 = 24 -> 11 on the 13-hour clock; "
         f"[11]G = {show(h(11))}")


def vectors(d):
    def pt(bs):
        x, y = int.from_bytes(bs[:32], "big"), int.from_bytes(bs[32:64], "big")
        if x == 0 and y == 0:
            return O
        if x >= P or y >= P or not on((x, y), P):
            raise ValueError("not a point")
        return (x, y)

    def enc(q):
        return bytes(64) if q is O else q[0].to_bytes(32, "big") + q[1].to_bytes(32, "big")

    for f, n in (("bn256Add.json", 128), ("bn256ScalarMul.json", 96)):
        cases = json.load(open(f"{d}/{f}"))
        ok = 0
        for c in cases:
            b = (bytes.fromhex(c["Input"]) + bytes(n))[:n]
            if n == 128:
                out = enc(add(pt(b[:64]), pt(b[64:]), P))
            else:
                out = enc(mul(int.from_bytes(b[64:], "big"), pt(b[:64]), P))
            ok += out.hex() == c["Expected"]
        print(f"python: {f}: {ok} of {len(cases)} equal")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--vectors":
        vectors(sys.argv[2])
    else:
        main()
