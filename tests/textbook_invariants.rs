use lau_affordance::*;

#[test]
fn test_conservation_law_invariant() {
    let mut engine = AffordanceEngine::new(100.0);
    let req = ActionRequest::new("hermes", "sensor_read");
    let result = engine.execute(&req);
    assert!(result.success);
    assert!(engine.used <= engine.budget);

    // Test with override active
    engine.set_override(true);
    let req2 = ActionRequest::new("hermes", "motor_control");
    let result2 = engine.execute(&req2);
    assert!(!result2.success);
    assert!(engine.used <= engine.budget);
}

#[test]
fn test_wall_blocking_invariant() {
    let engine = AffordanceEngine::new(100.0);
    let req = ActionRequest::new("hermes", "motor_control");
    let walls = engine.evaluate(&req);
    assert!(walls.iter().any(|w| w.blocks()));
    assert!(walls
        .iter()
        .any(|w| w.wall_type == WallType::ApprovalNeeded));
}

#[test]
fn test_energy_cost_deduction() {
    let mut engine = AffordanceEngine::new(100.0);
    let req = ActionRequest::new("hermes", "sensor_read");
    let result = engine.execute(&req);
    assert!(result.success);
    assert_eq!(result.energy_consumed, 0.5);
    assert_eq!(result.energy_remaining, 99.5);
    assert_eq!(engine.used, 0.5);

    // Test that energy is not deducted on failure
    let req2 = ActionRequest::new("hermes", "motor_control");
    let result2 = engine.execute(&req2);
    assert!(!result2.success);
    assert_eq!(result2.energy_consumed, 0.0);
    assert_eq!(engine.used, 0.5); // unchanged
}

#[test]
fn test_pathway_weight_clamp() {
    let mut engine = AffordanceEngine::new(100.0);
    for _ in 0..20 {
        engine.reinforce_pathway("test_path");
    }
    assert_eq!(engine.pathway_weights.get("test_path"), Some(&1.0));
}

#[test]
fn test_growth_xp_awarding() {
    let mut engine = AffordanceEngine::new(100.0);
    let req = ActionRequest::new("hermes", "sensor_read");
    let result = engine.execute(&req);
    assert_eq!(result.growth_earned, 2.0);

    // motor_control is registered requires_approval=true, so execute() is
    // blocked by the ApprovalNeeded wall and earns 0 XP. The 10.0 figure is
    // xp_for_action's table value, paid only when the action is not blocked.
    let req2 = ActionRequest::new("hermes", "motor_control");
    let result2 = engine.execute(&req2);
    assert!(!result2.success);
    assert_eq!(result2.growth_earned, 0.0);
}

#[test]
fn test_lesson_weighting() {
    let mut engine = AffordanceEngine::new(100.0);
    let req = ActionRequest::new("hermes", "sensor_read");
    let result = engine.execute(&req);
    assert!(result
        .learned
        .contains(&"action contributed to growth".to_string()));

    // Execute again to reinforce the lesson
    let result2 = engine.execute(&req);
    assert!(result2
        .learned
        .contains(&"action contributed to growth".to_string()));
}

#[test]
fn test_pathway_decay() {
    let mut dna = SelfAssemblingDNA::new();
    dna.use_pathway(&["hardware", "motor"]);
    let initial_weight = dna.root.children[0].children[0].weight;

    // Simulate decay
    dna.root.children[0].children[0].decay(0.01);
    assert!(dna.root.children[0].children[0].weight < initial_weight);
    assert!(dna.root.children[0].children[0].weight >= 0.0);
}

#[test]
fn test_pathway_activity_threshold() {
    let mut dna = SelfAssemblingDNA::new();
    dna.use_pathway(&["hardware", "motor"]);
    let motor_node = &dna.root.children[0].children[0];
    assert!(motor_node.is_active());

    // Decay to below threshold
    dna.root.children[0].children[0].decay(1.0); // weight is capped at 1.0; decay subtracts, floored at 0
    assert!(!dna.root.children[0].children[0].is_active());
}

#[test]
fn test_empty_engine_state() {
    let engine = AffordanceEngine::new(0.0);
    assert_eq!(engine.budget, 0.0);
    assert_eq!(engine.used, 0.0);
    assert_eq!(engine.pathway_weights.len(), 0);
    assert!(engine.is_conserved());
}

#[test]
fn test_wall_evaluation_order() {
    let engine = AffordanceEngine::new(1.0);
    let req = ActionRequest::new("hermes", "motor_control");
    let walls = engine.evaluate(&req);

    // Should have at least the budget wall and approval wall
    assert!(walls.len() >= 2);
    assert!(walls
        .iter()
        .any(|w| w.wall_type == WallType::ConservationBudget));
    assert!(walls
        .iter()
        .any(|w| w.wall_type == WallType::ApprovalNeeded));
}
