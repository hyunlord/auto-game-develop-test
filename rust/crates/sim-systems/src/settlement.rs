use hecs::World;
use sim_core::{EventQueue, SimResources};

/// Manages settlement-level logic. Currently a no-op placeholder for Phase 1.
pub fn settlement_system(
    _world: &mut World,
    _resources: &SimResources,
    _events: &mut EventQueue,
) {
    // Future: settlement growth, resource management, etc.
}
