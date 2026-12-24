//! Which-key hint entry data for `g`, `z`, `Z` prefixes.
//!
//! Extracted from `which_key_data.rs` to stay under the LOC cap.

use crate::which_key::WhichKeyEntry;

/// Entries for `PendingKey::G` (`g`).
pub(crate) fn g_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "g",
            desc: "Top of file",
            is_group: false,
        },
        WhichKeyEntry {
            key: "d",
            desc: "Go to definition",
            is_group: false,
        },
        WhichKeyEntry {
            key: "r",
            desc: "References / rename (sub-menu)",
            is_group: true,
        },
        WhichKeyEntry {
            key: "c",
            desc: "Toggle comment (sub-menu)",
            is_group: true,
        },
        WhichKeyEntry {
            key: "e",
            desc: "Word backward",
            is_group: false,
        },
        WhichKeyEntry {
            key: "j",
            desc: "Scroll down",
            is_group: false,
        },
        WhichKeyEntry {
            key: "k",
            desc: "Scroll up",
            is_group: false,
        },
        WhichKeyEntry {
            key: "i",
            desc: "Insert mode",
            is_group: false,
        },
        WhichKeyEntry {
            key: "t",
            desc: "Next buffer",
            is_group: false,
        },
        WhichKeyEntry {
            key: "T",
            desc: "Previous buffer",
            is_group: false,
        },
        WhichKeyEntry {
            key: "0",
            desc: "Line start",
            is_group: false,
        },
        WhichKeyEntry {
            key: "^",
            desc: "First non-blank",
            is_group: false,
        },
        WhichKeyEntry {
            key: "$",
            desc: "Line end",
            is_group: false,
        },
        WhichKeyEntry {
            key: "_",
            desc: "Last non-blank",
            is_group: false,
        },
        WhichKeyEntry {
            key: "J",
            desc: "Join lines",
            is_group: false,
        },
        WhichKeyEntry {
            key: "v",
            desc: "Visual reselect",
            is_group: false,
        },
        WhichKeyEntry {
            key: "Ctrl+g",
            desc: "File info",
            is_group: false,
        },
    ]
}

/// Entries for `PendingKey::Gr` (`gr`).
pub(crate) fn gr_entries() -> Vec<WhichKeyEntry> {
    vec![WhichKeyEntry {
        key: "n",
        desc: "Rename symbol under cursor",
        is_group: false,
    }]
}

/// Entries for `PendingKey::Z` (`z`).
pub(crate) fn z_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "z",
            desc: "Center cursor line",
            is_group: false,
        },
        WhichKeyEntry {
            key: "t",
            desc: "Scroll to top",
            is_group: false,
        },
        WhichKeyEntry {
            key: "b",
            desc: "Scroll to bottom",
            is_group: false,
        },
        WhichKeyEntry {
            key: "Enter",
            desc: "Top + first non-blank",
            is_group: false,
        },
        WhichKeyEntry {
            key: ".",
            desc: "Center + first non-blank",
            is_group: false,
        },
        WhichKeyEntry {
            key: "-",
            desc: "Bottom + first non-blank",
            is_group: false,
        },
    ]
}

/// Entries for `PendingKey::BigZ` (`Z`).
pub(crate) fn big_z_entries() -> Vec<WhichKeyEntry> {
    vec![
        WhichKeyEntry {
            key: "Z",
            desc: "Save and quit",
            is_group: false,
        },
        WhichKeyEntry {
            key: "Q",
            desc: "Force quit",
            is_group: false,
        },
    ]
}
