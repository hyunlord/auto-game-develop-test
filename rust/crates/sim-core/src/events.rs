use serde::{Deserialize, Serialize};

/// A chronicle event recorded during simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleEvent {
    pub event_type: String,
    pub actor_id: Option<u64>,
    pub tick: u32,
    pub description: String,
}

/// Queue of events generated during a tick, drained and stored by chronicle_system.
#[derive(Debug, Clone, Default)]
pub struct EventQueue {
    pub events: Vec<ChronicleEvent>,
}

impl EventQueue {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn push(&mut self, event: ChronicleEvent) {
        self.events.push(event);
    }

    pub fn drain_all(&mut self) -> Vec<ChronicleEvent> {
        std::mem::take(&mut self.events)
    }
}
