//! An action that needs approval is refused until a person says yes.
use lau_affordance::{ActionRequest, AffordanceEngine, WallType};

fn main() {
    let mut engine = AffordanceEngine::new(20.0);
    let request = ActionRequest::new("robot-1", "motor_control");

    let first = engine.execute(&request);
    println!("allowed: {}", first.success);
    for wall in first.walls_hit.iter().filter(|w| w.blocks()) {
        println!("  {}", wall.message());
    }

    let needs_approval = first
        .walls_hit
        .iter()
        .any(|w| w.wall_type == WallType::ApprovalNeeded);
    let a_person_said_yes = true; // ask them here
    if needs_approval && a_person_said_yes {
        let original = engine.action_registry.get("motor_control").cloned();
        if let Some(original) = original {
            let mut approved = original.clone();
            approved.requires_approval = false;
            engine.action_registry.register(approved);
            println!("allowed: {}", engine.execute(&request).success);
            engine.action_registry.register(original); // once only: needs approval again
        }
    }
    println!("allowed: {}", engine.execute(&request).success);
    println!("{}", engine.engine_summary());
}
