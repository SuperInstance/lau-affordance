# lau-affordance

> **Environment-as-teacher** — affordances that guide agent behavior through *walls*, not instructions.

## Why it exists

`lau-affordance` is a behavioral shaping layer for agents that learn from environmental constraints, not explicit feedback. It enforces correct behavior through *affordance walls* — constraints that block or guide actions at execution time.

It is **NOT** a general-purpose agent framework, nor a reinforcement learning system. It does not provide planning, decision-making, or policy optimization. It does not replace instruction-based systems. When you need to teach an agent through explicit rules or reward shaping, use a different crate.

Prior-art check (2026-12-27, crates.io API): no crate by that name was found on crates.io in the 2026-12-27 check, and no direct equivalent is claimed; affordance modelling for agents is otherwise found inside larger agent frameworks, not as a standalone crate.

## Theory

### Definitions

- **AffordanceWall**: A constraint that blocks or guides an action. Each wall has a type, message, blocking flag, and optional suggestion.
- **ActionRequest**: A request to perform an action, including agent ID, action name, parameters, and energy cost.
- **AffordanceEngine**: Evaluates actions against walls and executes if unblocked.
- **GrowthTracker**: Records lessons and XP earned from actions.
- **SelfAssemblingDNA**: A tree structure that evolves behavioral pathways based on usage.

### Theorems and Invariants

1. **Conservation Law**: `used ≤ budget` always holds unless `override_active` is true.
2. **Wall Blocking**: A wall blocks execution if `blocking == true`.
3. **Energy Cost**: Energy cost is deducted only on successful execution.
4. **Pathway Reinforcement**: Pathway weights are clamped to [0.0, 1.0].
5. **Growth XP**: XP is awarded per action type, with a fixed mapping.
6. **Lesson Weighting**: Lessons are reinforced with a fixed increment.
7. **Pathway Decay**: Pathway weights decrease over time, with a floor at 0.0.
8. **Pathway Activity**: A pathway is considered active if `weight > 0.1`.

### Proof Sketches

- Conservation law is enforced by checking `used + cost ≤ budget` before execution.
- Pathway weights are clamped to [0.0, 1.0] using `min(1.0)` in `use_pathway`.
- Lessons are reinforced with a fixed increment of 0.5 in `learn`.
- Pathway decay is implemented with `max(0.0)` to prevent negative weights.

### Heuristics

- Pathway suggestions are based on highest-weighted children.
- Growth XP is awarded based on action type, not environment.
- Walls are evaluated in a fixed order: budget, override, approval, crew, decomposition, growth, field reading.

## Worked examples

### Wall Evaluation

```text
use lau_affordance::*;

let mut engine = AffordanceEngine::new(100.0);
let req = ActionRequest::new("hermes", "motor_control");
let walls = engine.evaluate(&req);

// Wall: 'motor_control' requires approval before execution (blocking: true)
// Wall: Energy budget exceeded: need 5.00, have 100.00 remaining (blocking: false)
assert_eq!(walls.len(), 2);
assert!(walls[0].blocking);
assert_eq!(walls[0].wall_type, WallType::ApprovalNeeded);
```

### Execution Result

```text
use lau_affordance::*;

let mut engine = AffordanceEngine::new(100.0);
let req = ActionRequest::new("hermes", "sensor_read");
let result = engine.execute(&req);

// Success: true | Energy: 0.50 used, 99.50 remaining | Growth: +2.0 XP | Walls: [none] | Learned: [conservation is enforced, action contributed to growth]
assert!(result.success);
assert_eq!(result.energy_consumed, 0.5);
assert_eq!(result.growth_earned, 2.0);
assert_eq!(result.learned.len(), 2);
```

### Growth Tracking

```text
use lau_affordance::*;

let mut engine = AffordanceEngine::new(100.0);
let req = ActionRequest::new("hermes", "sensor_read");
engine.execute(&req);
let summary = engine.growth_tracker.growth_summary();

// Agent hermes | Level 1 | XP 2.0/100.0
// Top lessons:
//   - conservation is enforced (×1)
//   - action contributed to growth (×1)
assert!(summary.contains("Level 1"));
assert!(summary.contains("conservation is enforced"));
```

## API guide

### Install

```toml
[dependencies]
lau-affordance = "0.1"
```

### Public API

