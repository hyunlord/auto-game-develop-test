//! Test harness and utilities for headless simulation testing.
//!
//! This crate provides `TestHarness` which wraps `SimEngine` for test use,
//! plus helper functions for building summaries suitable for snapshot testing.

use hecs::World;
use serde::{Deserialize, Serialize};
use sim_core::{Agent, Population, Settlement};
use sim_engine::SimEngine;
use std::collections::BTreeMap;

/// Test harness wrapping SimEngine for headless testing.
pub struct TestHarness {
    engine: SimEngine,
}

impl TestHarness {
    /// Create a new test harness with the default seed.
    pub fn new() -> Self {
        Self {
            engine: SimEngine::new_headless(),
        }
    }

    /// Create a test harness with a specific seed.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            engine: SimEngine::new_with_seed(seed),
        }
    }

    /// Set up the single_settlement scenario.
    pub fn setup_single_settlement(&mut self) {
        self.engine.initialize_test_scenario("single_settlement");
    }

    /// Set up a named scenario.
    pub fn setup_scenario(&mut self, name: &str) {
        self.engine.initialize_test_scenario(name);
    }

    /// Run N ticks.
    pub fn tick_n(&mut self, n: u32) {
        for _ in 0..n {
            self.engine.tick();
        }
    }

    /// Run a single tick.
    pub fn tick(&mut self) {
        self.engine.tick();
    }

    /// Get a reference to the underlying engine.
    pub fn engine(&self) -> &SimEngine {
        &self.engine
    }

    /// Consume the harness and return the world.
    pub fn into_world(self) -> World {
        self.engine.into_world()
    }

    /// Get current tick.
    pub fn current_tick(&self) -> u32 {
        self.engine.current_tick()
    }

    /// Get all chronicle events.
    pub fn chronicle_events(&self) -> &[sim_core::ChronicleEvent] {
        &self.engine.chronicle().events
    }
}

impl Default for TestHarness {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience: create harness, set up single_settlement, run N ticks, return world.
pub fn run_headless(ticks: u32) -> World {
    let mut harness = TestHarness::new();
    harness.setup_single_settlement();
    harness.tick_n(ticks);
    harness.into_world()
}

/// Convenience: create harness, set up single_settlement, run N ticks, return harness.
pub fn run_headless_harness(ticks: u32) -> TestHarness {
    let mut harness = TestHarness::new();
    harness.setup_single_settlement();
    harness.tick_n(ticks);
    harness
}

// ── Summary builders for snapshot tests ────────────────────────────

/// A serializable world summary for snapshot testing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSummary {
    pub tick: u32,
    pub total_population: u32,
    pub settlement_count: u32,
    pub agent_count: u32,
    pub event_count: usize,
}

/// A serializable settlement summary for snapshot testing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementSummary {
    pub entity_id: u64,
    pub name: String,
    pub pop: u32,
    pub male: u32,
    pub female: u32,
    pub founded_tick: u32,
}

/// Build a world summary from a TestHarness (needs access to chronicle).
pub fn build_world_summary(harness: &TestHarness) -> BTreeMap<String, serde_json::Value> {
    use serde_json::Value;

    let mut summary = BTreeMap::new();
    let world = &harness.engine().world;

    let mut total_pop: u32 = 0;
    let mut settlement_count: u32 = 0;

    for (_entity, (_settlement, pop)) in world.query::<(&Settlement, &Population)>().iter() {
        settlement_count += 1;
        total_pop += pop.count;
    }

    let agent_count = world.query::<&Agent>().iter().count();
    let event_count = harness.chronicle_events().len();

    summary.insert("tick".into(), Value::Number(harness.current_tick().into()));
    summary.insert("total_population".into(), Value::Number(total_pop.into()));
    summary.insert("settlement_count".into(), Value::Number(settlement_count.into()));
    summary.insert("agent_count".into(), Value::Number((agent_count as u64).into()));
    summary.insert("event_count".into(), Value::Number(event_count.into()));

    summary
}

/// Build settlement summaries from a world reference.
pub fn build_settlement_summaries(world: &World) -> Vec<SettlementSummary> {
    let mut result: Vec<SettlementSummary> = world
        .query::<(&Settlement, &Population)>()
        .iter()
        .map(|(entity, (settlement, pop))| SettlementSummary {
            entity_id: entity.to_bits().get(),
            name: settlement.name.clone(),
            pop: pop.count,
            male: pop.male,
            female: pop.female,
            founded_tick: settlement.founded_tick,
        })
        .collect();

    // Sort by name for deterministic ordering
    result.sort_by(|a, b| a.name.cmp(&b.name));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harness_creates_successfully() {
        let harness = TestHarness::new();
        assert_eq!(harness.current_tick(), 0);
    }

    #[test]
    fn harness_runs_scenario() {
        let mut harness = TestHarness::new();
        harness.setup_single_settlement();
        harness.tick_n(5);
        assert_eq!(harness.current_tick(), 5);
    }

    #[test]
    fn run_headless_convenience() {
        let world = run_headless(10);
        let count = world.query::<&Settlement>().iter().count();
        assert_eq!(count, 1);
    }
}
