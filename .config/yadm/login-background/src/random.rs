//! Small random number generator: the look needs no quality, and the standard library has none.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::ops::Range;

pub struct Random {
    state: u64,
}

impl Random {
    /// The standard library seeds its hash maps from the system: the same seed serves here.
    pub fn from_system() -> Self {
        Self::from_seed(RandomState::new().build_hasher().finish())
    }

    pub fn from_seed(seed: u64) -> Self {
        // The generator stays at zero forever if it starts there
        Self { state: seed.max(1) }
    }

    /// Xorshift.
    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    /// A number from 0 to 1, without 1.
    pub fn unit(&mut self) -> f32 {
        // An f32 holds 24 bits exactly
        (self.next() >> 40) as f32 / (1_u32 << 24) as f32
    }

    pub fn between(&mut self, range: Range<f32>) -> f32 {
        range.start + self.unit() * (range.end - range.start)
    }

    /// A place in a list of this length.
    pub fn index(&mut self, length: usize) -> usize {
        (self.unit() * length as f32) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_in_range_and_cover_it() {
        let mut random = Random::from_seed(7);
        let numbers: Vec<f32> = (0..10_000).map(|_| random.between(2.0..4.0)).collect();

        assert!(numbers.iter().all(|number| (2.0..4.0).contains(number)));
        assert!(numbers.iter().any(|&number| number < 2.1));
        assert!(numbers.iter().any(|&number| number > 3.9));
    }
}
