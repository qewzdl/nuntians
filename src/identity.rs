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
