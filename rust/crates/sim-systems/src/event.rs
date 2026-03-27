use hecs::World;
use sim_core::{Agent, Band, ChronicleEvent, EventQueue, Settlement, SimResources};

/// Generates world events (band_formed, settlement_founded) during early simulation.
pub fn event_system(
    world: &mut World,
    resources: &SimResources,
    events: &mut EventQueue,
) {
    let tick = resources.tick;

    // On tick 1, generate settlement_founded events for all settlements
    if tick == 1 {
        for (entity, settlement) in world.query::<&Settlement>().iter() {
            events.push(ChronicleEvent {
                event_type: "settlement_founded".into(),
                actor_id: Some(entity.to_bits().get()),
                tick,
                description: format!("Settlement '{}' was founded", settlement.name),
            });
        }
    }

    // On tick 3, form bands from agents
    if tick == 3 {
        let agents: Vec<(u64, String)> = world
            .query::<&Agent>()
            .iter()
            .take(3)
            .map(|(e, a)| (e.to_bits().get(), a.name.clone()))
            .collect();

        if agents.len() >= 3 {
            let band_name = format!("Band of {}", agents[0].1);
            world.spawn((Band {
                name: band_name.clone(),
                member_count: agents.len() as u32,
            },));

            events.push(ChronicleEvent {
                event_type: "band_formed".into(),
                actor_id: Some(agents[0].0),
                tick,
                description: format!(
                    "Band '{}' formed with {} members",
                    band_name,
                    agents.len()
                ),
            });
        }
    }
}
