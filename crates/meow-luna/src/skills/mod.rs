//! Skill registry & marketplace for Luna.
//!
//! Discovers `SKILL.md` manifests (YAML frontmatter + Markdown body) from
//! `.agents/skills/` (workspace) and `~/.config/meow/skills/` (user), matches
//! them deterministically to prompts + active files, and offers a marketplace
//! for search / install / uninstall / export.
//!
//! Pure `std` + `ureq` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

pub mod active_skills;
pub mod glob;
pub mod marketplace;
pub mod registry;
pub mod schema;

pub use active_skills::active_skills_section;
pub use marketplace::{CatalogEntry, Marketplace, MarketplaceError, MarketplaceSearch};
pub use registry::SkillRegistry;
pub use schema::{SkillManifest, SkillMatch, SkillSource};
