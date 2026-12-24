//! Pure which-key chord hint catalog.
//!
//! Zero `gpui`/`meow-lsp`/`tokio` dependencies. Every hint maps to a real,
//! working binding in `crates/meow-engine/src/vim/` — no fake suggestions.
//! The UI layer renders the results in `crates/meow-ui/src/overlays_which_key.rs`.
//! Entry data lives in `which_key_data.rs`.

use crate::vim::PendingKey;
use crate::which_key_leader::{
    leader_b_entries, leader_entries, leader_f_entries, leader_t_entries,
};
use crate::which_key_misc::{
    comment_entries, find_entries, lbracket_entries, macro_play_entries, macro_record_entries,
    mark_jump_entries, mark_set_entries, operator_motion_entries, rbracket_entries,
    register_entries, replace_char_entries, text_object_entries,
};
use crate::which_key_motion::{big_z_entries, g_entries, gr_entries, z_entries};

/// A single which-key hint entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhichKeyEntry {
    /// The next key to press (e.g. `"w"`, `"gg"`, `"<Space>f"`).
    pub key: &'static str,
    /// Short plain-English description of what it does.
    pub desc: &'static str,
    /// `true` when this entry is a group header (press another key to see
    /// sub-bindings), `false` for a leaf action.
    pub is_group: bool,
}

/// A which-key menu for a pending chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhichKeyMenu {
    /// The active prefix (e.g. `"<Space>"`, `"g"`, `"z"`).
    pub prefix: String,
    /// The hint entries to display.
    pub entries: Vec<WhichKeyEntry>,
}

