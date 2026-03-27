use hecs::World;
use sim_core::{Agent, EventQueue, SimResources};

/// Ages all agents by a small increment each tick.
pub fn aging_system(
    world: &mut World,
    _resources: &SimResources,
    _events: &mut EventQueue,
) {
    for (_entity, agent) in world.query::<&mut Agent>().iter() {
        // Each tick represents roughly 1/12 of a year (1 month)
        agent.age += 1.0 / 12.0;
    }
}
