//! Explicit task DAG for Luna control.
//!
//! `PlanGraph` is an acyclic graph of `PlanNode`s. Every node declares the
//! file paths it is allowed to touch (`allowed_paths`) and an optional
//! deterministic `verification_cmd`. The graph is validated topologically:
//! cycles, missing dependencies, and nodes without explicit `allowed_paths`
//! are all rejected.

use crate::control::control_error::ControlResult;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::control::ControlError;

/// Status of a single plan node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NodeStatus {
    #[default]
    Pending,
    Approved,
    Running,
    Pass,
    Blocked,
    Failed,
}

/// A single node in the task DAG.
#[derive(Debug, Clone)]
pub struct PlanNode {
    pub id: String,
    pub title: String,
    /// File paths this node is permitted to read/write.
    pub allowed_paths: Vec<String>,
    /// Node ids this node depends on; must complete before this node runs.
    pub depends_on: Vec<String>,
    pub status: NodeStatus,
    /// Optional deterministic verification command (e.g. `cargo check`).
    pub verification_cmd: Option<String>,
}

impl PlanNode {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        allowed_paths: Vec<String>,
        depends_on: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            allowed_paths,
            depends_on,
            status: NodeStatus::Pending,
            verification_cmd: None,
        }
    }

    /// Return `true` if `path` is within this node's allowed scope.
    /// The special entry `"**"` matches any path (whole-workspace scope).
    pub fn is_path_allowed(&self, path: &str) -> bool {
        self.allowed_paths
            .iter()
            .any(|p| p == "**" || path.starts_with(p.as_str()))
    }
}

/// A directed acyclic graph of plan nodes.
#[derive(Debug, Clone, Default)]
pub struct PlanGraph {
    pub nodes: Vec<PlanNode>,
    /// Human-readable goal for the whole plan.
    pub goal: String,
}

impl PlanGraph {
    /// Construct a new empty plan with the given goal.
    pub fn new(goal: impl Into<String>) -> Self {
        Self {
            goal: goal.into(),
            nodes: Vec::new(),
        }
    }

    /// Add a node to the graph.
    pub fn add_node(&mut self, node: PlanNode) {
        self.nodes.push(node);
    }

    /// Validate the graph deterministically:
    /// - every dependency id must reference an existing node;
    /// - the graph must be acyclic;
    /// - every node must declare at least one `allowed_paths` entry.
    pub fn validate(&self) -> ControlResult<()> {
        let ids: HashSet<&str> = self.nodes.iter().map(|n| n.id.as_str()).collect();

        // 1. all dependencies must exist
        for node in &self.nodes {
            for dep in &node.depends_on {
                if !ids.contains(dep.as_str()) {
                    return Err(ControlError::NodeNotFound {
                        node_id: dep.clone(),
                    });
                }
            }
        }

        // 2. every node must have explicit allowed_paths
        for node in &self.nodes {
            if node.allowed_paths.is_empty() {
                return Err(ControlError::OutOfScope {
                    path: "<none>".to_string(),
                    node_id: node.id.clone(),
                });
            }
        }

        // 3. acyclic via Kahn's algorithm (using owned String keys to avoid
        // temporary-reference lifetime issues).
        let mut indegree: HashMap<String, usize> = HashMap::new();
        let mut adj: HashMap<String, Vec<String>> = HashMap::new();
        for node in &self.nodes {
            indegree.entry(node.id.clone()).or_insert(0);
            for dep in &node.depends_on {
                adj.entry(dep.clone()).or_default().push(node.id.clone());
                *indegree.entry(node.id.clone()).or_insert(0) += 1;
            }
        }

        let mut queue: VecDeque<String> = indegree
            .iter()
            .filter(|(_, d)| **d == 0)
            .map(|(id, _)| id.clone())
            .collect();
        let mut visited = 0usize;
        while let Some(id) = queue.pop_front() {
            visited += 1;
            if let Some(children) = adj.get(&id) {
                for child in children {
                    let deg = indegree.get_mut(child).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(child.clone());
                    }
                }
            }
        }

        if visited != self.nodes.len() {
            // Report all node ids (they are part of, or downstream of, a cycle).
            let cycle: Vec<String> = self.nodes.iter().map(|n| n.id.clone()).collect();
            return Err(ControlError::CycleDetected { cycle });
        }

        Ok(())
    }

    /// Return the ids of nodes whose dependencies are all satisfied, in
    /// declaration order.
    pub fn ready_nodes(&self) -> Vec<&str> {
        self.nodes
            .iter()
            .filter(|n| n.status == NodeStatus::Pending && n.depends_on.is_empty())
            .map(|n| n.id.as_str())
            .collect()
    }

    /// Mark a node's status.
    pub fn set_status(&mut self, id: &str, status: NodeStatus) -> ControlResult<()> {
        for node in &mut self.nodes {
            if node.id == id {
                node.status = status;
                return Ok(());
            }
        }
        Err(ControlError::NodeNotFound {
            node_id: id.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_acyclic_graph() {
        let mut g = PlanGraph::new("goal");
        g.add_node(PlanNode::new("a", "A", vec!["src/a.rs".into()], vec![]));
        g.add_node(PlanNode::new(
            "b",
            "B",
            vec!["src/b.rs".into()],
            vec!["a".into()],
        ));
        g.validate().unwrap();
    }

    #[test]
    fn rejects_cycle() {
        let mut g = PlanGraph::new("goal");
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
        assert!(matches!(err, ControlError::CycleDetected { .. }));
    }

    #[test]
    fn rejects_missing_dependency() {
        let mut g = PlanGraph::new("goal");
        g.add_node(PlanNode::new(
            "a",
            "A",
            vec!["src/a.rs".into()],
            vec!["missing".into()],
        ));
        let err = g.validate().unwrap_err();
        assert!(matches!(err, ControlError::NodeNotFound { .. }));
    }

    #[test]
    fn rejects_node_without_allowed_paths() {
        let mut g = PlanGraph::new("goal");
        g.add_node(PlanNode::new("a", "A", vec![], vec![]));
        let err = g.validate().unwrap_err();
        assert!(matches!(err, ControlError::OutOfScope { .. }));
    }

    #[test]
    fn ready_nodes_returns_roots_first() {
        let mut g = PlanGraph::new("goal");
        g.add_node(PlanNode::new("a", "A", vec!["src/a.rs".into()], vec![]));
        g.add_node(PlanNode::new(
            "b",
            "B",
            vec!["src/b.rs".into()],
            vec!["a".into()],
        ));
        let ready = g.ready_nodes();
        assert_eq!(ready, vec!["a"]);
    }
}
