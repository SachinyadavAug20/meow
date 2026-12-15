use meow_core::Task;
use meow_engine::config::{load_tasks, resolve_tasks};
use std::path::PathBuf;

fn write_tmp_tasks(test_name: &str, contents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "meow-test-tasks-{}-{}",
        std::process::id(),
        test_name
    ));
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join("tasks.toml");
    std::fs::write(&path, contents).ok();
    path
}

#[test]
fn load_tasks_parses_valid_toml() {
    let path = write_tmp_tasks(
        "parses_valid_toml",
        r#"
[[task]]
name = "build"
command = "cargo build"
description = "Build workspace"

[[task]]
name = "test"
command = "cargo test"
description = "Run test suite"
"#,
    );
    let cfg = load_tasks(&path);
    assert_eq!(cfg.tasks.len(), 2);
    assert_eq!(cfg.tasks[0].name, "build");
    assert_eq!(cfg.tasks[0].command, "cargo build");
    assert_eq!(cfg.tasks[0].description, "Build workspace");
    assert_eq!(cfg.tasks[1].name, "test");
    assert_eq!(cfg.tasks[1].command, "cargo test");
}

#[test]
fn load_tasks_missing_file_returns_empty() {
    let path = PathBuf::from("/nonexistent/path/tasks.toml");
    let cfg = load_tasks(&path);
    assert!(cfg.tasks.is_empty());
}

#[test]
fn load_tasks_malformed_toml_returns_empty() {
    let path = write_tmp_tasks("malformed_toml", "this is not valid toml {{{");
    let cfg = load_tasks(&path);
    assert!(cfg.tasks.is_empty());
}

#[test]
fn task_default_description_is_empty() {
    let path = write_tmp_tasks(
        "default_description_empty",
        r#"
[[task]]
name = "build"
command = "cargo build"
"#,
    );
    let cfg = load_tasks(&path);
    assert_eq!(cfg.tasks.len(), 1);
    assert_eq!(cfg.tasks[0].description, "");
}

#[test]
fn resolve_tasks_merges_global_and_workspace() {
    // This just checks it doesn't panic when dirs don't exist.
    let tmp = std::env::temp_dir().join(format!("meow-test-resolve-{}", std::process::id()));
    let cfg = resolve_tasks(&tmp);
    // Both global and workspace paths don't exist → empty.
    assert!(cfg.tasks.is_empty());
}

#[test]
fn task_struct_fields() {
    let t = Task {
        name: "deploy".to_string(),
        command: "cargo deploy".to_string(),
        description: "Deploy to production".to_string(),
    };
    assert_eq!(t.name, "deploy");
    assert_eq!(t.command, "cargo deploy");
    assert_eq!(t.description, "Deploy to production");
}
