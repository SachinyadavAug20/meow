/// A single command exposed through the `Ctrl+P` Command Palette.
///
/// The registry (owned by the engine) holds command *metadata*: id, title,
/// category, and shortcut. Execution is interpreted by the UI layer
/// (`meow-ui`, which owns `EditorView`) by matching on `id`.
pub struct PaletteCommand {
    pub id: &'static str,
    pub title: String,
    pub category: &'static str,
    pub shortcut: Option<&'static str>,
}

/// Built-in command registry for the Command Palette.
pub struct PaletteRegistry {
    pub commands: Vec<PaletteCommand>,
}

impl PaletteRegistry {
    /// All built-in commands, ordered by category.
    pub fn all() -> Self {
        let mut commands: Vec<PaletteCommand> = Vec::new();

        let add = |commands: &mut Vec<PaletteCommand>,
                   id: &'static str,
                   title: &str,
                   category: &'static str,
                   shortcut: Option<&'static str>| {
            commands.push(PaletteCommand {
                id,
                title: title.to_string(),
                category,
                shortcut,
            });
        };

        // --- Theme ---
        add(
            &mut commands,
            "theme.select",
            "Theme: Select Color Theme...",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.catppuccin-mocha",
            "Theme: Catppuccin Mocha",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.one-dark-pro",
            "Theme: One Dark Pro",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.dracula",
            "Theme: Dracula",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.tokyo-night-storm",
            "Theme: Tokyo Night Storm",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.github-dark",
            "Theme: GitHub Dark",
            "Theme",
            None,
        );
        add(&mut commands, "theme.nord", "Theme: Nord", "Theme", None);
        add(
            &mut commands,
            "theme.gruvbox-dark",
            "Theme: Gruvbox Dark",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.rose-pine-moon",
            "Theme: Rosé Pine Moon",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.github-light",
            "Theme: GitHub Light",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.solarized-light",
            "Theme: Solarized Light",
            "Theme",
            None,
        );
        add(
            &mut commands,
            "theme.auto",
            "Theme: Auto (Follow System)",
            "Theme",
            None,
        );

        // --- Settings (live toggles) ---
        add(
            &mut commands,
            "setting.soft-wrap",
            "Settings: Toggle Soft Wrap",
            "Settings",
            None,
        );
        add(
            &mut commands,
            "setting.line-numbers",
            "Settings: Toggle Line Numbers",
            "Settings",
            None,
        );
        add(
            &mut commands,
            "setting.relative-line-numbers",
            "Settings: Toggle Relative Line Numbers",
            "Settings",
            None,
        );
        add(
            &mut commands,
            "setting.minimap",
            "Settings: Toggle Minimap",
            "Settings",
            None,
        );
        add(
            &mut commands,
            "setting.ignore-case",
            "Settings: Toggle Ignore Case",
            "Settings",
            None,
        );
        add(
            &mut commands,
            "setting.font-increase",
            "Settings: Font Size Increase",
            "Settings",
            Some("Ctrl+="),
        );
        add(
            &mut commands,
            "setting.font-decrease",
            "Settings: Font Size Decrease",
            "Settings",
            Some("Ctrl+-"),
        );
        add(
            &mut commands,
            "setting.font-reset",
            "Settings: Font Size Reset",
            "Settings",
            Some("Ctrl+0"),
        );

        // --- Config (`.meow/` ecosystem) ---
        add(
            &mut commands,
            "config.open-global",
            "Config: Open Global Config",
            "Config",
            None,
        );
        add(
            &mut commands,
            "config.init-workspace",
            "Config: Init Workspace .meow/config.toml",
            "Config",
            None,
        );
        add(
            &mut commands,
            "config.reload",
            "Config: Reload Configuration",
            "Config",
            None,
        );

        // --- Navigation & Workspace ---
        add(
            &mut commands,
            "file.find-files",
            "File: Find Files",
            "Navigation",
            Some("<Space>ff"),
        );
        add(
            &mut commands,
            "search.live-grep",
            "Search: Live Grep",
            "Navigation",
            Some("<Space>fg"),
        );
        add(
            &mut commands,
            "explorer.toggle",
            "Explorer: Toggle & Reveal Active File",
            "Navigation",
            Some("Ctrl+f"),
        );
        add(
            &mut commands,
            "explorer.collapse-all",
            "Explorer: Collapse All Folders",
            "Navigation",
            None,
        );
        add(
            &mut commands,
            "buffer.new-file",
            "Buffer: New File",
            "Navigation",
            None,
        );
        add(
            &mut commands,
            "buffer.close-tab",
            "Buffer: Close Current Tab",
            "Navigation",
            None,
        );
        add(
            &mut commands,
            "help.tutor",
            "Help: Open Neovim Tutor",
            "Navigation",
            None,
        );
        add(
            &mut commands,
            "help.quick-reference",
            "Help: Open Quick Reference (:help)",
            "Navigation",
            None,
        );

        Self { commands }
    }

    /// All command ids, in order.
    pub fn ids(&self) -> Vec<String> {
        self.commands.iter().map(|c| c.id.to_string()).collect()
    }

    /// Fuzzy-filter commands by title, category, or id.
    pub fn filter(&self, query: &str) -> Vec<&PaletteCommand> {
        let q = query.to_lowercase();
        self.commands
            .iter()
            .filter(|c| {
                q.is_empty()
                    || c.title.to_lowercase().contains(&q)
                    || c.category.to_lowercase().contains(&q)
                    || c.id.to_lowercase().contains(&q)
            })
            .collect()
    }

    /// Find a command by id.
    pub fn find(&self, id: &str) -> Option<&PaletteCommand> {
        self.commands.iter().find(|c| c.id == id)
    }
}

impl Default for PaletteRegistry {
    fn default() -> Self {
        Self::all()
    }
}
