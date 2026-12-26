//! Skill registry: auto-discovery and deterministic matching.
//!
//! Discovers skills from `.agents/skills/` (workspace), `.meow/skills/`
//! (project-local user skills), and `~/.config/meow/skills/` (user).
//! Matches skills to a prompt + active files using explicit tag / glob /
//! keyword scoring — no LLM guessing required.

use crate::skills::schema::{SkillManifest, SkillMatch, SkillSource};
use std::collections::HashMap;
use std::path::PathBuf;

/// Default discovery roots.
fn workspace_skills_dir() -> Option<PathBuf> {
    std::env::current_dir().ok().map(|mut p| {
        p.push(".agents/skills");
        p
    })
}
/// Project-local user skills directory: `.meow/skills/` inside the cwd.
fn project_skills_dir() -> Option<PathBuf> {
    std::env::current_dir().ok().map(|mut p| {
        p.push(".meow/skills");
        p
    })
}
fn user_skills_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        let mut p = PathBuf::from(home);
        p.push(".config/meow/skills");
        p
    })
}

/// The skill registry owns discovered manifests and matches them to requests.
pub struct SkillRegistry {
    skills: HashMap<String, SkillManifest>,
}

impl Default for SkillRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SkillRegistry {
    /// Build a registry by scanning workspace + user skills dirs.
    pub fn new() -> Self {
        let mut skills = HashMap::new();
        for dir in [
            workspace_skills_dir(),
            project_skills_dir(),
            user_skills_dir(),
        ]
        .into_iter()
        .flatten()
        {
            scan_skills_dir(&dir, source_for(&dir), &mut skills);
        }
        Self { skills }
    }

    /// Register or update a skill manifest and persist enabled state.
    pub fn register(&mut self, manifest: SkillManifest) {
        self.skills.insert(manifest.name.clone(), manifest);
        self.save_state();
    }

    /// Remove a skill from the in-memory registry and persist state.
    pub fn remove(&mut self, name: &str) {
        if self.skills.remove(name).is_some() {
            self.save_state();
        }
    }

    /// Load persisted enabled/disabled state and apply it to discovered skills.
    /// Called after `new()` so on-disk preferences survive registry rebuilds.
    pub fn with_loaded_state(mut self) -> Self {
        self.load_state();
        self
    }

    /// All enabled skills.
    pub fn enabled(&self) -> Vec<&SkillManifest> {
        self.skills.values().filter(|s| s.enabled).collect()
    }

    /// All skills (including disabled).
    pub fn all(&self) -> Vec<&SkillManifest> {
        self.skills.values().collect()
    }

    /// Enable / disable a skill by name. Persists the change to disk.
    pub fn set_enabled(&mut self, name: &str, enabled: bool) {
        if let Some(m) = self.skills.get_mut(name) {
            m.enabled = enabled;
            self.save_state();
        }
    }

    /// Path to the skills state file: `.meow/skills_state.json`.
    pub fn skills_state_path() -> Option<PathBuf> {
        std::env::current_dir().ok().map(|mut p| {
            p.push(".meow/skills_state.json");
            p
        })
    }

    /// Persist enabled/disabled state to `.meow/skills_state.json`.
    pub fn save_state(&self) {
        let Some(path) = Self::skills_state_path() else {
            return;
        };
        let state: Vec<(String, bool)> = self
            .skills
            .iter()
            .map(|(name, m)| (name.clone(), m.enabled))
            .collect();
        if let Ok(json) = serde_json::to_string(&state) {
            let _ = std::fs::create_dir_all(path.parent().unwrap());
            let _ = std::fs::write(&path, json);
        }
    }

    /// Load enabled/disabled state from `.meow/skills_state.json` and apply
    /// it to the discovered skills. Returns `true` if state was loaded.
    pub fn load_state(&mut self) -> bool {
        let Some(path) = Self::skills_state_path() else {
            return false;
        };
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return false;
        };
        let Ok(state): Result<Vec<(String, bool)>, _> = serde_json::from_str(&raw) else {
            return false;
        };
        for (name, enabled) in state {
            if let Some(m) = self.skills.get_mut(&name) {
                m.enabled = enabled;
            }
        }
        true
    }

    /// Match skills against a prompt + active file paths, scored deterministically.
    ///
    /// Scoring:
    ///   +3 per tag keyword found in prompt
    ///   +2 per glob matched by an active file
    ///   +1 per prompt word found in description / name
    ///
    /// Returns matches sorted by score descending, `enabled` only.
    pub fn match_skills(&self, prompt: &str, active_files: &[&std::path::Path]) -> Vec<SkillMatch> {
        let prompt_lc = prompt.to_lowercase();
        let prompt_words: Vec<&str> = prompt_lc
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 2)
            .collect();
        let mut matches = Vec::new();
        for m in self.enabled() {
            let mut score = 0u32;
            // Tag matches.
            for tag in &m.tags {
                if prompt_lc.contains(&tag.to_lowercase()) {
                    score += 3;
                }
            }
            // Glob matches against active files.
            for glob in &m.globs {
                if active_files
                    .iter()
                    .any(|p| crate::skills::glob::glob_matches(glob, p))
                {
                    score += 2;
                }
            }
            // Keyword matches in name / description.
            let haystack = format!("{} {}", m.name, m.description).to_lowercase();
            for w in &prompt_words {
                if haystack.contains(*w) {
                    score += 1;
                }
            }
            if score > 0 {
                matches.push(SkillMatch {
                    manifest: m.clone(),
                    score,
                });
            }
        }
        matches.sort_by_key(|m| std::cmp::Reverse(m.score));
        matches
    }
}

fn scan_skills_dir(
    dir: &std::path::Path,
    source: SkillSource,
    skills: &mut HashMap<String, SkillManifest>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
            let fallback = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            load_skill_file(&path, &fallback, &source, skills);
        } else if path.is_dir() {
            let skill_md = path.join("SKILL.md");
            if skill_md.is_file() {
                let fallback = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                load_skill_file(&skill_md, &fallback, &source, skills);
            }
        }
    }
}

fn load_skill_file(
    path: &std::path::Path,
    fallback_name: &str,
    source: &SkillSource,
    skills: &mut HashMap<String, SkillManifest>,
) {
    if let Ok(raw) = std::fs::read_to_string(path)
        && let Some(mut m) = SkillManifest::parse(&raw, source.clone())
    {
        if m.name.is_empty() {
            m.name = fallback_name.to_string();
        }
        skills.insert(m.name.clone(), m);
    }
}

fn source_for(dir: &std::path::Path) -> SkillSource {
    if dir.to_string_lossy().contains(".agents/skills") {
        SkillSource::Workspace
    } else {
        SkillSource::User
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
