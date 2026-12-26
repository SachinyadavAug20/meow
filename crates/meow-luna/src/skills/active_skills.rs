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
            // Truncate the last entry to fit the budget.
            let remaining = BUDGET.saturating_sub(used);
            if remaining > 0 {
                out.push_str(&entry[..remaining.min(entry.len())]);
            }
            break;
        }
        out.push_str(&entry);
        used = out.len();
    }
    out
}
