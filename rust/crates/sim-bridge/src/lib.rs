//! sim-bridge: FFI bridge between Rust simulation and Godot (GDScript).
//!
//! In Phase 1, this is a stub. The actual gdext/GDNative integration
//! will be added in Phase 2. This crate exists to maintain workspace
//! structure parity with the production project.

use sim_core::{Population, Settlement};
use sim_engine::SimEngine;
use serde_json::Value;
use std::collections::BTreeMap;

/// Build a JSON-compatible world summary from the engine state.
pub fn get_world_summary(engine: &SimEngine) -> BTreeMap<String, Value> {
    let mut summary = BTreeMap::new();

    let mut total_pop: u32 = 0;
    let mut settlement_count: u32 = 0;

    for (_entity, (_settlement, pop)) in engine.world.query::<(&Settlement, &Population)>().iter()
    {
        settlement_count += 1;
        total_pop += pop.count;
    }

    summary.insert("pop".into(), Value::Number(total_pop.into()));
    summary.insert(
        "settlements".into(),
        Value::Number(settlement_count.into()),
    );
    summary.insert("tick".into(), Value::Number(engine.current_tick().into()));

    summary
}

/// Build settlement summaries as a list of JSON-compatible maps.
pub fn get_settlement_summaries(
    engine: &SimEngine,
) -> Vec<BTreeMap<String, Value>> {
    let mut result = Vec::new();

    for (entity, (settlement, pop)) in
        engine.world.query::<(&Settlement, &Population)>().iter()
    {
        let mut entry = BTreeMap::new();
        entry.insert(
            "entity_id".into(),
            Value::Number(entity.to_bits().get().into()),
        );
        entry.insert("name".into(), Value::String(settlement.name.clone()));
        entry.insert("pop".into(), Value::Number(pop.count.into()));
        entry.insert("male".into(), Value::Number(pop.male.into()));
        entry.insert("female".into(), Value::Number(pop.female.into()));
        entry.insert(
            "founded_tick".into(),
            Value::Number(settlement.founded_tick.into()),
        );
        result.push(entry);
    }

    result
}
