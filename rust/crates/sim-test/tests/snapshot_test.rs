use insta::assert_yaml_snapshot;
use sim_test::{build_settlement_summaries, build_world_summary, run_headless, run_headless_harness};

#[test]
fn world_state_after_10_ticks() {
    let harness = run_headless_harness(10);
    let summary = build_world_summary(&harness);
    assert_yaml_snapshot!("world_state_10_ticks", summary);
}

#[test]
fn world_summary_keys() {
    let harness = run_headless_harness(10);
    let summary = build_world_summary(&harness);
    let keys: Vec<&String> = summary.keys().collect();
    assert_yaml_snapshot!("world_summary_keys", keys);
}

#[test]
fn settlement_summary_structure() {
    let world = run_headless(10);
    let settlements = build_settlement_summaries(&world);
    assert_yaml_snapshot!("settlement_summary", settlements, {
        "[].entity_id" => "[id]",
        "[].pop" => "[pop]",
        "[].male" => "[count]",
        "[].female" => "[count]",
    });
}
