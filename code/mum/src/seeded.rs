//! Seeded random numbers: they look random, but the same seed gives the
//! same numbers every time. Good for a game you want to replay, useless
//! for a secret: anyone who knows the seed knows every number.

/// SplitMix64: Vigna's public-domain splitmix64.c, a fixed-increment
/// version of SplittableRandom (Steele, Lea and Flood, OOPSLA 2014).
pub struct Seeded {
    state: u64,
}

impl Seeded {
    pub fn new(seed: u64) -> Seeded {
        Seeded { state: seed }
    }

    /// The next 64 random-looking bits: step a counter by a fixed odd
    /// number, then scramble it with shifts, XORs and multiplications.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A fair coin: the top bit.
    pub fn coin(&mut self) -> bool {
        self.next_u64() >> 63 == 1
    }

    /// A number from 0 to n - 1. The remainder is uneven by at most
    /// n / 2^64, far below anything this book measures.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// Shuffle a slice so that every order is equally likely
    /// (Fisher and Yates: pick the last item, then the one before, ...).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_from_seed_zero() {
        // The first three outputs of splitmix64.c started from state 0.
        let mut r = Seeded::new(0);
        assert_eq!(r.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(r.next_u64(), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(r.next_u64(), 0x06c4_5d18_8009_454f);
    }

    #[test]
    fn same_seed_same_numbers() {
        let (mut a, mut b) = (Seeded::new(20261210), Seeded::new(20261210));
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn coin_is_fair_enough() {
        let mut r = Seeded::new(1);
        let heads = (0..100_000).filter(|_| r.coin()).count();
        assert!((49_000..51_000).contains(&heads), "heads {heads}");
    }

    #[test]
    fn shuffle_keeps_the_cards() {
        let mut r = Seeded::new(7);
        let mut v: Vec<u8> = (1..=9).collect();
        r.shuffle(&mut v);
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, (1..=9).collect::<Vec<u8>>());
    }
}