```text
// ActionOrigin
pub enum ActionOrigin {
    Direct,
    Intention(String),
    Crew(String),
    Autonomous,
}

// ActionRequest
pub struct ActionRequest {
    pub agent_id: String,
    pub action: String,
    pub params: HashMap<String, String>,
    pub energy_cost: f64,
    pub timestamp: u64,
    pub origin: ActionOrigin,
}

impl ActionRequest {
    pub fn new(agent_id: &str, action: &str) -> Self;
    pub fn with_param(&mut self, key: &str, value: &str);
    pub fn calculate_cost(&mut self, registry: &ActionRegistry) -> f64;
}

// WallType
pub enum WallType {
    ConservationBudget,
    OverrideActive,
    CrewRequired,
    DecompositionSuggested,
    FieldReading,
    ApprovalNeeded,
    GrowthOpportunity,
}

// AffordanceWall
pub struct AffordanceWall {
    pub wall_type: WallType,
    pub message: String,
    pub blocking: bool,
    pub suggestion: Option<String>,
}

impl AffordanceWall {
    pub fn blocks(&self) -> bool;
    pub fn message(&self) -> &str;
    pub fn suggestion(&self) -> Option<&str>;
}

// ActionDef
pub struct ActionDef {
    pub name: String,
    pub base_cost: f64,
    pub requires_crew: bool,
    pub requires_decomposition: bool,
    pub requires_approval: bool,
    pub triggers_growth: bool,
}

// ActionRegistry
pub struct ActionRegistry {
    pub actions: HashMap<String, ActionDef>,
}

impl ActionRegistry {
    pub fn new() -> Self;
    pub fn register(&mut self, def: ActionDef);
    pub fn get(&self, name: &str) -> Option<&ActionDef>;
    pub fn cost(&self, name: &str) -> f64;
}

// Lesson
pub struct Lesson {
    pub id: String,
    pub description: String,
    pub learned_at: u64,
    pub times_reinforced: u32,
}

// GrowthTracker
pub struct GrowthTracker {
    pub agent_id: String,
    pub xp: f64,
    pub level: u32,
    pub learned_lessons: Vec<Lesson>,
    pub lesson_weights: HashMap<String, f64>,
}

impl GrowthTracker {
    pub fn new(agent_id: &str) -> Self;
    pub fn learn(&mut self, lesson: &str, tick: u64);
    pub fn xp_for_action(&self, action: &str) -> f64;
    pub fn add_xp(&mut self, amount: f64);
    pub fn level(&self) -> u32;
    pub fn top_lessons(&self, n: usize) -> Vec<&Lesson>;
    pub fn prune_lessons(&mut self, threshold: u32);
    pub fn growth_summary(&self) -> String;
}

// ExecutionResult
pub struct ExecutionResult {
    pub success: bool,
    pub walls_hit: Vec<AffordanceWall>,
    pub energy_consumed: f64,
    pub energy_remaining: f64,
    pub growth_earned: f64,
    pub learned: Vec<String>,
}

impl ExecutionResult {
    pub fn summary(&self) -> String;
}

// EngineSummary
pub struct EngineSummary {
    pub budget: f64,
    pub used: f64,
    pub remaining: f64,
    pub override_active: bool,
    pub pathway_count: usize,
    pub conserved: bool,
}

impl fmt::Display for EngineSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

// AffordanceEngine
pub struct AffordanceEngine {
    pub budget: f64,
    pub used: f64,
    pub override_active: bool,
    pub action_registry: ActionRegistry,
    pub growth_tracker: GrowthTracker,
    pub pathway_weights: HashMap<String, f64>,
}

impl AffordanceEngine {
    pub fn new(budget: f64) -> Self;
    pub fn evaluate(&self, request: &ActionRequest) -> Vec<AffordanceWall>;
    pub fn execute(&mut self, request: &ActionRequest) -> ExecutionResult;
    pub fn is_conserved(&self) -> bool;
    pub fn set_override(&mut self, active: bool);
    pub fn suggest_pathway(&self, action: &str) -> Option<String>;
    pub fn reinforce_pathway(&mut self, pathway: &str);
    pub fn prune_unused(&mut self, threshold: f64);
    pub fn pathway_report(&self) -> String;
    pub fn engine_summary(&self) -> EngineSummary;
}

// PathwayNode
pub struct PathwayNode {
    pub pathway: String,
    pub weight: f64,
    pub times_used: u32,
    pub last_used: u64,
    pub children: Vec<PathwayNode>,
}

impl PathwayNode {
    pub fn use_pathway(&mut self, tick: u64);
    pub fn decay(&mut self, rate: f64);
    pub fn is_active(&self) -> bool;
    pub fn strongest_child(&self) -> Option<&PathwayNode>;
}

// SelfAssemblingDNA
pub struct SelfAssemblingDNA {
    pub root: PathwayNode,
    pub tick: u64,
    pub decay_rate: f64,
}

impl SelfAssemblingDNA {
    pub fn new() -> Self;
    pub fn use_pathway(&mut self, path: &[&str]);
    pub fn suggest_pathway(&self, prefix: &[&str]) -> Option<String>;
    pub fn prune(&mut self);
    pub fn snapshot(&self) -> DNASnapshot;
    pub fn growth_report(&self) -> String;
}
```

### Cost and Failure Modes

- **Panics**: None.
- **Results/Options**: None.
- **NaN**: None.
- **Triggering Inputs**: None.

## Honest limitations

- Does not support dynamic wall types or runtime wall registration.
- Does not support multi-agent environments.
- Does not support complex action dependencies or conditional walls.
- Does not support external learning or neural networks.
- Does not support multi-threaded execution.
- Does not support custom wall evaluation logic.

## Interconnections

- `lau-affordance` integrates with `lau-conservation-law-v2` for energy conservation.
- `lau-affordance` uses `serde` for serialization of all public types.
- `lau-affordance` is part of the `PLATO/LAU` ecosystem.

## References

- **Author**: SuperInstance
- **Title**: lau-affordance
- **Year**: 2026

## Not this? Look next

- **affordance-engine**: Similar concept but with a different API and no growth tracking.
- **behavioral-shaping**: A more general-purpose agent behavior system.

## Goes with

- `lau-conservation-law-v2` → `lau-affordance` → `lau-agent-core`

## Help improve / expand

- **File**: `src/lib.rs`
- **Function**: `AffordanceEngine::evaluate`
- **Invariant Test**: Add a test that ensures all walls are evaluated in the correct order.
- **Done**: Add a test for `AffordanceEngine::execute` that checks that `energy_remaining` is correctly calculated after execution.
