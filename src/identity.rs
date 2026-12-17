use std::sync::atomic::{AtomicU64, Ordering};

pub struct IdGenerator(AtomicU64);

impl Default for IdGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl IdGenerator {
    pub const fn new() -> Self {
        Self(AtomicU64::new(1))
    }

    pub fn generate_id(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_id_starts_at_one() {
        let generator = IdGenerator::new();

        assert_eq!(generator.generate_id(), 1);
    }

    #[test]
    fn ids_increment_sequentially() {
        let generator = IdGenerator::new();

        for id in 1..=4 {
            assert_eq!(generator.generate_id(), id);
        }
    }

    #[test]
    fn generators_have_independent_counters() {
        let generator1 = IdGenerator::new();
        let generator2 = IdGenerator::new();

        assert_eq!(generator1.generate_id(), 1);
        assert_eq!(generator1.generate_id(), 2);
        assert_eq!(generator2.generate_id(), 1);
        assert_eq!(generator1.generate_id(), 3);
        assert_eq!(generator2.generate_id(), 2);
    }
}
