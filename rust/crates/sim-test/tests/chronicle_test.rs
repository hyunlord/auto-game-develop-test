use sim_test::run_headless_harness;

#[test]
fn chronicle_events_generated_after_ticks() {
    let harness = run_headless_harness(20);
    let events = harness.chronicle_events();
    assert!(
        !events.is_empty(),
        "Expected chronicle events after 20 ticks, got none"
    );
}

#[test]
fn chronicle_events_have_valid_tick() {
    let harness = run_headless_harness(20);
    for event in harness.chronicle_events() {
        assert!(
            event.tick > 0 && event.tick <= 20,
            "Event tick {} is out of range [1, 20]",
            event.tick
        );
    }
}

#[test]
fn chronicle_agent_status_events_have_actor_id() {
    let harness = run_headless_harness(20);
    let agent_events: Vec<_> = harness
        .chronicle_events()
        .iter()
        .filter(|e| e.event_type == "agent_status")
        .collect();

    assert!(
        !agent_events.is_empty(),
        "Expected agent_status events after 20 ticks"
    );

    for event in &agent_events {
        assert!(
            event.actor_id.is_some(),
            "agent_status event at tick {} missing actor_id",
            event.tick
        );
    }
}
