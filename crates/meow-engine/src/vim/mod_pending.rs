//! `pending_display` for the status bar — extracted from `vim/mod.rs`.

use super::{PendingKey, VimEngine};
use crate::which_key::which_key_for_pending;

impl VimEngine {
    /// Get a short display of any pending multi-key sequence (e.g. `d`, `g`,
    /// `<Space>`), for the status bar.
    pub fn pending_display(&self) -> Option<String> {
        let count = self.count.map(|c| c.to_string()).unwrap_or_default();
        let key: String = match self.pending {
            PendingKey::None => return None,
            PendingKey::G => "g".into(),
            PendingKey::Gr => "gr".into(),
            PendingKey::LBracket => "[".into(),
            PendingKey::RBracket => "]".into(),
            PendingKey::Find {
                forward: true,
                till: false,
                ..
            } => "f".into(),
            PendingKey::Find {
                forward: false,
                till: false,
                ..
            } => "F".into(),
            PendingKey::Find {
                forward: true,
                till: true,
                ..
            } => "t".into(),
            PendingKey::Find {
                forward: false,
                till: true,
                ..
            } => "T".into(),
            PendingKey::ReplaceChar => "r".into(),
            PendingKey::TextObject { inner: true } => "i".into(),
            PendingKey::TextObject { inner: false } => "a".into(),
            PendingKey::Register => "\"".into(),
            PendingKey::Comment => "gc".into(),
            PendingKey::MarkSet => "m".into(),
            PendingKey::MarkJump => "`".into(),
            PendingKey::Z => "z".into(),
            PendingKey::BigZ => "Z".into(),
            PendingKey::MacroRecord(reg) => format!("q{reg}"),
            PendingKey::MacroPlay => "@".into(),
            PendingKey::Leader => "<Space>".into(),
            PendingKey::LeaderF => "<Space>f".into(),
            PendingKey::LeaderB => "<Space>b".into(),
            PendingKey::LeaderT => "<Space>th".into(),
        };
        Some(format!("{count}{key}"))
    }

    /// Build the which-key hint menu for the current pending state, if any.
    pub fn which_key_menu(&self) -> Option<crate::which_key::WhichKeyMenu> {
        let operator = self.operator.map(|op| match op {
            super::Operator::Delete => "d",
            super::Operator::Change => "c",
            super::Operator::Yank => "y",
            super::Operator::Indent => ">",
            super::Operator::Outdent => "<",
        });
        which_key_for_pending(&self.pending, operator)
    }
}
