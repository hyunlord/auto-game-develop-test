use sim_core::{Agent, Population, Settlement};
use sim_test::run_headless;
use std::collections::HashSet;

#[test]
fn population_always_non_negative() {
    let world = run_headless(50);
    for (_entity, (_settlement, pop)) in world.query::<(&Settlement, &Population)>().iter() {
        // Population fields are u32 so can't be negative,
        // but verify count is consistent
        assert!(
            pop.count <= 1000,
            "Population {} is unreasonably large",
            pop.count
        );
    }
}

#[test]
fn agent_stress_in_valid_range() {
    let world = run_headless(50);
    for (_entity, agent) in world.query::<&Agent>().iter() {
        assert!(
            (0.0..=1.0).contains(&agent.stress),
            "Agent '{}' has stress {} outside [0.0, 1.0]",
            agent.name,
            agent.stress
        );
    }
}

#[test]
fn no_duplicate_entity_ids() {
    let world = run_headless(50);
    let mut seen_ids: HashSet<u64> = HashSet::new();

    // Check settlement entities
    for (entity, _settlement) in world.query::<&Settlement>().iter() {
        let id = entity.to_bits().get();
        assert!(
            seen_ids.insert(id),
            "Duplicate entity ID found for settlement: {}",
            id
        );
    }

    // Check agent entities
    for (entity, _agent) in world.query::<&Agent>().iter() {
        let id = entity.to_bits().get();
        assert!(
            seen_ids.insert(id),
            "Duplicate entity ID found for agent: {}",
            id
        );
    }
}
