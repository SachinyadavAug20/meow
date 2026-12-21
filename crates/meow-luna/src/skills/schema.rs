//! Skill manifest schema.
//!
//! A `SkillManifest` is parsed from YAML frontmatter (`--- ... ---`) followed by
//! a Markdown body, the same shape used by `.agents/skills/*/SKILL.md` and
//! `~/.config/meow/skills/*/SKILL.md`.
//!
//! Pure Rust with zero GUI dependencies: no `gpui`, `tokio`, `rmpv`, `nvim`.
//! Frontmatter is parsed with a small hand-rolled line parser so no YAML crate
//! is required.

use serde::{Deserialize, Serialize};

/// Where a skill came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillSource {
    /// Ships with meow in `.agents/skills/`.
    Workspace,
    /// User-installed in `~/.config/meow/skills/`.
    User,
    /// Downloaded from a skill marketplace URL.
    Marketplace { url: String },
}

/// A parsed skill manifest: YAML frontmatter + Markdown body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillManifest {
    /// Short skill name (e.g. `rust-audit`, `prompt-proxy`).
    pub name: String,
    /// Semantic version.
    #[serde(default)]
    pub version: String,
    /// Author / publisher.
    pub author: String,
    /// Human-readable description.
    pub description: String,
    /// Tags for matching (`security`, `audit`, `luna`, …).
    #[serde(default)]
    pub tags: Vec<String>,
    /// File globs this skill applies to (e.g. `crates/meow-luna/**`).
    #[serde(default)]
    pub globs: Vec<String>,
    /// Markdown body: instructions rendered to the LLM.
    pub body: String,
    /// Where the skill came from.
    pub source: SkillSource,
    /// Whether the skill is currently enabled.
    #[serde(default)]
    pub enabled: bool,
}

impl SkillManifest {
    /// Parse frontmatter + body from raw `SKILL.md` text.
    ///
    /// Returns `None` when the text does not begin with a valid `---`
    /// frontmatter block or the frontmatter is missing required fields.
    pub fn parse(raw: &str, source: SkillSource) -> Option<Self> {
        let rest = raw.strip_prefix("---\n")?;
        let (fm, body) = rest.split_once("\n---\n")?;
        let fields: Vec<(&str, &str)> = fm
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                let (_key, val) = trimmed.split_once(':')?;
                Some((trimmed.split(':').next()?.trim(), val.trim()))
            })
            .collect();
        let get = |key: &str| -> Option<String> {
            fields
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
        };
        let list = |key: &str| -> Vec<String> {
            get(key)
                .map(|v| {
                    v.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        };
        Some(Self {
            name: get("name")?,
            version: get("version").unwrap_or_default(),
            author: get("author").unwrap_or_default(),
            description: get("description").unwrap_or_default(),
            tags: list("tags"),
            globs: list("globs"),
            body: body.trim_start().to_string(),
            source,
            enabled: get("enabled").as_deref() == Some("true"),
        })
    }
}

/// Matched skill with a relevance score for display / sorting.
#[derive(Debug, Clone)]
pub struct SkillMatch {
    pub manifest: SkillManifest,
    /// Higher = more relevant.
    pub score: u32,
}
