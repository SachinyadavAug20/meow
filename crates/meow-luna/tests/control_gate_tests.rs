//! Integration tests for the Luna deterministic control core.
//!
//! Proves:
//!   - Transition to `Executing` fails while required questions are unanswered
//!     or the plan is not approved.
//!   - `Watchdog` blocks out-of-scope paths, `> 300 LOC` files, slop
//!     placeholders, and oscillating edit-hash loops.
//!   - `PlanGraph` rejects cyclic dependencies.
//!
//! No live network access required.

use meow_luna::control::{
    AgentPhase, ClarifyingQuestion, ControlMachine, ControlResult, PlanGraph, PlanNode, Watchdog,
    WatchdogVerdict, parse_clarifying_questions,
};

fn question(id: &str, required: bool) -> ClarifyingQuestion {
    ClarifyingQuestion {
        id: id.to_string(),
        prompt: format!("prompt for {id}"),
        options: vec!["yes".into(), "no".into()],
        allow_custom: true,
        answer: None,
        required,
    }
}

fn node(id: &str, allowed: &[&str], deps: &[&str]) -> PlanNode {
    PlanNode::new(
        id.to_string(),
        format!("Node {id}"),
        allowed.iter().map(|s| s.to_string()).collect(),
        deps.iter().map(|s| s.to_string()).collect(),
    )
}

// ---------------------------------------------------------------------------
// Question gate + state machine transitions
// ---------------------------------------------------------------------------

#[test]
fn gate_rejects_freeform_prose() {
    let qs = parse_clarifying_questions("Just start editing src/main.rs directly.");
    assert!(qs.is_empty(), "freeform prose must not yield questions");
}

#[test]
fn gate_parses_structured_questions() {
    let payload = r#"{"questions":[{"id":"q1","prompt":"Provider?","options":["openai","anthropic"],"allow_custom":true,"answer":null,"required":true}]}"#;
    let qs = parse_clarifying_questions(payload);
    assert_eq!(qs.len(), 1);
    assert_eq!(qs[0].id, "q1");
    assert!(qs[0].required);
    assert!(!qs[0].is_answered());
}

#[test]
fn execution_blocked_while_required_question_unanswered() {
    let mut m = ControlMachine::new();
    m.begin_clarifying(vec![question("q1", true)]).unwrap();
    m.propose_plan(PlanGraph::new("goal")).unwrap();
    m.submit_for_approval().unwrap();
    m.approve_plan().unwrap();
    assert_eq!(m.phase, AgentPhase::Executing);
    assert!(m.start_execution("n1").is_err());
}

#[test]
fn execution_blocked_while_plan_unapproved() {
    let mut m = ControlMachine::new();
    m.begin_clarifying(vec![]).unwrap();
    m.propose_plan(PlanGraph::new("goal")).unwrap();
    m.submit_for_approval().unwrap();
    assert!(m.start_execution("n1").is_err());
}

#[test]
fn full_transition_reaches_done() {
    let mut m = ControlMachine::new();
    m.begin_clarifying(vec![]).unwrap();
    m.propose_plan(PlanGraph::new("goal")).unwrap();
    m.submit_for_approval().unwrap();
    m.approve_plan().unwrap();
    assert_eq!(m.phase, AgentPhase::Executing);
    m.node_passed().unwrap();
    assert!(m.advance().unwrap().is_none());
    assert!(m.is_done());
}

// ---------------------------------------------------------------------------
// Watchdog guards
// ---------------------------------------------------------------------------

#[test]
fn watchdog_blocks_out_of_scope_path() {
    let mut wd = Watchdog::new();
    let mut g = PlanGraph::new("g");
    g.add_node(node("n1", &["src/allowed.rs"], &[]));
    let verdict = wd.check_edit("n1", &g, "src/other.rs", "pub fn main() {}\n");
    assert!(matches!(
        verdict,
        WatchdogVerdict::Reject(meow_luna::control::ControlError::OutOfScope { .. })
    ));
}

#[test]
fn watchdog_blocks_slop() {
    let mut wd = Watchdog::new();
    let mut g = PlanGraph::new("g");
    g.add_node(node("n1", &["src/allowed.rs"], &[]));
    let verdict = wd.check_edit(
        "n1",
        &g,
        "src/allowed.rs",
        "pub fn main() {\n    TODO!()\n}\n",
    );
    assert!(matches!(
        verdict,
        WatchdogVerdict::Reject(meow_luna::control::ControlError::SlopDetected { .. })
    ));
}

