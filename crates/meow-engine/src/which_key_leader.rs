//! Which-key hint entry data for leader prefixes.
//!
//! Extracted from `which_key_data.rs` to stay under the LOC cap.

use crate::which_key::WhichKeyEntry;

/// Entries for `PendingKey::Leader` (`<Space>`).
pub(crate) fn leader_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "e",
            desc: "Open file explorer",
            is_group: false,
        },
        WhichKeyEntry {
            key: "f",
            desc: "File / grep (sub-menu)",
            is_group: true,
        },
        WhichKeyEntry {
            key: "g",
            desc: "Live grep",
            is_group: false,
        },
        WhichKeyEntry {
            key: "t",
            desc: "Theme (sub-menu)",
            is_group: true,
        },
        WhichKeyEntry {
            key: "w",
            desc: "Save buffer",
            is_group: false,
        },
        WhichKeyEntry {
            key: "q",
            desc: "Quit editor",
            is_group: false,
        },
        WhichKeyEntry {
            key: "b",
            desc: "Buffer (sub-menu)",
            is_group: true,
        },
    ]
}

/// Entries for `PendingKey::LeaderF` (`<Space>f`).
pub(crate) fn leader_f_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "f",
            desc: "Fuzzy file finder",
            is_group: false,
        },
        WhichKeyEntry {
            key: "g",
            desc: "Live project grep",
            is_group: false,
        },
    ]
}

/// Entries for `PendingKey::LeaderB` (`<Space>b`).
pub(crate) fn leader_b_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "n",
            desc: "Next buffer",
            is_group: false,
        },
        WhichKeyEntry {
            key: "p",
            desc: "Previous buffer",
            is_group: false,
        },
        WhichKeyEntry {
            key: "d",
            desc: "Close buffer",
            is_group: false,
        },
    ]
}

/// Entries for `PendingKey::LeaderT` (`<Space>t`).
pub(crate) fn leader_t_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "h",
        desc: "Open Theme Picker",
        is_group: false,
    }]
}
