use lau_affordance::*;

#[test]
fn a_blocked_action_still_teaches() {
    let mut e = AffordanceEngine::new(100.0);
    let r = e.execute(&ActionRequest::new("a", "motor_control"));
    assert!(!r.success);
    assert!(e
        .growth_tracker
        .learned_lessons
        .iter()
        .any(|l| l.description == "approval is required for this action"));
    // Nothing grew, so nothing says it did.
    assert!(!r.learned.iter().any(|l| l.contains("growth")));
}

#[test]
fn impossible_budget_or_cost_blocks() {
    for budget in [f64::NAN, -1.0] {
        let mut e = AffordanceEngine::new(budget);
        assert!(!e.execute(&ActionRequest::new("a", "sensor_read")).success);
    }
    let mut e = AffordanceEngine::new(10.0);
    let mut def = e.action_registry.get("sensor_read").unwrap().clone();
    def.base_cost = -5.0;
    e.action_registry.register(def);
    assert!(!e.execute(&ActionRequest::new("a", "sensor_read")).success);
    assert_eq!(e.used, 0.0);
}

#[test]
fn huge_xp_does_not_panic() {
    let mut e = AffordanceEngine::new(1.0);
    e.growth_tracker.add_xp(1e30);
    assert_eq!(e.growth_tracker.level(), u32::MAX);
    e.growth_tracker.growth_summary();
}

#[test]
fn a_path_too_deep_to_load_again_is_refused() {
    let mut dna = SelfAssemblingDNA::new();
    let deep = vec!["x"; 500];
    dna.use_pathway(&deep);
    assert!(dna.root.children.is_empty());
    dna.use_pathway(&["x"; 32]);
    let json = serde_json::to_string(&dna).unwrap();
    assert!(serde_json::from_str::<SelfAssemblingDNA>(&json).is_ok());
}
