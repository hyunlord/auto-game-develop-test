use sim_test::run_headless_harness;

#[test]
fn settlement_founded_event_generated() {
    let harness = run_headless_harness(10);
    let founded_events: Vec<_> = harness
        .chronicle_events()
        .iter()
        .filter(|e| e.event_type == "settlement_founded")
        .collect();

    assert!(
        !founded_events.is_empty(),
        "Expected at least one settlement_founded event"
    );

    for event in &founded_events {
        assert!(
            event.actor_id.is_some(),
            "settlement_founded event should have an actor_id"
        );
    }
}

#[test]
fn band_formed_event_generated() {
    let harness = run_headless_harness(10);
    let band_events: Vec<_> = harness
        .chronicle_events()
        .iter()
        .filter(|e| e.event_type == "band_formed")
        .collect();

    assert!(
        !band_events.is_empty(),
        "Expected at least one band_formed event"
    );

    for event in &band_events {
        assert!(
            event.actor_id.is_some(),
            "band_formed event should have an actor_id"
        );
    }
}
