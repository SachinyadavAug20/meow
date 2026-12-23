//! Theme command definitions for the Command Palette.

pub const THEME_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
    (
        "theme.catppuccin-mocha",
        "Theme: Catppuccin Mocha",
        "Theme",
        None,
    ),
    ("theme.one-dark-pro", "Theme: One Dark Pro", "Theme", None),
    ("theme.dracula", "Theme: Dracula", "Theme", None),
    (
        "theme.tokyo-night-storm",
        "Theme: Tokyo Night Storm",
        "Theme",
        None,
    ),
    ("theme.github-dark", "Theme: GitHub Dark", "Theme", None),
    ("theme.nord", "Theme: Nord", "Theme", None),
    ("theme.gruvbox-dark", "Theme: Gruvbox Dark", "Theme", None),
    (
        "theme.rose-pine-moon",
        "Theme: Rosé Pine Moon",
        "Theme",
        None,
    ),
    ("theme.github-light", "Theme: GitHub Light", "Theme", None),
    (
        "theme.solarized-light",
        "Theme: Solarized Light",
        "Theme",
        None,
    ),
    ("theme.auto", "Theme: Auto (Follow System)", "Theme", None),
    // --- Accent color overrides ---
    (
        "theme.accent.default",
        "Theme: Accent — Default",
        "Theme",
        None,
    ),
    ("theme.accent.blue", "Theme: Accent — Blue", "Theme", None),
    (
        "theme.accent.lavender",
        "Theme: Accent — Lavender",
        "Theme",
        None,
    ),
    ("theme.accent.mauve", "Theme: Accent — Mauve", "Theme", None),
    ("theme.accent.green", "Theme: Accent — Green", "Theme", None),
    ("theme.accent.peach", "Theme: Accent — Peach", "Theme", None),
    ("theme.accent.pink", "Theme: Accent — Pink", "Theme", None),
    ("theme.accent.teal", "Theme: Accent — Teal", "Theme", None),
];
