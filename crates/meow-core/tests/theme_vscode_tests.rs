use meow_core::theme::ThemeKind;
use meow_core::theme_vscode::parse_vscode_theme;

#[test]
fn strips_comments_and_trailing_commas() {
    let input = r##"{
        // this is a comment
        "name": "test",  // inline comment
        "colors": {
            "editor.background": "#1e1e1e",
        }
    }"##;
    let def = parse_vscode_theme(input).expect("should parse");
    assert_eq!(def.id, "test");
    assert_eq!(def.bg_app, 0x1e1e1e);
}

#[test]
fn detects_dark_from_background() {
    let input = r##"{
        "name": "dark test",
        "colors": {
            "editor.background": "#1e1e1e",
            "editor.foreground": "#ffffff"
        }
    }"##;
    let def = parse_vscode_theme(input).expect("should parse");
    assert_eq!(def.kind, ThemeKind::Dark);
}

#[test]
fn detects_light_from_background() {
    let input = r##"{
        "name": "light test",
        "colors": {
            "editor.background": "#ffffff",
            "editor.foreground": "#000000"
        }
    }"##;
    let def = parse_vscode_theme(input).expect("should parse");
    assert_eq!(def.kind, ThemeKind::Light);
}

#[test]
fn maps_token_colors() {
    let input = r##"{
        "name": "token test",
        "colors": {
            "editor.background": "#1e1e1e",
            "editor.foreground": "#ffffff"
        },
        "tokenColors": [
            {
                "scope": "comment",
                "settings": { "foreground": "#6a9955" }
            },
            {
                "scope": "keyword",
                "settings": { "foreground": "#569cd6" }
            }
        ]
    }"##;
    let def = parse_vscode_theme(input).expect("should parse");
    assert_eq!(def.syn_comment, 0x6a9955);
    assert_eq!(def.syn_keyword, 0x569cd6);
}

#[test]
fn derives_id_from_name() {
    let input = r##"{
        "name": "My Custom Theme",
        "colors": {
            "editor.background": "#1e1e1e",
            "editor.foreground": "#ffffff"
        }
    }"##;
    let def = parse_vscode_theme(input).expect("should parse");
    assert_eq!(def.id, "my-custom-theme");
}
