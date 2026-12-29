// SPDX-License-Identifier: MIT OR Apache-2.0
//! Chance for the order of songs. It is not for secrets.

/// Numbers that look like chance, always the same for the same start (`SplitMix64`).
#[derive(Clone, Debug)]
pub struct Chance(u64);

impl Chance {
    /// Begin with a number that the caller took from somewhere unpredictable.
    #[must_use]
    pub fn new(start: u64) -> Self {
        Self(start)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// A number below `end`, or 0 when `end` is 0.
    ///
    /// It scales instead of taking a remainder. For a million songs one is then favoured
    /// over another by less than one in ten million million.
    pub fn below(&mut self, end: usize) -> usize {
        ((u128::from(self.next()) * end as u128) >> 64) as usize
    }

    /// Put the list into an order by chance, each order as likely as the next.
    pub fn mix<T>(&mut self, list: &mut [T]) {
        for last in (1..list.len()).rev() {
            list.swap(last, self.below(last + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_are_those_of_splitmix64() {
        // The first numbers of the published reference program for the start 1234567.
        let mut chance = Chance::new(1_234_567);
        assert_eq!(chance.next(), 6_457_827_717_110_365_317);
        assert_eq!(chance.next(), 3_203_168_211_198_807_973);
    }

    #[test]
    fn every_order_is_about_as_likely() {
        let (mut chance, mut seen) = (Chance::new(7), std::collections::HashMap::new());
        for _ in 0..60_000 {
            let mut list = [0, 1, 2, 3];
            chance.mix(&mut list);
            *seen.entry(list).or_insert(0) += 1;
        }
        assert_eq!(seen.len(), 24);
        // 2500 are expected. 250 more or fewer is five times the usual spread.
        assert!(seen.values().all(|&count| (2250..2750).contains(&count)));
    }

    #[test]
    fn nothing_is_below_nothing() {
        assert_eq!(Chance::new(1).below(0), 0);
        Chance::new(1).mix::<u8>(&mut []);
    }
}
