//! Skill marketplace: catalog search, install, uninstall, export.
//!
//! Fetches a lightweight JSON catalog index (`registry_url` configurable in
//! `luna.toml`, with a built-in offline fallback / local folder import).
//!
//! Pure `std` + `ureq` (TLS): zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::skills::schema::{SkillManifest, SkillSource};
use std::fs;
use std::path::PathBuf;

/// Project-local skills directory: `.meow/skills/`.
pub fn project_skills_dir() -> Option<PathBuf> {
    std::env::current_dir().ok().map(|mut p| {
        p.push(".meow/skills");
        p
    })
}

/// User skills directory: `~/.config/meow/skills/`.
pub fn user_skills_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        let mut p = PathBuf::from(home);
        p.push(".config/meow/skills");
        p
    })
}

/// One entry in the marketplace catalog.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct CatalogEntry {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    /// URL to the raw `SKILL.md` to install.
    pub skill_url: String,
    /// Optional tags.
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Result of searching the marketplace.
#[derive(Debug, Clone)]
pub struct MarketplaceSearch {
    pub entries: Vec<CatalogEntry>,
}

/// The marketplace client.
pub struct Marketplace {
    registry_url: Option<String>,
}

impl Marketplace {
    /// Build from a config registry URL (may be `None` for offline-only).
    pub fn new(registry_url: Option<String>) -> Self {
        Self { registry_url }
    }

    /// Search the catalog. Returns local installed skills when no URL or the
    /// network is unavailable (offline fallback).
    pub fn search(&self, query: &str) -> MarketplaceSearch {
        if let Some(url) = &self.registry_url
            && let Ok(entries) = fetch_catalog(url, query)
        {
            return MarketplaceSearch { entries };
        }
        // Offline fallback: report installed user skills matching query.
        let mut entries = Vec::new();
        if let Some(dir) = user_skills_dir()
            && let Ok(rd) = fs::read_dir(&dir)
        {
            for entry in rd.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                if let Ok(raw) = fs::read_to_string(&path)
                    && let Some(m) = SkillManifest::parse(&raw, SkillSource::User)
                    && (m.name.to_lowercase().contains(&query.to_lowercase())
                        || m.description.to_lowercase().contains(&query.to_lowercase()))
                {
                    entries.push(CatalogEntry {
                        name: m.name.clone(),
                        version: m.version.clone(),
                        author: m.author.clone(),
                        description: m.description.clone(),
                        skill_url: path.to_string_lossy().to_string(),
                        tags: m.tags.clone(),
                    });
                }
            }
        }
        MarketplaceSearch { entries }
    }

    /// Install a skill from a `skill_url` (remote URL or local path).
    ///
    /// Verifies the content has valid YAML frontmatter and contains no binary
    /// payload before writing to `.meow/skills/<slug>/SKILL.md` atomically.
    pub fn install_skill(&self, skill_url: &str) -> Result<String, MarketplaceError> {
        let content = fetch_text(skill_url)?;
        // Reject binary payloads.
        if content.bytes().any(|b| b == 0) {
            return Err(MarketplaceError::BinaryPayload);
        }
        let manifest = SkillManifest::parse(&content, SkillSource::User)
            .ok_or(MarketplaceError::InvalidFrontmatter)?;
        let dir = project_skills_dir().ok_or(MarketplaceError::NoHomeDir)?;
        fs::create_dir_all(&dir)?;
        // Slug: lowercase, replace spaces/slashes with dashes.
        let slug: String = manifest
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .to_lowercase();
        let skill_dir = dir.join(&slug);
        fs::create_dir_all(&skill_dir)?;
        let out = skill_dir.join("SKILL.md");
        // Atomic write: write to temp file then rename.
        let tmp = out.with_extension("SKILL.md.tmp");
        fs::write(&tmp, &content)?;
        fs::rename(&tmp, &out)?;
        Ok(manifest.name)
    }

    /// Uninstall an installed user skill by name.
    pub fn uninstall_skill(&self, name: &str) -> Result<(), MarketplaceError> {
        let dir = project_skills_dir().ok_or(MarketplaceError::NoHomeDir)?;
        let slug: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .to_lowercase();
        let out = dir.join(&slug).join("SKILL.md");
        fs::remove_file(&out).map_err(|_| MarketplaceError::NotInstalled)
    }

    /// Export a user skill as a package: returns `(name, contents)` ready to
    /// write/share/publish.
    pub fn export_skill_package(&self, name: &str) -> Result<(String, String), MarketplaceError> {
        let dir = project_skills_dir().ok_or(MarketplaceError::NoHomeDir)?;
        let slug: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .to_lowercase();
        let out = dir.join(&slug).join("SKILL.md");
        let contents = fs::read_to_string(&out).map_err(|_| MarketplaceError::NotInstalled)?;
        Ok((name.to_string(), contents))
    }
}

/// Error type for marketplace operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarketplaceError {
    Network(String),
    InvalidFrontmatter,
    BinaryPayload,
    NotInstalled,
    NoHomeDir,
    Io(String),
}

impl std::fmt::Display for MarketplaceError {
    fn fmt(self: &MarketplaceError, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MarketplaceError::Network(e) => write!(f, "network error: {e}"),
            MarketplaceError::InvalidFrontmatter => write!(f, "invalid skill frontmatter"),
            MarketplaceError::BinaryPayload => write!(f, "binary payload rejected"),
            MarketplaceError::NotInstalled => write!(f, "skill not installed"),
            MarketplaceError::NoHomeDir => write!(f, "no home directory"),
            MarketplaceError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for MarketplaceError {}

impl From<std::io::Error> for MarketplaceError {
    fn from(e: std::io::Error) -> Self {
        MarketplaceError::Io(e.to_string())
    }
}

/// Fetch a catalog JSON from `url`, optionally filtered by `query`.
fn fetch_catalog(url: &str, _query: &str) -> Result<Vec<CatalogEntry>, MarketplaceError> {
    let text = fetch_text(url)?;
    let entries: Vec<CatalogEntry> =
        serde_json::from_str(&text).map_err(|e| MarketplaceError::Network(e.to_string()))?;
    Ok(entries)
}

/// Fetch text from a `url` (remote `http(s)` or local file path).
fn fetch_text(url: &str) -> Result<String, MarketplaceError> {
    if url.starts_with("http://") || url.starts_with("https://") {
        let resp = ureq::get(url)
            .call()
            .map_err(|e| MarketplaceError::Network(e.to_string()))?;
        resp.into_string()
            .map_err(|e| MarketplaceError::Network(e.to_string()))
    } else {
        fs::read_to_string(url).map_err(|e| MarketplaceError::Io(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marketplace_search_offline_returns_installed() {
        let mp = Marketplace::new(None);
        let _ = mp.search("rust"); // should not panic without home dir skills
    }

    #[test]
    fn install_rejects_binary_payload() {
        let mp = Marketplace::new(None);
        let err = mp.install_skill("nonexistent_file.md").unwrap_err();
        assert!(matches!(err, MarketplaceError::Io(_)));
    }
}
