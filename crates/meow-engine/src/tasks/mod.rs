//! Pure project task auto-discovery.
//!
//! Scans a workspace root for common manifest files and derives runnable tasks
//! without executing anything. Zero `tokio`/`gpui` deps — pure file parsing,
//! unit-testable, and never panics on malformed files.

use std::path::Path;

/// A single runnable task discovered from a workspace manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredTask {
    /// Human-readable task name, e.g. `cargo check` or `npm run dev`.
    pub name: String,
    /// Shell command to execute, e.g. `cargo check`.
    pub command: String,
    /// Which manifest the task was discovered from (for display/debug).
    pub source: String,
}

/// Discover all runnable tasks for the workspace at `root`.
///
/// Reads (read-only, never panics on missing or malformed files):
///   - `Cargo.toml`    → `cargo check`, `cargo test`, `cargo build`, `cargo clippy`
///   - `package.json`  → `npm run <script>` for every key under `"scripts"`
///   - `Makefile`      → `make <target>` for each top-level non-dot target
///   - `pyproject.toml` → `pytest` when pytest/tests are detected
pub fn discover_tasks(root: &Path) -> Vec<DiscoveredTask> {
    let mut tasks: Vec<DiscoveredTask> = Vec::new();

    let cargo_path = root.join("Cargo.toml");
    if cargo_path.is_file() {
        tasks.extend(cargo_tasks(&cargo_path));
    }
    let pkg_path = root.join("package.json");
    if pkg_path.is_file() {
        tasks.extend(npm_tasks(&pkg_path));
    }
    let make_path = root.join("Makefile");
    if make_path.is_file() {
        tasks.extend(make_tasks(&make_path));
    }
    let py_path = root.join("pyproject.toml");
    if py_path.is_file() {
        tasks.extend(pytest_tasks(&py_path));
    }

    tasks
}

/// Tasks from a `Cargo.toml` (fixed set when a cargo project is present).
fn cargo_tasks(path: &Path) -> Vec<DiscoveredTask> {
    // Only emit when the file parses as a TOML document with a `[package]`
    // section, so malformed or unrelated `Cargo.toml`-named files are skipped.
    let ok = std::fs::read_to_string(path)
        .ok()
        .and_then(|s| toml::from_str::<toml::Value>(&s).ok())
        .and_then(|v| v.get("package").and_then(|p| p.as_table()).map(|_| ()))
        .is_some();
    if !ok {
        return Vec::new();
    }
    vec![
        DiscoveredTask {
            name: "cargo check".into(),
            command: "cargo check".into(),
            source: "Cargo.toml".into(),
        },
        DiscoveredTask {
            name: "cargo test".into(),
            command: "cargo test".into(),
            source: "Cargo.toml".into(),
        },
        DiscoveredTask {
            name: "cargo build".into(),
            command: "cargo build".into(),
            source: "Cargo.toml".into(),
        },
        DiscoveredTask {
            name: "cargo clippy".into(),
            command: "cargo clippy".into(),
            source: "Cargo.toml".into(),
        },
    ]
}

/// Tasks from a `package.json`: `npm run <script>` for each scripts key.
fn npm_tasks(path: &Path) -> Vec<DiscoveredTask> {
    npm_tasks_from_str(&std::fs::read_to_string(path).unwrap_or_default())
}

/// Pure parser: `npm run <script>` for each key under `"scripts"`.
pub(crate) fn npm_tasks_from_str(json: &str) -> Vec<DiscoveredTask> {
    let mut tasks: Vec<DiscoveredTask> = Vec::new();
    let data: serde_json::Value = match serde_json::from_str(json) {
        Ok(d) => d,
        Err(_) => return tasks,
    };
    let scripts = match data.get("scripts").and_then(|s| s.as_object()) {
        Some(o) => o,
        None => return tasks,
    };
    for (name, value) in scripts {
        let command = match value.as_str() {
            Some(c) => c.to_string(),
            None => continue,
        };
        tasks.push(DiscoveredTask {
            name: format!("npm run {name}"),
            command,
            source: "package.json".into(),
        });
    }
    tasks
}

/// Tasks from a `Makefile`: top-level non-dot targets.
fn make_tasks(path: &Path) -> Vec<DiscoveredTask> {
    make_tasks_from_str(&std::fs::read_to_string(path).unwrap_or_default())
}

/// Pure parser: top-level non-dot targets from a Makefile's text.
pub(crate) fn make_tasks_from_str(contents: &str) -> Vec<DiscoveredTask> {
    let mut tasks: Vec<DiscoveredTask> = Vec::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with('.')
            || line.starts_with("include")
        {
            continue;
        }
        if let Some(rest) = line.strip_suffix(':') {
            let target = rest.trim();
            if target.is_empty()
                || target.contains(' ')
                || target.contains('\t')
                || target.starts_with('.')
            {
                continue;
            }
            tasks.push(DiscoveredTask {
                name: format!("make {target}"),
                command: format!("make {target}"),
                source: "Makefile".into(),
            });
        }
    }
    tasks
}

