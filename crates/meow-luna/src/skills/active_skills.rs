//! Build the `## Active Skills` system-prompt section from the enabled skills,
//! bounded to ~4 KB of body text so it never blows the context budget.
//!
//! Returns an empty string when no skills are enabled.

use crate::skills::registry::SkillRegistry;

/// Build the `## Active Skills` system-prompt section from the enabled skills,
/// bounded to ~4 KB of body text so it never blows the context budget.
///
/// Returns an empty string when no skills are enabled.
pub fn active_skills_section(skills: &SkillRegistry) -> String {
    let enabled = skills.enabled();
    if enabled.is_empty() {
        return String::new();
    }
    const BUDGET: usize = 4096;
    let mut out = String::new();
    out.push_str("## Active Skills\n");
    out.push_str(
        "The following skills are enabled. Apply their instructions as system-level \
         guidance when relevant to the user's request. Each skill's body is its \
         authoritative instruction set.\n\n",
    );
    let mut used = out.len();
    for m in &enabled {
        let entry = format!("### {}\n{}\n\n", m.name, m.body);
        if used + entry.len() > BUDGET {
            // Truncate the last entry on a valid UTF-8 char boundary.
            let remaining = BUDGET.saturating_sub(used);
            if remaining > 0 {
                let mut end = remaining.min(entry.len());
                while end > 0 && !entry.is_char_boundary(end) {
                    end -= 1;
                }
                out.push_str(&entry[..end]);
            }
            break;
        }
        out.push_str(&entry);
        used = out.len();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::schema::{SkillManifest, SkillSource};

    #[test]
    fn active_skills_section_truncates_on_utf8_boundary() {
        let mut reg = SkillRegistry::default();
        // Multi-byte UTF-8 repeating body pushing total size over 4 KB.
        let body = "é—→🚀".repeat(600);
        reg.register(SkillManifest {
            name: "utf8-heavy".to_string(),
            version: "0.1.0".to_string(),
            author: "test".to_string(),
            description: "UTF-8 truncation test".to_string(),
            tags: vec![],
            globs: vec![],
            body,
            source: SkillSource::User,
            enabled: true,
        });
        let section = active_skills_section(&reg);
        assert!(section.len() <= 4096);
        assert!(section.contains("## Active Skills"));
    }
}