/// Build a `WhichKeyMenu` from the engine's current pending state and any
/// pending operator.
pub fn which_key_for_pending(pending: &PendingKey, operator: Option<&str>) -> Option<WhichKeyMenu> {
    match pending {
        PendingKey::Leader => Some(WhichKeyMenu {
            prefix: "<Space>".to_string(),
            entries: leader_entries(),
        }),
        PendingKey::LeaderF => Some(WhichKeyMenu {
            prefix: "<Space>f".to_string(),
            entries: leader_f_entries(),
        }),
        PendingKey::LeaderB => Some(WhichKeyMenu {
            prefix: "<Space>b".to_string(),
            entries: leader_b_entries(),
        }),
        PendingKey::LeaderT => Some(WhichKeyMenu {
            prefix: "<Space>t".to_string(),
            entries: leader_t_entries(),
        }),
        PendingKey::G => Some(WhichKeyMenu {
            prefix: "g".to_string(),
            entries: g_entries(),
        }),
        PendingKey::Gr => Some(WhichKeyMenu {
            prefix: "gr".to_string(),
            entries: gr_entries(),
        }),
        PendingKey::Z => Some(WhichKeyMenu {
            prefix: "z".to_string(),
            entries: z_entries(),
        }),
        PendingKey::BigZ => Some(WhichKeyMenu {
            prefix: "Z".to_string(),
            entries: big_z_entries(),
        }),
        PendingKey::LBracket => Some(WhichKeyMenu {
            prefix: "[".to_string(),
            entries: lbracket_entries(),
        }),
        PendingKey::RBracket => Some(WhichKeyMenu {
            prefix: "]".to_string(),
            entries: rbracket_entries(),
        }),
        PendingKey::Comment => Some(WhichKeyMenu {
            prefix: "gc".to_string(),
            entries: comment_entries(),
        }),
        PendingKey::MarkSet => Some(WhichKeyMenu {
            prefix: "m".to_string(),
            entries: mark_set_entries(),
        }),
        PendingKey::MarkJump => Some(WhichKeyMenu {
            prefix: "` / '".to_string(),
            entries: mark_jump_entries(),
        }),
        PendingKey::Find { .. } => Some(WhichKeyMenu {
            prefix: "f / F / t / T".to_string(),
            entries: find_entries(),
        }),
        PendingKey::ReplaceChar => Some(WhichKeyMenu {
            prefix: "r".to_string(),
            entries: replace_char_entries(),
        }),
        PendingKey::TextObject { inner } => Some(WhichKeyMenu {
            prefix: format!("{} object", if *inner { "inner" } else { "around" }),
            entries: text_object_entries(*inner),
        }),
        PendingKey::Register => Some(WhichKeyMenu {
            prefix: "\"".to_string(),
            entries: register_entries(),
        }),
        PendingKey::MacroRecord(reg) => Some(WhichKeyMenu {
            prefix: format!("q{reg}"),
            entries: macro_record_entries(*reg),
        }),
        PendingKey::MacroPlay => Some(WhichKeyMenu {
            prefix: "@".to_string(),
            entries: macro_play_entries(),
        }),
        PendingKey::None => {
            if let Some(op) = operator {
                let op_name = match op {
                    "d" => "delete",
                    "c" => "change",
                    "y" => "yank",
                    ">" => "indent",
                    "<" => "outdent",
                    _ => "operate",
                };
                return Some(WhichKeyMenu {
                    prefix: format!("{op_name} + motion"),
                    entries: operator_motion_entries(),
                });
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leader_menu_has_entries() {
        let menu = which_key_for_pending(&PendingKey::Leader, None).unwrap();
        assert_eq!(menu.prefix, "<Space>");
        assert!(!menu.entries.is_empty());
        assert!(menu.entries.iter().any(|e| e.key == "w"));
        assert!(menu.entries.iter().any(|e| e.key == "f" && e.is_group));
    }

    #[test]
    fn leader_f_menu() {
        let menu = which_key_for_pending(&PendingKey::LeaderF, None).unwrap();
        assert_eq!(menu.prefix, "<Space>f");
        assert!(menu.entries.iter().any(|e| e.key == "f"));
        assert!(menu.entries.iter().any(|e| e.key == "g"));
    }

    #[test]
    fn g_menu_has_definition() {
        let menu = which_key_for_pending(&PendingKey::G, None).unwrap();
        assert_eq!(menu.prefix, "g");
        assert!(
            menu.entries
                .iter()
                .any(|e| e.key == "d" && e.desc == "Go to definition")
        );
        assert!(
            menu.entries
                .iter()
                .any(|e| e.key == "g" && e.desc == "Top of file")
        );
    }

    #[test]
    fn z_menu_has_scroll() {
        let menu = which_key_for_pending(&PendingKey::Z, None).unwrap();
        assert_eq!(menu.prefix, "z");
        assert!(menu.entries.iter().any(|e| e.key == "z"));
        assert!(menu.entries.iter().any(|e| e.key == "t"));
        assert!(menu.entries.iter().any(|e| e.key == "b"));
    }

    #[test]
    fn big_z_menu() {
        let menu = which_key_for_pending(&PendingKey::BigZ, None).unwrap();
        assert_eq!(menu.prefix, "Z");
        assert!(menu.entries.iter().any(|e| e.key == "Z"));
        assert!(menu.entries.iter().any(|e| e.key == "Q"));
    }

    #[test]
    fn bracket_menus() {
        let lb = which_key_for_pending(&PendingKey::LBracket, None).unwrap();
        assert_eq!(lb.prefix, "[");
        assert!(lb.entries.iter().any(|e| e.key == "d"));

        let rb = which_key_for_pending(&PendingKey::RBracket, None).unwrap();
        assert_eq!(rb.prefix, "]");
        assert!(rb.entries.iter().any(|e| e.key == "d"));
    }

    #[test]
    fn text_object_menu() {
        let menu = which_key_for_pending(&PendingKey::TextObject { inner: true }, None).unwrap();
        assert_eq!(menu.prefix, "inner object");
        assert!(menu.entries.iter().any(|e| e.key == "w"));
        assert!(menu.entries.iter().any(|e| e.key == "\""));
    }

    #[test]
    fn none_with_operator() {
        let menu = which_key_for_pending(&PendingKey::None, Some("d")).unwrap();
        assert_eq!(menu.prefix, "delete + motion");
        assert!(menu.entries.iter().any(|e| e.key == "w"));
    }

    #[test]
    fn none_without_operator() {
        let menu = which_key_for_pending(&PendingKey::None, None);
        assert!(menu.is_none());
    }

    #[test]
    fn leader_b_menu() {
        let menu = which_key_for_pending(&PendingKey::LeaderB, None).unwrap();
        assert_eq!(menu.prefix, "<Space>b");
        assert!(menu.entries.iter().any(|e| e.key == "n"));
        assert!(menu.entries.iter().any(|e| e.key == "p"));
        assert!(menu.entries.iter().any(|e| e.key == "d"));
    }

    #[test]
    fn leader_t_menu() {
        let menu = which_key_for_pending(&PendingKey::LeaderT, None).unwrap();
        assert_eq!(menu.prefix, "<Space>t");
        assert!(menu.entries.iter().any(|e| e.key == "h"));
    }
}
