use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A settlement where agents live.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settlement {
    pub name: String,
    pub founded_tick: u32,
}

/// Demographic data for a settlement, updated each tick by `population_system`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Population {
    pub count: u32,
    pub male: u32,
    pub female: u32,
    /// Age group → count. Keys: "child" (0-14), "adult" (15-59), "elder" (60+).
    pub age_distribution: BTreeMap<String, u32>,
}

impl Population {
    pub fn empty() -> Self {
        let mut age_distribution = BTreeMap::new();
        age_distribution.insert("child".into(), 0);
        age_distribution.insert("adult".into(), 0);
        age_distribution.insert("elder".into(), 0);
        Self {
            count: 0,
            male: 0,
            female: 0,
            age_distribution,
        }
    }
}

/// Gender of an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

/// An individual person in the simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub name: String,
    pub age: f32,
    pub gender: Gender,
    pub stress: f32,
    /// The entity ID of the settlement this agent belongs to (stored as raw bits).
    pub settlement_id: Option<u64>,
}

/// A band of agents that travel or work together.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Band {
    pub name: String,
    pub member_count: u32,
}
