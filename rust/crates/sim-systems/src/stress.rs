use hecs::World;
use sim_core::{Agent, EventQueue, SimResources};

/// Updates agent stress levels with small random perturbations, clamped to [0, 1].
pub fn stress_system(
    world: &mut World,
    resources: &SimResources,
    _events: &mut EventQueue,
) {
    // Use tick as deterministic noise source
    let tick = resources.tick;

    for (entity, agent) in world.query::<&mut Agent>().iter() {
        // Deterministic perturbation based on entity id and tick
        let entity_bits = entity.to_bits().get();
        let noise = ((entity_bits.wrapping_mul(31).wrapping_add(tick as u64)) % 100) as f32 / 1000.0;
        let direction = if (entity_bits.wrapping_add(tick as u64)) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        agent.stress = (agent.stress + noise * direction).clamp(0.0, 1.0);
    }
}
