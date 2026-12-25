use go65_features::run;

/// Runs every scenario, or those whose file and name hold the text in the
/// variable FEATURES.
#[test]
fn every_scenario_passes() {
    let filter = std::env::var("FEATURES").unwrap_or_default();
    let scenarios = run::scenarios().unwrap();
    let chosen: Vec<_> = scenarios
        .iter()
        .filter(|(file, scenario)| format!("{file}: {}", scenario.name).contains(&filter))
        .collect();
    assert!(!chosen.is_empty(), "no scenario has {filter:?}");
    let failures: Vec<_> = run::on_all_cores(&chosen, |(file, scenario)| run::play(file, scenario))
        .into_iter()
        .flatten()
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} scenarios failed:\n{}",
        failures.len(),
        chosen.len(),
        failures.join("\n")
    );
    println!("features: {} scenarios passed", chosen.len());
}
