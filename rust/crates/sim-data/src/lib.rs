use serde::{Deserialize, Serialize};

/// Definition of a test scenario for headless simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioConfig {
    pub name: String,
    pub initial_settlements: u32,
    pub agents_per_settlement: u32,
    pub rng_seed: u64,
}

impl ScenarioConfig {
    /// The canonical single-settlement test scenario.
    pub fn single_settlement() -> Self {
        Self {
            name: "single_settlement".into(),
            initial_settlements: 1,
            agents_per_settlement: 10,
            rng_seed: 42,
        }
    }

    /// Multi-settlement scenario for stress testing.
    pub fn multi_settlement() -> Self {
        Self {
            name: "multi_settlement".into(),
            initial_settlements: 3,
            agents_per_settlement: 8,
            rng_seed: 123,
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name {
            "single_settlement" => Self::single_settlement(),
            "multi_settlement" => Self::multi_settlement(),
            _ => Self::single_settlement(),
        }
    }
}
