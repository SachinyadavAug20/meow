//! Which-key hint entry data for miscellaneous pending keys.
//!
//! Extracted from `which_key_data.rs` to stay under the LOC cap.

use crate::which_key::WhichKeyEntry;

/// Entries for `PendingKey::LBracket` (`[`).
pub(crate) fn lbracket_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "d",
        desc: "Previous diagnostic",
        is_group: false,
    }]
}

/// Entries for `PendingKey::RBracket` (`]`).
pub(crate) fn rbracket_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "d",
        desc: "Next diagnostic",
        is_group: false,
    }]
}

/// Entries for `PendingKey::Comment` (`gc`).
pub(crate) fn comment_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "c",
            desc: "Toggle comment line",
            is_group: false,
        },
        WhichKeyEntry {
            key: "<motion>",
            desc: "Toggle comment over motion",
            is_group: false,
        },
    ]
}

/// Entries for `PendingKey::MarkSet` (`m`).
pub(crate) fn mark_set_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "a-z",
        desc: "Set a local mark",
        is_group: false,
    }]
}

/// Entries for `PendingKey::MarkJump` (`` ` `` / `'`).
pub(crate) fn mark_jump_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "a-z",
        desc: "Jump to a local mark",
        is_group: false,
    }]
}

/// Entries for `PendingKey::Find` (`f`/`F`/`t`/`T`).
pub(crate) fn find_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "<char>",
        desc: "Find target character",
        is_group: false,
    }]
}

/// Entries for `PendingKey::ReplaceChar` (`r`).
pub(crate) fn replace_char_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "<char>",
        desc: "Replace character under cursor",
        is_group: false,
    }]
}

/// Entries for `PendingKey::TextObject` (`i`/`a`).
pub(crate) fn text_object_entries(inner: bool) -> Vec<WhichKeyEntry> {
    let _ = inner;
    vec![
        WhichKeyEntry {
            key: "w",
            desc: "Word",
            is_group: false,
        },
        WhichKeyEntry {
            key: "\"",
            desc: "Double-quoted string",
            is_group: false,
        },
        WhichKeyEntry {
            key: "'",
            desc: "Single-quoted string",
            is_group: false,
        },
        WhichKeyEntry {
            key: "(",
            desc: "Parentheses",
            is_group: false,
        },
        WhichKeyEntry {
            key: ")",
            desc: "Parentheses",
            is_group: false,
        },
        WhichKeyEntry {
            key: "[",
            desc: "Brackets",
            is_group: false,
        },
        WhichKeyEntry {
            key: "]",
            desc: "Brackets",
            is_group: false,
        },
        WhichKeyEntry {
            key: "{",
            desc: "Braces",
            is_group: false,
        },
        WhichKeyEntry {
            key: "}",
            desc: "Braces",
            is_group: false,
        },
        WhichKeyEntry {
            key: "<",
            desc: "Angle brackets",
            is_group: false,
        },
        WhichKeyEntry {
            key: ">",
            desc: "Angle brackets",
            is_group: false,
        },
    ]
}

/// Entries for `PendingKey::Register` (`"`).
pub(crate) fn register_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "a-z / 0 / _ / + / *",
        desc: "Select a register",
        is_group: false,
    }]
}

/// Entries for `PendingKey::MacroRecord` (`q<char>`).
pub(crate) fn macro_record_entries(_reg: char) -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "<char>",
        desc: "Record macro into register",
        is_group: false,
    }]
}

/// Entries for `PendingKey::MacroPlay` (`@`).
pub(crate) fn macro_play_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "<char>",
        desc: "Replay macro from register",
        is_group: false,
    }]
}

/// Entries for `PendingKey::None` with a pending operator.
pub(crate) fn operator_motion_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "w",
            desc: "Word forward",
            is_group: false,
        },
        WhichKeyEntry {
            key: "e",
            desc: "Word end",
            is_group: false,
        },
        WhichKeyEntry {
            key: "b",
            desc: "Word backward",
            is_group: false,
        },
        WhichKeyEntry {
            key: "$",
            desc: "Line end",
            is_group: false,
        },
        WhichKeyEntry {
            key: "0",
            desc: "Line start",
            is_group: false,
        },
        WhichKeyEntry {
            key: "G",
            desc: "Document end",
            is_group: false,
        },
        WhichKeyEntry {
            key: "iw / i\" / i(",
            desc: "Inner text object",
            is_group: false,
        },
    ]
}
