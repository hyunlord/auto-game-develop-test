use sim_core::{Population, Settlement};
use sim_test::run_headless;

#[test]
fn settlement_population_nonzero() {
    let world = run_headless(50);
    let mut found_settlement = false;
    for (_entity, (_settlement, pop)) in world.query::<(&Settlement, &Population)>().iter() {
        found_settlement = true;
        assert!(
            pop.count > 0,
            "Settlement has population {}, expected > 0",
            pop.count
        );
    }
    assert!(found_settlement, "No settlement entity found after 50 ticks");
}

#[test]
fn settlement_gender_sum_equals_total() {
    let world = run_headless(50);
    for (_entity, (_settlement, pop)) in world.query::<(&Settlement, &Population)>().iter() {
        assert_eq!(
            pop.male + pop.female,
            pop.count,
            "male({}) + female({}) != total({})",
            pop.male,
            pop.female,
            pop.count
        );
    }
}

#[test]
fn settlement_age_distribution_sums_to_total() {
    let world = run_headless(50);
    for (_entity, (_settlement, pop)) in world.query::<(&Settlement, &Population)>().iter() {
        let age_sum: u32 = pop.age_distribution.values().sum();
        assert_eq!(
            age_sum, pop.count,
            "Age distribution sum ({}) != total population ({})",
            age_sum, pop.count
        );
    }
}

#[test]
fn settlement_exists_after_founding() {
    let world = run_headless(10);
    let settlement_count = world.query::<&Settlement>().iter().count();
    assert!(
        settlement_count >= 1,
        "Expected at least 1 settlement, found {}",
        settlement_count
    );
}
