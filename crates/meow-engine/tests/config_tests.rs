use meow_core::config::{AppConfig, merge};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("meow_cfg_test_{}", name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, contents).unwrap();
}

#[test]
fn defaults_have_concrete_values() {
    let d = AppConfig::defaults();
    assert_eq!(
        d.theme.as_ref().unwrap().theme.as_deref(),
        Some("meow-corporate-dark")
    );
    assert_eq!(d.font.as_ref().unwrap().font_size, Some(14.0));
    assert_eq!(d.font.as_ref().unwrap().line_height, Some(1.55));
    assert!(d.editor.as_ref().unwrap().wrap.unwrap());
    assert!(!d.editor.as_ref().unwrap().minimap.unwrap());
}

#[test]
fn layered_precedence_workspace_beats_global_beats_default() {
    let global_dir = temp_dir("global");
    write(
        &global_dir.join("meow/config.toml"),
        r#"
[font]
font_size = 18.0
[theme]
theme = "one-dark-pro"
"#,
    );

    let workspace_dir = temp_dir("workspace");
    fs::create_dir_all(workspace_dir.join(".meow")).unwrap();
    write(
        &workspace_dir.join(".meow/config.toml"),
        r#"
[editor]
wrap = false
[font]
line_height = 1.2
"#,
    );

    // Build merged config manually to test layering (avoids HOME/env dependence).
    let defaults = AppConfig::defaults();
    let global: AppConfig =
        toml::from_str(&fs::read_to_string(global_dir.join("meow/config.toml")).unwrap()).unwrap();
    let merged_global = merge(&defaults, &global);
    let workspace: AppConfig =
        toml::from_str(&fs::read_to_string(workspace_dir.join(".meow/config.toml")).unwrap())
            .unwrap();
    let final_cfg = merge(&merged_global, &workspace);

    // Workspace wins for wrap.
    assert_eq!(final_cfg.editor.as_ref().unwrap().wrap, Some(false));
    // Global font_size survives (workspace didn't override it).
    assert_eq!(final_cfg.font.as_ref().unwrap().font_size, Some(18.0));
    // Workspace line_height overrides default.
    assert_eq!(final_cfg.font.as_ref().unwrap().line_height, Some(1.2));
    // Global theme survives (workspace didn't override theme).
    assert_eq!(
        final_cfg.theme.as_ref().unwrap().theme.as_deref(),
        Some("one-dark-pro")
    );
}

#[test]
fn malformed_toml_falls_back_to_defaults_without_panic() {
    let dir = temp_dir("malformed");
    fs::create_dir_all(dir.join("meow")).unwrap();
    write(
        &dir.join("meow/config.toml"),
        "this is = not = valid toml [[[",
    );
    let cfg = load_global_config_override(&dir);
    // Must not panic and must yield defaults.
    assert_eq!(
        cfg.theme.as_ref().unwrap().theme.as_deref(),
        Some("meow-corporate-dark")
    );
    assert_eq!(cfg.font.as_ref().unwrap().font_size, Some(14.0));
}

fn load_global_config_override(dir: &Path) -> AppConfig {
    // load_global_config reads XDG_CONFIG_HOME/meow/config.toml; to test the
    // malformed path deterministically we replicate the layer using a temp dir.
    let defaults = AppConfig::defaults();
    let contents = fs::read_to_string(dir.join("meow/config.toml"));
    let global = match contents {
        Ok(c) => toml::from_str::<AppConfig>(&c).unwrap_or_default(),
        Err(_) => AppConfig::defaults(),
    };
    merge(&defaults, &global)
}

