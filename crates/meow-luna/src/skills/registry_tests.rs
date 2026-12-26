//! Unit tests for `SkillRegistry` discovery, registration, and scoring.

use super::*;

#[test]
fn parses_frontmatter() {
    let raw = "---\nname: rust-audit\nversion: 0.1.0\nauthor: me\ndescription: Audit Rust code\ntags: security,audit\nglobs: crates/meow-luna/**\nenabled: true\n---\n\n# Body\n\nDo the thing.";
    let m = SkillManifest::parse(raw, SkillSource::Workspace).unwrap();
    assert_eq!(m.name, "rust-audit");
    assert_eq!(m.version, "0.1.0");
    assert_eq!(m.author, "me");
    assert_eq!(m.description, "Audit Rust code");
    assert_eq!(m.tags, vec!["security", "audit"]);
    assert_eq!(m.globs, vec!["crates/meow-luna/**"]);
    assert_eq!(m.body, "# Body\n\nDo the thing.");
    assert!(m.enabled);
}

#[test]
fn disabled_skill_parses() {
    let raw = "---\nname: disabled-skill\nenabled: false\n---\n\nbody";
    let m = SkillManifest::parse(raw, SkillSource::User).unwrap();
    assert!(!m.enabled);
}

#[test]
fn match_skills_scores_tags_and_globs() {
    let mut reg = SkillRegistry::new();
    reg.skills.insert(
        "rust-audit".to_string(),
        SkillManifest {
            name: "rust-audit".to_string(),
            version: "0.1.0".into(),
            author: "me".into(),
            description: "Audit Rust code for security".into(),
            tags: vec!["security".into(), "audit".into()],
            globs: vec!["crates/meow-luna/**".into()],
            body: "body".into(),
            source: SkillSource::Workspace,
            enabled: true,
        },
    );
    reg.skills.insert(
        "ui-skill".to_string(),
        SkillManifest {
            name: "ui-skill".to_string(),
            version: "0.1.0".into(),
            author: "me".into(),
            description: "UI stuff".into(),
            tags: vec!["ui".into()],
            globs: vec!["crates/meow-ui/**".into()],
            body: "body".into(),
            source: SkillSource::Workspace,
            enabled: true,
        },
    );
    let files: Vec<&std::path::Path> = vec![
        std::path::Path::new("crates/meow-luna/src/skills/schema.rs"),
        std::path::Path::new("crates/meow-luna/src/agents/mod.rs"),
    ];
    let matches = reg.match_skills("audit security rust code", &files);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].manifest.name, "rust-audit");
    assert!(matches[0].score > 0);
}

#[test]
fn disabled_skills_are_not_matched() {
    let mut reg = SkillRegistry::new();
    reg.skills.insert(
        "disabled".to_string(),
        SkillManifest {
            name: "disabled".to_string(),
            version: "0.1.0".into(),
            author: "me".into(),
            description: "disabled".into(),
            tags: vec![],
            globs: vec![],
            body: "body".into(),
            source: SkillSource::Workspace,
            enabled: false,
        },
    );
    assert!(reg.match_skills("disabled", &[]).is_empty());
}

#[test]
fn scans_nested_skill_md_and_register_remove() {
    let dir = std::env::temp_dir().join(format!("meow_skill_scan_{}", std::process::id()));
    let nested = dir.join("sample-skill");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(
        nested.join("SKILL.md"),
        "---\nname: sample-skill\ndescription: Nested skill\nenabled: true\n---\n\nbody",
    )
    .unwrap();
    let mut skills = HashMap::new();
    scan_skills_dir(&dir, SkillSource::User, &mut skills);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(skills.contains_key("sample-skill"));

    let mut reg = SkillRegistry { skills };
    reg.remove("sample-skill");
    assert!(reg.all().iter().all(|s| s.name != "sample-skill"));
    reg.register(SkillManifest {
        name: "added-skill".into(),
        version: "0.1.0".into(),
        author: "test".into(),
        description: "Added".into(),
        tags: vec![],
        globs: vec![],
        body: "body".into(),
        source: SkillSource::User,
        enabled: true,
    });
    assert!(reg.all().iter().any(|s| s.name == "added-skill"));
}
