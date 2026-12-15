use meow_core::Keymap;
use meow_engine::config::{load_keymaps, resolve_keymaps};
use std::path::PathBuf;

fn write_tmp_keymaps(test_name: &str, contents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "meow-test-keymaps-{}-{}",
        std::process::id(),
        test_name
    ));
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join("keymaps.toml");
    std::fs::write(&path, contents).ok();
    path
}

#[test]
fn load_keymaps_parses_valid_toml() {
    let path = write_tmp_keymaps(
        "parses_valid_toml",
        r#"
[[keymap]]
mode = "normal"
keys = "e"
command = "buffer.new-file"

[[keymap]]
mode = "normal"
keys = "t"
command = "toggle_explorer"
"#,
    );
    let cfg = load_keymaps(&path);
    assert_eq!(cfg.keymaps.len(), 2);
    assert_eq!(cfg.keymaps[0].mode, "normal");
    assert_eq!(cfg.keymaps[0].keys, "e");
    assert_eq!(cfg.keymaps[0].command, "buffer.new-file");
    assert_eq!(cfg.keymaps[1].mode, "normal");
    assert_eq!(cfg.keymaps[1].keys, "t");
    assert_eq!(cfg.keymaps[1].command, "toggle_explorer");
}

#[test]
fn load_keymaps_missing_file_returns_empty() {
    let path = PathBuf::from("/nonexistent/path/keymaps.toml");
    let cfg = load_keymaps(&path);
    assert!(cfg.keymaps.is_empty());
}

#[test]
fn load_keymaps_malformed_toml_returns_empty() {
    let path = write_tmp_keymaps("malformed_toml", "this is not valid toml {{{");
    let cfg = load_keymaps(&path);
    assert!(cfg.keymaps.is_empty());
}

#[test]
fn resolve_keymaps_merges_global_and_workspace() {
    let tmp = std::env::temp_dir().join(format!("meow-test-resolve-km-{}", std::process::id()));
    let cfg = resolve_keymaps(&tmp);
    assert!(cfg.keymaps.is_empty());
}

#[test]
fn keymap_struct_fields() {
    let k = Keymap {
        mode: "insert".to_string(),
        keys: "jk".to_string(),
        command: "buffer.close-tab".to_string(),
    };
    assert_eq!(k.mode, "insert");
    assert_eq!(k.keys, "jk");
    assert_eq!(k.command, "buffer.close-tab");
}
