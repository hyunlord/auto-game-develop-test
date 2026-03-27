use hecs::World;
use sim_core::{Agent, ChronicleEvent, EventQueue, SimResources};

/// Generates periodic chronicle events based on agent state.
pub fn chronicle_system(
    world: &mut World,
    resources: &SimResources,
    events: &mut EventQueue,
) {
    let tick = resources.tick;

    // Generate a status event every 5 ticks for each agent
    if tick > 0 && tick.is_multiple_of(5) {
        for (entity, agent) in world.query::<&Agent>().iter() {
            events.push(ChronicleEvent {
                event_type: "agent_status".into(),
                actor_id: Some(entity.to_bits().get()),
                tick,
                description: format!(
                    "{} is {} years old with stress {:.2}",
                    agent.name, agent.age as u32, agent.stress
                ),
            });
        }
    }

    // Generate a settlement report every 10 ticks
    if tick > 0 && tick.is_multiple_of(10) {
        events.push(ChronicleEvent {
            event_type: "settlement_report".into(),
            actor_id: None,
            tick,
            description: "Periodic settlement status report".into(),
        });
    }
}