/// `pytest` task from `pyproject.toml` when pytest/tests are detected.
fn pytest_tasks(path: &Path) -> Vec<DiscoveredTask> {
    pytest_tasks_from_str(&std::fs::read_to_string(path).unwrap_or_default())
}

/// Pure parser: `pytest` when pytest/test config is detected in pyproject text.
pub(crate) fn pytest_tasks_from_str(contents: &str) -> Vec<DiscoveredTask> {
    let ok = contents.contains("pytest")
        || contents.contains("[tool.pytest")
        || contents.contains("testpaths")
        || contents.contains("python_requires");
    if ok {
        vec![DiscoveredTask {
            name: "pytest".into(),
            command: "pytest".into(),
            source: "pyproject.toml".into(),
        }]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npm_tasks_parses_scripts() {
        let tasks = npm_tasks_from_str(
            r#"{"name":"foo","scripts":{"dev":"vite","build":"vite build","test":"vitest"}}"#,
        );
        let mut names: Vec<String> = tasks.iter().map(|t| t.name.clone()).collect();
        names.sort();
        assert_eq!(
            names,
            vec![
                "npm run build".to_string(),
                "npm run dev".to_string(),
                "npm run test".to_string(),
            ]
        );
        let mut cmds: Vec<String> = tasks.iter().map(|t| t.command.clone()).collect();
        cmds.sort();
        assert_eq!(
            cmds,
            vec![
                "vite".to_string(),
                "vite build".to_string(),
                "vitest".to_string()
            ]
        );
    }

    #[test]
    fn npm_tasks_missing_scripts() {
        assert!(npm_tasks_from_str(r#"{"name":"foo"}"#).is_empty());
    }

    #[test]
    fn npm_tasks_malformed_json() {
        assert!(npm_tasks_from_str("{ not valid json").is_empty());
    }

    #[test]
    fn npm_tasks_non_string_script_skipped() {
        let tasks = npm_tasks_from_str(r#"{"scripts":{"dev":"vite","build":123}}"#);
        let names: Vec<String> = tasks.iter().map(|t| t.name.clone()).collect();
        assert_eq!(names, vec!["npm run dev".to_string()]);
    }

    #[test]
    fn make_tasks_parses_targets() {
        let tasks = make_tasks_from_str(
            "build:\n\tcargo build\n\ntest:\n\tcargo test\n.hidden:\n\techo hi\n",
        );
        let names: Vec<String> = tasks.iter().map(|t| t.name.clone()).collect();
        assert_eq!(
            names,
            vec!["make build".to_string(), "make test".to_string()]
        );
    }

    #[test]
    fn make_tasks_ignores_dot_and_directives() {
        let tasks = make_tasks_from_str(
            ".PHONY: all\n\t@echo\nall: build\n\t@echo done\ninclude config.mk\n",
        );
        let names: Vec<String> = tasks.iter().map(|t| t.name.clone()).collect();
        assert!(names.is_empty());
    }

    #[test]
    fn pytest_tasks_detected() {
        assert!(
            !pytest_tasks_from_str(r#"[tool.pytest.ini_options]\ntestpaths = ["tests"]"#)
                .is_empty()
        );
        assert!(!pytest_tasks_from_str("[project]\nname = \"foo\"\npytest = true").is_empty());
        assert!(pytest_tasks_from_str(r#"[project]\nname = "foo""#).is_empty());
    }

    #[test]
    fn pytest_tasks_malformed() {
        assert!(pytest_tasks_from_str("not toml [[[").is_empty());
    }

    #[test]
    fn cargo_tasks_skips_malformed_toml() {
        // `cargo_tasks` reads a path; test via a temp file with unique name.
        let path = std::env::temp_dir().join(format!("meow-cargo-{}.toml", std::process::id()));
        let _ = std::fs::write(&path, "not valid toml [[[");
        let tasks = cargo_tasks(&path);
        let _ = std::fs::remove_file(&path);
        assert!(tasks.is_empty());
    }

    #[test]
    fn cargo_tasks_emits_four() {
        let path = std::env::temp_dir().join(format!("meow-cargo2-{}.toml", std::process::id()));
        let _ = std::fs::write(&path, "[package]\nname = \"foo\"\nversion = \"0.1.0\"\n");
        let tasks = cargo_tasks(&path);
        let _ = std::fs::remove_file(&path);
        let names: Vec<String> = tasks.iter().map(|t| t.name.clone()).collect();
        assert_eq!(
            names,
            vec![
                "cargo check".to_string(),
                "cargo test".to_string(),
                "cargo build".to_string(),
                "cargo clippy".to_string(),
            ]
        );
    }
}
