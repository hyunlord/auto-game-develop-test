use crate::ChronicleEvent;
use serde::{Deserialize, Serialize};

/// Global simulation resources shared across systems.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimResources {
    pub tick: u32,
    pub rng_seed: u64,
}

impl SimResources {
    pub fn new(seed: u64) -> Self {
        Self { tick: 0, rng_seed: seed }
    }

    /// Simple deterministic pseudo-random, good enough for test scenarios.
    pub fn next_random(&mut self) -> u64 {
        // xorshift64
        self.rng_seed ^= self.rng_seed << 13;
        self.rng_seed ^= self.rng_seed >> 7;
        self.rng_seed ^= self.rng_seed << 17;
        self.rng_seed
    }

    /// Random f32 in [0.0, 1.0).
    pub fn random_f32(&mut self) -> f32 {
        (self.next_random() % 10000) as f32 / 10000.0
    }
}

impl Default for SimResources {
    fn default() -> Self {
        Self::new(42)
    }
}

/// Accumulated chronicle events across all ticks.
#[derive(Debug, Clone, Default)]
pub struct Chronicle {
    pub events: Vec<ChronicleEvent>,
}

impl Chronicle {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn record(&mut self, event: ChronicleEvent) {
        self.events.push(event);
    }
}
