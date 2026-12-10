//! Chapter 15: Baby Jubjub, a curve whose two numbers live on BN254's
//! r-hour clock, the clock every circuit wire counts on. A point added to
//! another costs a few circuit rows, so a signature on this curve can be
//! checked inside a proof. Parameters from ERC-2494 (Barry WhiteHat, Marta
//! Bellés, Jordi Baylina, 2020):
//!
//!   a·x^2 + y^2 = 1 + d·x^2·y^2,  a = 168700,  d = 168696,  on r's clock
//!
//! The curve has 8·l points; B8 = 8·G walks through l of them before it is
//! back at the starting point (0, 1), which plays the part of chapter 7's O.
//! One addition formula serves every pair of points, a point added to
//! itself and the starting point included (Bernstein, Birkner, Joye, Lange
//! and Peters, "Twisted Edwards Curves", AFRICACRYPT 2008): a is a square
//! on r's clock and d is not, which is what makes the formula complete.
//!
//! For learning: one division per coordinate, not constant-time.

use crate::circuit::clock254;
use crate::clock::Clock;
use std::sync::OnceLock;
use veil::bignum::Big;

pub const A: u64 = 168700;
pub const D: u64 = 168696;

/// l: how many steps B8's walk takes (a 251-bit prime, ERC-2494).
pub const L: &str = "27360303589799094027808007181571593860768139721585672\
                     59200215660948447373041";

/// G, ERC-2494's generator: 8·l steps before it is back at (0, 1).
const GX: &str = "9952034415821957495782911797873844365055464302783058267\
                  13579947235728471134";
const GY: &str = "5472060717959818805561601436314318772137091100104008585\
                  924551046643952123905";

/// A point: two hours of r's clock. (0, 1) is the starting point, the
/// point that changes nothing when added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pt {
    pub x: Big,
    pub y: Big,
}

impl Pt {
    pub fn zero() -> Pt {
        Pt {
            x: Big::zero(),
            y: Big::from_u64(1),
        }
    }
}

pub fn clock() -> Clock {
    clock254()
}

pub fn l() -> &'static Big {
    static V: OnceLock<Big> = OnceLock::new();
    V.get_or_init(|| Big::parse(L).expect("l is decimal"))
}

/// The generator G of ERC-2494.
pub fn g() -> Pt {
    Pt {
        x: Big::parse(GX).expect("decimal"),
        y: Big::parse(GY).expect("decimal"),
    }
}

/// B8 = 8·G, the point signatures use: its walk has l steps.
pub fn b8() -> &'static Pt {
    static V: OnceLock<Pt> = OnceLock::new();
    V.get_or_init(|| mul(&Big::from_u64(8), &g()))
}

/// Is (x, y) on the curve: a·x^2 + y^2 = 1 + d·x^2·y^2?
pub fn on_curve(p: &Pt) -> bool {
    let k = clock();
    if p.x >= k.n || p.y >= k.n {
        return false;
    }
    let (x2, y2) = (k.mul(&p.x, &p.x), k.mul(&p.y, &p.y));
    let left = k.add(&k.mul(&Big::from_u64(A), &x2), &y2);
    let dxy = k.mul(&Big::from_u64(D), &k.mul(&x2, &y2));
    left == k.add(&Big::from_u64(1), &dxy)
}

/// P + Q, one formula for every pair:
///   x3 = (x1·y2 + y1·x2) / (1 + d·x1·x2·y1·y2)
///   y3 = (y1·y2 - a·x1·x2) / (1 - d·x1·x2·y1·y2)
pub fn add(p: &Pt, q: &Pt) -> Pt {
    let k = clock();
    let one = Big::from_u64(1);
    let t = k.mul(&k.mul(&p.x, &q.x), &k.mul(&p.y, &q.y));
    let dt = k.mul(&Big::from_u64(D), &t);
    let top_x = k.add(&k.mul(&p.x, &q.y), &k.mul(&p.y, &q.x));
    let ax = k.mul(&Big::from_u64(A), &k.mul(&p.x, &q.x));
    let top_y = k.sub(&k.mul(&p.y, &q.y), &ax);
    Pt {
        x: k.div(&top_x, &k.add(&one, &dt)).expect("d is not a square"),
        y: k.div(&top_y, &k.sub(&one, &dt)).expect("d is not a square"),
    }
}

/// [n]P by double-and-add, chapter 7's walk: from the top bit down,
/// double at every bit and add P at every 1.
pub fn mul(n: &Big, p: &Pt) -> Pt {
    let mut acc = Pt::zero();
    for i in (0..n.bits()).rev() {
        acc = add(&acc, &acc);
        if n.bit(i) {
            acc = add(&acc, p);
        }
    }
    acc
}

/// 2^i·B8 for i = 0, 1, ..., 252: the fixed points a circuit adds when
/// bit i of S is 1, made once.
pub fn b8_doublings() -> &'static [Pt] {
    static V: OnceLock<Vec<Pt>> = OnceLock::new();
    V.get_or_init(|| {
        let mut out = vec![b8().clone()];
        for _ in 1..253 {
            let last = out.last().expect("one point at least");
            out.push(add(last, last));
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: &str, y: &str) -> Pt {
        Pt {
            x: Big::parse(x).unwrap(),
            y: Big::parse(y).unwrap(),
        }
    }

    #[test]
    fn erc2494_points() {
        // ERC-2494: Base8 = 8·G, and l·Base8 is the starting point
        let b = b8();
        assert_eq!(
            b,
            &p(
                "5299619240641551281634865583518297030282874472190772894086\
                 521144482721001553",
                "1695015079846065771795862556782183455030166316162470778722\
                 2815936182638968203"
            )
        );
        assert!(on_curve(&g()) && on_curve(b));
        assert_eq!(mul(l(), b), Pt::zero());
        assert_eq!(add(&Pt::zero(), b), *b);
    }

    #[test]
    fn erc2494_addition_and_doubling() {
        // ERC-2494, test 1 (addition) and test 2 (doubling)
        let p1 = p(
            "17777552123799933955779906779655732241715742912184938656739573\
             121738514868268",
            "2626589144620713026669568689430873010625803728049924121243784\
             502389097019475",
        );
        let p2 = p(
            "16540640123574156134436876038791482806971768689494387082833631\
             921987005038935",
            "20819045374670962167435360035096875258406992893633759881276124\
             905556507972311",
        );
        let sum = add(&p1, &p2);
        assert_eq!(
            sum,
            p(
                "7916061937171219682591368294088513039687205273691143098332\
                 585753343424131937",
                "1403524026668779960166109586464920977179094843404694720183\
                 3777492504781204499"
            )
        );
        let dbl = add(&p1, &p1);
        assert_eq!(
            dbl,
            p(
                "6890855772600357754907169075114257697580319025794532037257\
                 385534741338397365",
                "4338620300185947561074059802482547481416142213883829469920\
                 100239455078257889"
            )
        );
        // circomlibjs test/babyjub.js: 3·P1 and k·P1
        assert_eq!(
            mul(&Big::from_u64(3), &p1),
            p(
                "1937246177551334369159008653403774190653379947364804001227\
                 8229434133483800898",
                "9458658722007214007257525444427903161243386465067105737478\
                 306991484593958249"
            )
        );
        let k = Big::parse(
            "14035240266687799601661095864649209771790948434046947201833777\
             492504781204499",
        )
        .unwrap();
        assert_eq!(
            mul(&k, &p1),
            p(
                "1707035797443172140348131391271683449766230730851965906091\
                 0483826664480189605",
                "4014745322800118607127020275658861516666525056516280575712\
                 425373174125159339"
            )
        );
    }
}
