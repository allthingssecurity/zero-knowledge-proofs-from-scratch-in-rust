//! Chapter 12: KZG, checked by arkworks's own KZG (ark-poly-commit's
//! `kzg10`). mum reads the Hermez 2^8 file with chapter 11's reader; the
//! powers cross to arkworks as decimal numbers, and so do the curves, the
//! hour and the values. arkworks commits, opens and checks with its own
//! code, and the points must be mum's, byte for byte.
use ark_bn254::{Bn254, Fq, Fq2, Fr, G1Affine, G2Affine};
use ark_ec::AffineRepr;
use ark_ec::pairing::Pairing;
use ark_poly::DenseUVPolynomial;
use ark_poly::univariate::DensePolynomial;
use ark_poly_commit::kzg10::{Commitment, KZG10, Powers, Proof, VerifierKey};
use mum::bn254::fp::Fp;
use mum::bn254::g2::G2;
use mum::curve::Point;
use mum::kzg::{self, Opening, Setup};
use mum::poly::{Poly, random_hour};
use mum::ptau;
use mum::seeded::Seeded;
use std::borrow::Cow;
use std::str::FromStr;
use veil::bignum::Big;

type Kzg = KZG10<Bn254, DensePolynomial<Fr>>;

fn fq(n: &Fp) -> Fq {
    Fq::from_str(&n.to_dec()).expect("a number below p")
}

fn fr(n: &Big) -> Fr {
    Fr::from_str(&n.to_dec()).expect("a number below r")
}

fn g1(p: &Point) -> G1Affine {
    match p {
        Point::Infinity => G1Affine::identity(),
        Point::At(x, y) => {
            G1Affine::new(fq(&Fp(x.clone())), fq(&Fp(y.clone())))
        }
    }
}

fn g2(q: &G2) -> G2Affine {
    match q {
        G2::Infinity => G2Affine::identity(),
        G2::At(x, y) => G2Affine::new(
            Fq2::new(fq(&x.a), fq(&x.b)),
            Fq2::new(fq(&y.a), fq(&y.b)),
        ),
    }
}

/// The Hermez 2^8 file, which `sh lab/setup.sh` fetches and hash-checks.
fn hermez() -> Setup {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../lab/ptau/powersOfTau28_hez_final_08.ptau"
    );
    let b = std::fs::read(path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `sh lab/setup.sh`)"));
    Setup::from_ptau(&ptau::read(&b).expect("a ptau file")).expect("powers")
}

/// The same setup, as arkworks's own types.
fn ark(s: &Setup) -> (Powers<'static, Bn254>, VerifierKey<Bn254>) {
    let gs: Vec<G1Affine> = s.g1.iter().map(g1).collect();
    let (h, beta_h) = (g2(&s.g2), g2(&s.s2));
    let vk = VerifierKey {
        g: gs[0],
        gamma_g: gs[0],
        h,
        beta_h,
        prepared_h: <Bn254 as Pairing>::G2Prepared::from(h),
        prepared_beta_h: <Bn254 as Pairing>::G2Prepared::from(beta_h),
    };
    let powers = Powers {
        powers_of_g: Cow::Owned(gs.clone()),
        powers_of_gamma_g: Cow::Owned(vec![gs[0]]),
    };
    (powers, vk)
}

fn ark_poly(f: &Poly) -> DensePolynomial<Fr> {
    DensePolynomial::from_coefficients_vec(f.0.iter().map(fr).collect())
}

fn seeded(degree: usize, rng: &mut Seeded) -> Poly {
    let k = kzg::clock();
    Poly::new((0..=degree).map(|_| random_hour(&k, rng)).collect())
}

#[test]
fn arkworks_agrees_on_commit_open_check() {
    let s = hermez();
    let (powers, vk) = ark(&s);
    let k = kzg::clock();
    let mut rng = Seeded::new(20261210);
    let f = seeded(255, &mut rng);
    let z = random_hour(&k, &mut rng);
    // mum
    let c = kzg::commit(&s, &f).unwrap();
    let o = kzg::open(&s, &f, &z).unwrap();
    assert!(kzg::verify(&s, &c, &z, &o));
    // arkworks, from the same numbers
    let (ac, rand) = Kzg::commit(&powers, &ark_poly(&f), None, None).unwrap();
    assert_eq!(ac.0, g1(&c), "the commitment");
    let ap = Kzg::open(&powers, &ark_poly(&f), fr(&z), &rand).unwrap();
    assert_eq!(ap.w, g1(&o.w), "the receipt");
    // arkworks's check on mum's opening, and on a wrong value
    let mine = Proof {
        w: g1(&o.w),
        random_v: None,
    };
    let comm = Commitment(g1(&c));
    assert!(Kzg::check(&vk, &comm, fr(&z), fr(&o.y), &mine).unwrap());
    let y1 = k.add(&o.y, &Big::from_u64(1));
    assert!(!Kzg::check(&vk, &comm, fr(&z), fr(&y1), &mine).unwrap());
    // and mum refuses the same wrong value
    let lie = Opening {
        y: y1,
        w: o.w.clone(),
    };
    assert!(!kzg::verify(&s, &c, &z, &lie));
}

#[test]
fn arkworks_agrees_on_one_receipt_for_three_curves() {
    let s = hermez();
    let (powers, vk) = ark(&s);
    let k = kzg::clock();
    let mut rng = Seeded::new(12);
    let fs: Vec<Poly> = (0..3).map(|_| seeded(100, &mut rng)).collect();
    let z = random_hour(&k, &mut rng);
    let v = random_hour(&k, &mut rng);
    let cs: Vec<Point> =
        fs.iter().map(|f| kzg::commit(&s, f).unwrap()).collect();
    let (ys, w) = kzg::batch_open(&s, &fs, &z, &v).unwrap();
    assert!(kzg::batch_verify(&s, &cs, &z, &ys, &v, &w));
    // arkworks: the mixed curve f0 + v·f1 + v^2·f2, committed and opened
    let mixed = kzg::mix(&k, &fs, &v);
    let (ac, rand) =
        Kzg::commit(&powers, &ark_poly(&mixed), None, None).unwrap();
    let ws = kzg::weights(&k, &v, 3);
    let mut sum = G1Affine::identity().into_group();
    for (c, wi) in cs.iter().zip(&ws) {
        sum += g1(c).into_group() * fr(wi);
    }
    assert_eq!(
        ac.0.into_group(),
        sum,
        "mixing the seals is sealing the mix"
    );
    let ap = Kzg::open(&powers, &ark_poly(&mixed), fr(&z), &rand).unwrap();
    assert_eq!(ap.w, g1(&w), "one receipt");
    let mut y = Big::zero();
    for (yi, wi) in ys.iter().zip(&ws) {
        y = k.add(&y, &k.mul(yi, wi));
    }
    assert!(Kzg::check(&vk, &ac, fr(&z), fr(&y), &ap).unwrap());
}
