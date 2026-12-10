//! BN254's pairing e(P, Q), P from G1 (chapter 7) and Q from G2: the
//! Miller loop, then the final power. It follows py_ecc's `bn128`
//! (github.com/ethereum/py_ecc, py_ecc/bn128/bn128_pairing.py, MIT) step
//! for step: the same loop number 6u + 2, the same lines, the same two
//! extra lines at the end, and the "textbook" final power
//! (p^12 - 1) / r, here split into an easy part and a hard part. Its
//! values are py_ecc's and EIP-197's. arkworks's `Bn254::pairing` is this
//! value raised to a fixed power (`to_arkworks`).
//!
//! For learning: affine points, plain multiplication on every floor, not
//! constant-time. Never for real secrets.

use super::fp::{Fp, p};
use super::fp2::Fp2;
use super::fp6::Fp6;
use super::fp12::Fp12;
use super::g2::{G2, r, slope};
use crate::curve::Point;
use std::sync::OnceLock;
use veil::bignum::Big;

/// u, the number BN254 is built from: p = 36u^4 + 36u^3 + 24u^2 + 6u + 1
/// and r = 36u^4 + 36u^3 + 18u^2 + 6u + 1.
pub const U: u64 = 4965661367192848881;

/// The Miller loop's number, 6u + 2: 65 bits.
pub fn loop_number() -> Big {
    Big::from_u64(U)
        .mul(&Big::from_u64(6))
        .add(&Big::from_u64(2))
}

/// The line through t and q (the tangent when they are the same point),
/// measured at P = (xp, yp). Moved onto the floor-3 numbers, the line's
/// value is -yp + (m·xp)·w + (yt - m·xt)·w^3: three of its six parts.
pub fn line(t: &G2, q: &G2, xp: &Fp, yp: &Fp) -> Fp12 {
    let z = Fp2::zero;
    match (slope(t, q), t) {
        (Some(m), G2::At(xt, yt)) => Fp12::new(
            Fp6::new(Fp2::new(yp.neg(), Fp::zero()), z(), z()),
            Fp6::new(m.scale(xp), yt.sub(&m.mul(xt)), z()),
        ),
        // An upright line, x = xt: its value is xp - xt·w^2.
        (None, G2::At(xt, _)) => Fp12::new(
            Fp6::new(Fp2::new(xp.clone(), Fp::zero()), xt.neg(), z()),
            Fp6::zero(),
        ),
        (_, G2::Infinity) => Fp12::one(),
    }
}

/// The Miller loop: walk Q along the bits of 6u + 2, top bit first. At
/// every bit, square f and multiply in the tangent at T, then double T;
/// at every 1 bit, also multiply in the line through T and Q, and add Q
/// to T. Chapter 8's `lines`, with Q walking and the lines measured at P.
pub fn miller_loop(p1: &Point, q: &G2) -> Fp12 {
    let (Point::At(x, y), G2::At(..)) = (p1, q) else {
        return Fp12::one(); // O in either slot: the hidden 0
    };
    let (xp, yp) = (Fp::new(x.clone()), Fp::new(y.clone()));
    let n = loop_number();
    let (mut f, mut t) = (Fp12::one(), q.clone());
    for i in (0..n.bits() - 1).rev() {
        f = f.square().mul(&line(&t, &t, &xp, &yp));
        t = t.add(&t);
        if n.bit(i) {
            f = f.mul(&line(&t, q, &xp, &yp));
            t = t.add(q);
        }
    }
    // Two more lines, through Q raised to the powers p and p^2 (py_ecc's
    // Q1 and -Q2): the box in section 9.5 says why.
    let q1 = q.frobenius();
    let q2 = q1.frobenius().neg();
    f = f.mul(&line(&t, &q1, &xp, &yp));
    t = t.add(&q1);
    f.mul(&line(&t, &q2, &xp, &yp))
}

/// (p^4 - p^2 + 1) / r, the hard part's power (761 bits), worked out
/// once. r divides p^4 - p^2 + 1 exactly.
pub fn hard_power() -> &'static Big {
    static H: OnceLock<Big> = OnceLock::new();
    H.get_or_init(|| {
        let p2 = p().mul(p());
        let top = p2.mul(&p2).sub(&p2).expect("p^4 > p^2");
        let top = top.add(&Big::from_u64(1));
        let (q, rest) = top.divrem(r()).expect("r is not 0");
        assert!(rest.is_zero(), "r divides p^4 - p^2 + 1");
        q
    })
}

