use hecs::World;
use sim_core::{Agent, EventQueue, Gender, Population, Settlement, SimResources};

/// Recalculates Population demographics for each settlement by counting its agents.
pub fn population_system(
    world: &mut World,
    _resources: &SimResources,
    _events: &mut EventQueue,
) {
    // Collect agent data grouped by settlement
    let mut settlement_counts: std::collections::HashMap<u64, (u32, u32, u32, u32, u32)> =
        std::collections::HashMap::new();

    for (_entity, agent) in world.query::<&Agent>().iter() {
        if let Some(sid) = agent.settlement_id {
            let entry = settlement_counts.entry(sid).or_insert((0, 0, 0, 0, 0));
            entry.0 += 1; // total
            match agent.gender {
                Gender::Male => entry.1 += 1,
                Gender::Female => entry.2 += 1,
            }
            if agent.age < 15.0 {
                entry.3 += 1; // child
            } else if agent.age < 60.0 {
                entry.4 += 1; // adult — elder counted as remainder
            }
        }
    }

    // Update Population components on settlement entities
    for (entity, (_settlement, pop)) in world.query::<(&Settlement, &mut Population)>().iter() {
        let sid = entity.to_bits().get();
        if let Some(&(total, male, female, child, adult)) = settlement_counts.get(&sid) {
            pop.count = total;
            pop.male = male;
            pop.female = female;
            let elder = total.saturating_sub(child + adult);
            pop.age_distribution.insert("child".into(), child);
            pop.age_distribution.insert("adult".into(), adult);
            pop.age_distribution.insert("elder".into(), elder);
        }
    }
}