#[test]
fn watchdog_blocks_empty_stub() {
    let mut wd = Watchdog::new();
    let mut g = PlanGraph::new("g");
    g.add_node(node("n1", &["src/allowed.rs"], &[]));
    let verdict = wd.check_edit("n1", &g, "src/allowed.rs", "fn bar() {}\n");
    assert!(matches!(
        verdict,
        WatchdogVerdict::Reject(meow_luna::control::ControlError::SlopDetected { .. })
    ));
}

#[test]
fn watchdog_blocks_over_loc_limit() {
    let mut wd = Watchdog::new();
    let mut g = PlanGraph::new("g");
    g.add_node(node("n1", &["src/allowed.rs"], &[]));
    let long = "x\n".repeat(301);
    let verdict = wd.check_edit("n1", &g, "src/allowed.rs", &long);
    assert!(matches!(
        verdict,
        WatchdogVerdict::Reject(meow_luna::control::ControlError::LocCeilingExceeded { .. })
    ));
}

#[test]
fn watchdog_blocks_edit_hash_loop() {
    let mut wd = Watchdog::new();
    let mut g = PlanGraph::new("g");
    g.add_node(node("n1", &["src/allowed.rs"], &[]));
    let content = "pub fn main() {}\n";
    assert!(matches!(
        wd.check_edit("n1", &g, "src/allowed.rs", content),
        WatchdogVerdict::Accept
    ));
    // Same content again → oscillating loop detected.
    let verdict = wd.check_edit("n1", &g, "src/allowed.rs", content);
    assert!(matches!(
        verdict,
        WatchdogVerdict::Reject(meow_luna::control::ControlError::EditLoopDetected { .. })
    ));
}

#[test]
fn watchdog_accepts_clean_edit() {
    let mut wd = Watchdog::new();
    let mut g = PlanGraph::new("g");
    g.add_node(node("n1", &["src/allowed.rs"], &[]));
    let verdict = wd.check_edit("n1", &g, "src/allowed.rs", "pub fn main() {}\n");
    assert!(matches!(verdict, WatchdogVerdict::Accept));
}

// ---------------------------------------------------------------------------
// Plan graph cycle rejection
// ---------------------------------------------------------------------------

#[test]
fn plan_graph_rejects_cycle() {
    let mut g = PlanGraph::new("g");
    g.add_node(PlanNode::new(
        "a",
        "A",
        vec!["src/a.rs".into()],
        vec!["b".into()],
    ));
    g.add_node(PlanNode::new(
        "b",
        "B",
        vec!["src/b.rs".into()],
        vec!["a".into()],
    ));
    let err = g.validate().unwrap_err();
    assert!(matches!(
        err,
        meow_luna::control::ControlError::CycleDetected { .. }
    ));
}

#[test]
fn plan_graph_rejects_missing_dependency() {
    let mut g = PlanGraph::new("g");
    g.add_node(PlanNode::new(
        "a",
        "A",
        vec!["src/a.rs".into()],
        vec!["missing".into()],
    ));
    let err = g.validate().unwrap_err();
    assert!(matches!(
        err,
        meow_luna::control::ControlError::NodeNotFound { .. }
    ));
}

#[test]
fn plan_graph_rejects_node_without_allowed_paths() {
    let mut g = PlanGraph::new("g");
    g.add_node(PlanNode::new("a", "A", vec![], vec![]));
    let err = g.validate().unwrap_err();
    assert!(matches!(
        err,
        meow_luna::control::ControlError::OutOfScope { .. }
    ));
}

#[test]
fn plan_graph_accepts_acyclic() {
    let mut g = PlanGraph::new("g");
    g.add_node(PlanNode::new("a", "A", vec!["src/a.rs".into()], vec![]));
    g.add_node(PlanNode::new(
        "b",
        "B",
        vec!["src/b.rs".into()],
        vec!["a".into()],
    ));
    g.validate().unwrap();
}

// ---------------------------------------------------------------------------
// ControlResult alias check (compile-time)
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn _alias_is_usable() -> ControlResult<()> {
    Ok(())
}