#[test]
fn custom_theme_toml_deserializes() {
    let toml_text = r#"
id = "my-custom"
name = "My Custom"
kind = "dark"
description = "A custom theme."
bg_app = 0x11111b
bg_panel = 0x181825
bg_rail = 0x181825
bg_sidebar = 0x181825
bg_elevated = 0x313244
bg_hover = 0x45475a
bg_active = 0x585b70
bg_selection = 0x45475a
bg_cursor_line = 0x1e1e2e
bg_search_match = 0x45475a
border_subtle = 0x292d3e
border_active = 0x89b4fa
indent_guide = 0x292d3e
fg_primary = 0xcdd6f4
fg_secondary = 0xbac2de
fg_muted = 0x6c7086
fg_line_number = 0x6c7086
fg_line_number_active = 0xcdd6f4
accent = 0x89b4fa
cursor = 0xcba6f7
cursor_text = 0x11111b
mode_normal = 0x89b4fa
mode_insert = 0xa6e3a1
mode_visual = 0x89b4fa
mode_command = 0xfab387
status_git = 0x89b4fa
error = 0xf38ba8
warning = 0xfab387
success = 0xa6e3a1
syn_keyword = 0x89b4fa
syn_string = 0xa6e3a1
syn_comment = 0x6c7086
syn_function = 0x89b4fa
syn_type = 0x89b4fa
syn_number = 0xfab387
syn_operator = 0x89b4fa
syn_variable = 0xcdd6f4
syn_constant = 0xfab387
syn_punctuation = 0xcdd6f4
syn_attribute = 0xcba6f7
code_font = "JetBrainsMono Nerd Font"
ui_font = "Inter"
"#;
    let def: meow_core::theme::ThemeDef = toml::from_str(toml_text).unwrap();
    assert_eq!(def.id, "my-custom");
    assert_eq!(def.name, "My Custom");
    assert_eq!(def.accent, 0x89b4fa);
    assert_eq!(def.syn_keyword, 0x89b4fa);
}

#[test]
fn meow_ignore_filters_file_tree() {
    let root = temp_dir("ignore");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("node_modules")).unwrap();
    write(&root.join("main.rs"), "fn main() {}\n");
    write(&root.join("src/lib.rs"), "pub fn lib() {}\n");
    write(&root.join("node_modules/pkg/index.js"), "console.log(1);\n");
    write(&root.join("app.log"), "log\n");
    write(&root.join(".meow/ignore"), "node_modules\n*.log\n");

    let mut ws = meow_engine::workspace::Workspace::new();
    ws.root_dir = Some(root.clone());
    ws.build_file_tree();

    let names: Vec<String> = ws
        .file_tree
        .iter()
        .flat_map(|e| collect_names(&root, e))
        .collect();
    assert!(names.iter().any(|n| n.ends_with("main.rs")));
    assert!(names.iter().any(|n| n.ends_with("lib.rs")));
    assert!(!names.iter().any(|n| n.contains("node_modules")));
    assert!(!names.iter().any(|n| n.ends_with("app.log")));
}

fn collect_names(root: &Path, entry: &meow_engine::workspace::FileEntry) -> Vec<String> {
    let mut out = Vec::new();
    let rel = entry.path.strip_prefix(root).unwrap_or(&entry.path);
    out.push(rel.to_string_lossy().to_string());
    for child in &entry.children {
        out.extend(collect_names(root, child));
    }
    out
}

#[test]
fn write_config_writes_atomically_and_creates_parents() {
    use meow_engine::config::write_config;

    let root = temp_dir("atomic");
    let target = root.join("nested").join("dir").join("config.toml");

    // Parent directories do not exist yet; write_config must create them.
    let result = write_config(&target, "[theme]\ntheme = \"meow-corporate-dark\"\n");
    assert!(result.is_ok(), "write_config should succeed: {result:?}");

    // The target file now exists with the full contents (no partial write).
    let contents = fs::read_to_string(&target).expect("target file should exist");
    assert_eq!(contents, "[theme]\ntheme = \"meow-corporate-dark\"\n");

    // No stray temp file should remain next to the target.
    let mut tmp_found = false;
    if let Some(dir) = target.parent() {
        for entry in fs::read_dir(dir).expect("parent dir readable") {
            let name = entry.expect("entry readable").file_name();
            if name.to_string_lossy().contains(".tmp") {
                tmp_found = true;
            }
        }
    }
    assert!(!tmp_found, "no temp file should remain after atomic write");
}
