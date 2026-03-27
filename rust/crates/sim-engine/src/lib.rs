use hecs::World;
use sim_core::{
    Agent, Chronicle, EventQueue, Gender, Population, Settlement, SimResources,
};
use sim_data::ScenarioConfig;
use sim_systems::{
    aging_system, chronicle_system, event_system, population_system, settlement_system,
    stress_system,
};

/// The simulation engine. Owns the ECS world, resources, and event queues.
/// Can be constructed without any Godot/gdext dependency.
pub struct SimEngine {
    pub world: World,
    pub resources: SimResources,
    pub events: EventQueue,
    pub chronicle: Chronicle,
}

impl SimEngine {
    /// Create a headless engine with no Godot dependency.
    pub fn new_headless() -> Self {
        Self {
            world: World::new(),
            resources: SimResources::default(),
            events: EventQueue::new(),
            chronicle: Chronicle::new(),
        }
    }

    /// Create a headless engine with a specific seed.
    pub fn new_with_seed(seed: u64) -> Self {
        Self {
            world: World::new(),
            resources: SimResources::new(seed),
            events: EventQueue::new(),
            chronicle: Chronicle::new(),
        }
    }

    /// Initialize a preset test scenario by name.
    pub fn initialize_test_scenario(&mut self, scenario_name: &str) {
        let config = ScenarioConfig::from_name(scenario_name);
        self.setup_scenario(&config);
    }

    fn setup_scenario(&mut self, config: &ScenarioConfig) {
        self.resources = SimResources::new(config.rng_seed);

        for s in 0..config.initial_settlements {
            let settlement_name = format!("Settlement_{}", s + 1);

            // Spawn settlement entity with Settlement + Population components
            let settlement_entity = self.world.spawn((
                Settlement {
                    name: settlement_name.clone(),
                    founded_tick: 0,
                },
                Population::empty(),
            ));

            let sid = settlement_entity.to_bits().get();

            // Spawn agents assigned to this settlement
            for a in 0..config.agents_per_settlement {
                let gender = if a % 2 == 0 {
                    Gender::Male
                } else {
                    Gender::Female
                };

                // Distribute ages: mix of children, adults, elders
                let age = match a % 5 {
                    0 => 8.0 + (a as f32),           // child
                    1 => 25.0 + (a as f32) * 2.0,    // adult
                    2 => 35.0 + (a as f32),           // adult
                    3 => 62.0 + (a as f32),           // elder
                    4 => 12.0 + (a as f32),           // child
                    _ => 30.0,
                };

                let stress = 0.1 + (a as f32) * 0.05;

                self.world.spawn((Agent {
                    name: format!("Agent_{}_{}", s + 1, a + 1),
                    age,
                    gender,
                    stress: stress.clamp(0.0, 1.0),
                    settlement_id: Some(sid),
                },));
            }
        }
    }

    /// Run one simulation tick: execute all systems in order.
    pub fn tick(&mut self) {
        self.resources.tick += 1;

        // Run systems in priority order
        aging_system(&mut self.world, &self.resources, &mut self.events);
        stress_system(&mut self.world, &self.resources, &mut self.events);
        settlement_system(&mut self.world, &self.resources, &mut self.events);
        population_system(&mut self.world, &self.resources, &mut self.events);
        event_system(&mut self.world, &self.resources, &mut self.events);
        chronicle_system(&mut self.world, &self.resources, &mut self.events);

        // Drain events into chronicle
        let tick_events = self.events.drain_all();
        for event in tick_events {
            self.chronicle.record(event);
        }
    }

    /// Consume the engine and return the world.
    pub fn into_world(self) -> World {
        self.world
    }

    /// Get a reference to the chronicle.
    pub fn chronicle(&self) -> &Chronicle {
        &self.chronicle
    }

    /// Get current tick.
    pub fn current_tick(&self) -> u32 {
        self.resources.tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_creates_headless() {
        let engine = SimEngine::new_headless();
        assert_eq!(engine.current_tick(), 0);
    }

    #[test]
    fn engine_initializes_scenario() {
        let mut engine = SimEngine::new_headless();
        engine.initialize_test_scenario("single_settlement");

        let settlement_count = engine.world.query::<&Settlement>().iter().count();
        assert_eq!(settlement_count, 1);

        let agent_count = engine.world.query::<&Agent>().iter().count();
        assert_eq!(agent_count, 10);
    }

    #[test]
    fn engine_ticks() {
        let mut engine = SimEngine::new_headless();
        engine.initialize_test_scenario("single_settlement");
        for _ in 0..10 {
            engine.tick();
        }
        assert_eq!(engine.current_tick(), 10);
    }
}