/// The final power, f^((p^12 - 1) / r), in two parts. The easy part,
/// (p^6 - 1)·(p^2 + 1), costs one "one over" and a few cheap powers of
/// p; the hard part, (p^4 - p^2 + 1) / r, is chapter 3's
/// square-and-multiply on a 761-bit number.
pub fn final_power(f: &Fp12) -> Fp12 {
    // easy, step 1: f^(p^6 - 1) = f^(p^6) / f, and f^(p^6) is conj(f)
    let f1 = f.conj().mul(&f.inv().expect("f is not 0"));
    // easy, step 2: f1^(p^2 + 1) = f1^(p^2) · f1
    let f2 = f1.frobenius().frobenius().mul(&f1);
    // hard: f2^((p^4 - p^2 + 1) / r)
    f2.pow(hard_power())
}

/// e(P, Q): the Miller loop, then the final power.
pub fn pairing(p1: &Point, q: &G2) -> Fp12 {
    final_power(&miller_loop(p1, q))
}

/// EIP-197's check: is e(P1, Q1) · e(P2, Q2) · ... equal to 1? The
/// Miller loops are multiplied together and share one final power.
pub fn pairing_check(pairs: &[(Point, G2)]) -> bool {
    let mut f = Fp12::one();
    for (p1, q) in pairs {
        f = f.mul(&miller_loop(p1, q));
    }
    final_power(&f).is_one()
}

/// arkworks's convention: its `Bn254::pairing(P, Q)` is mum's e(P, Q)
/// raised to the power 2u·(6u^2 + 3u + 1) = 12u^3 + 6u^2 + 2u
/// (research/facts.md, section 3). Both are pairings.
pub fn arkworks_power() -> Big {
    let u = Big::from_u64(U);
    let inner = u.mul(&u).mul(&Big::from_u64(6));
    let inner = inner.add(&u.mul(&Big::from_u64(3))).add(&Big::from_u64(1));
    u.mul(&Big::from_u64(2)).mul(&inner)
}

/// mum's value written in arkworks's convention.
pub fn to_arkworks(e: &Fp12) -> Fp12 {
    e.pow(&arkworks_power())
}

/// research/facts.md, section 3: py_ecc's e(G1, G2) in its flat basis,
/// coefficients of w^0 to w^11 with w^12 = 18·w^6 - 82.
pub const PY_ECC: [&str; 12] = [
    "18443897754565973717256850119554731228214108935025491924036055734000366132575",
    "10734401203193558706037776473742910696504851986739882094082017010340198538454",
    "5985796159921227033560968606339653189163760772067273492369082490994528765680",
    "4093294155816392700623820137842432921872230622290337094591654151434545306688",
    "642121370160833232766181493494955044074321385528883791668868426879070103434",
    "4527449849947601357037044178952942489926487071653896435602814872334098625391",
    "3758435817766288188804561253838670030762970764366672594784247447067868088068",
    "18059168546148152671857026372711724379319778306792011146784665080987064164612",
    "14656606573936501743457633041048024656612227301473084805627390748872617280984",
    "17918828665069491344039743589118342552553375221610735811112289083834142789347",
    "19455424343576886430889849773367397946457449073528455097210946839000147698372",
    "7484542354754424633621663080190936924481536615300815203692506276894207018007",
];

/// The same value in the floors: the part at w^k (k = 0 to 5) is
/// (c_k + 9·c_(k+6)) + c_(k+6)·i (research/facts.md, section 3).
pub fn from_flat(c: &[Fp; 12]) -> Fp12 {
    let nine = Fp::from_u64(9);
    let at =
        |k: usize| Fp2::new(c[k].add(&nine.mul(&c[k + 6])), c[k + 6].clone());
    Fp12::new(Fp6::new(at(0), at(2), at(4)), Fp6::new(at(1), at(3), at(5)))
}

/// research/facts.md, section 3: arkworks 0.6's Bn254::pairing(G1, G2),
/// c0.c0 to c1.c2, plain part then i part.
pub const ARKWORKS: [&str; 12] = [
    "17264119758069723980713015158403419364912226240334615592005620718956030922389",
    "1300711225518851207585954685848229181392358478699795190245709208408267917898",
    "8894217292938489450175280157304813535227569267786222825147475294561798790624",
    "1829859855596098509359522796979920150769875799037311140071969971193843357227",
    "4968700049505451466697923764727215585075098085662966862137174841375779106779",
    "12814315002058128940449527172080950701976819591738376253772993495204862218736",
    "4233474252585134102088637248223601499779641130562251948384759786370563844606",
    "9420544134055737381096389798327244442442230840902787283326002357297404128074",
    "13457906610892676317612909831857663099224588803620954529514857102808143524905",
    "5122435115068592725432309312491733755581898052459744089947319066829791570839",
    "8891987925005301465158626530377582234132838601606565363865129986128301774627",
    "440796048150724096437130979851431985500142692666486515369083499585648077975",
];
