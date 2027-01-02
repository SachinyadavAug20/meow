use crate::view::EditorView;
use gpui::Context;
use meow_core::Mode;
use meow_core::config::AppConfig;
use meow_engine::config::resolve_config;
use std::path::PathBuf;
impl EditorView {
    /// Apply a resolved config to the theme engine, fonts, and editor options.
    pub(crate) fn apply_config(&mut self, config: &AppConfig, cx: &mut Context<Self>) {
        // --- Theme ---
        if let Some(theme_cfg) = &config.theme {
            if let Some(id) = &theme_cfg.theme {
                if id == "auto" {
                    let sys = crate::theme::ThemeEngine::detect_system_theme();
                    self.theme_engine.switch_to_kind(sys);
                } else {
                    self.theme_engine.switch(id);
                }
            }
            // Per-channel overrides layered on top.
            if let Some(ov) = &theme_cfg.overrides {
                let mut overrides = crate::theme::ThemeOverrides::default();
                if let Some(s) = &ov.accent
                    && let Some(v) = parse_hex(s)
                {
                    overrides.accent = Some(v);
                }
                if let Some(s) = &ov.cursor
                    && let Some(v) = parse_hex(s)
                {
                    overrides.cursor = Some(v);
                }
                if let Some(s) = &ov.selection
                    && let Some(v) = parse_hex(s)
                {
                    overrides.selection = Some(v);
                }
                self.theme_engine.apply_overrides(overrides);
            }
            self.theme = self.theme_engine.current_theme().clone();
        }

        // --- Font ---
        if let Some(font_cfg) = &config.font {
            if let Some(family) = &font_cfg.font_family {
                self.theme_engine.set_code_font(family.clone());
                self.theme.code_font = family.clone();
            }
            if let Some(size) = font_cfg.font_size {
                self.set_font_size(size, cx);
            }
            if let Some(lh) = font_cfg.line_height {
                let clamped = lh.clamp(1.1, 2.2);
                self.line_height = clamped;
                // Invalidate the cell metrics cache so cell_h re-measures from
                // the new font size / line height everywhere (single source of
                // truth in canvas_painting::measure_cell_metrics).
                self.cell_metrics_cache = None;
                self.shaped_line_cache = crate::canvas::canvas_cache::ShapedLineCache::new();
            }
        }

        // --- Editor ---
        if let Some(ed) = &config.editor {
            if let Some(wrap) = ed.wrap {
                self.session.workspace.wrap = wrap;
            }
            if let Some(minimap) = ed.minimap {
                self.session.workspace.minimap = minimap;
            }
            if let Some(autopairs) = ed.autopairs {
                self.session.workspace.set_autopairs(autopairs);
            }
            if let Some(trim) = ed.trim_trailing_whitespace {
                self.trim_trailing_whitespace = trim;
            }
            if let Some(sticky) = ed.sticky_scroll {
                self.settings_sticky_scroll = sticky;
            }
            if let Some(fim) = ed.fim_enabled {
                self.settings_fim_enabled = fim;
            }
            if let Some(rulers) = ed.rulers.as_deref()
                && !rulers.is_empty()
            {
                self.rulers = rulers.to_vec();
            }
        }
        cx.notify();
    }

    /// Reload global + workspace config quietly (used on initial startup).
    pub(crate) fn reload_config_quiet(&mut self, cx: &mut Context<Self>) {
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        let config = resolve_config(&root);
        self.apply_config(&config, cx);
        self.luna.config = meow_engine::luna::LunaConfig::load();
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        self.luna_ui.rules_source =
            meow_engine::luna::load_project_rules(&root).map(|r| r.source_rel);
    }

    /// Reload global + workspace config from disk and apply it live.
    /// Also reloads the Luna BYOK config (`luna.toml` + env) so newly edited
    /// profiles or exported env vars take effect without restarting meow.
    pub(crate) fn reload_config(&mut self, cx: &mut Context<Self>) {
        self.reload_config_quiet(cx);
        self.show_toast("Reloaded editor & Luna config", cx);
    }

    /// Open a config file path in a new buffer tab.
    pub(crate) fn open_config_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        let _ = self.session.workspace.open_file_replacing_scratch(&path);
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    /// Initialize a workspace `.meow/` config (like `.vscode/`) and open it.
    pub(crate) fn init_workspace_config(&mut self, cx: &mut Context<Self>) {
        let root = match self.session.workspace.root_dir.clone() {
            Some(r) => r,
            None => {
                self.session
                    .workspace
                    .set_status("No workspace root to initialize".to_string());
                cx.notify();
                return;
            }
        };
        let meow_dir = root.join(meow_engine::config::MEOW_DIR);
        let config_path = meow_dir.join(meow_engine::config::CONFIG_FILE);
        let starter = r##"# meow workspace configuration
# See ~/.config/meow/config.toml for the global user config.

[editor]
wrap = true
minimap = true
tab_size = 4
expand_tab = true
line_numbers = true
relative_line_numbers = false
autopairs = true

[font]
font_family = "JetBrainsMono Nerd Font"
font_size = 14.0
line_height = 1.5

[theme]
theme = "meow-midnight"
dark_theme = "meow-midnight"
light_theme = "github-light"

[theme.overrides]
# accent = "#89b4fa"
# cursor = "#cba6f7"
# selection = "#45475a"

[search]
exclude = [".git", "target", "node_modules"]
"##;
        match meow_engine::config::write_config(&config_path, starter) {
            Ok(()) => {
                self.session
                    .workspace
                    .set_status(format!("Initialized {}", config_path.display()));
                self.open_config_file(config_path, cx);
            }
            Err(e) => {
                self.session
                    .workspace
                    .set_status(format!("Failed to init .meow/: {e}"));
            }
        }
        cx.notify();
    }
}

/// Parse a hex color string (`"#89b4fa"` or `"89b4fa"`) into an RGB `u32`.
fn parse_hex(s: &str) -> Option<u32> {
    let s = s.trim_start_matches('#');
    u32::from_str_radix(s, 16).ok()
}

impl EditorView {
    /// Load user keybindings from `~/.config/meow/keymap.toml` and detect any
    /// duplicate `(context, key)` conflicts. Never crashes on malformed TOML.
    pub(crate) fn load_user_keymaps(&mut self) {
        self.keymap_ui.user_keymaps = meow_engine::keymap_user::load_user_keymap();
        self.keymap_ui.keymap_conflicts =
            meow_engine::keymap_user::detect_conflicts(&self.keymap_ui.user_keymaps);
    }

    /// Handle `Keymap: Open keymap.toml` / `Keymap: Reload Keymap` palette
    /// commands. Returns `true` if `id` was handled.
    pub(crate) fn handle_keymap_command(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        match id {
            "keymap.open" => {
                let path = meow_engine::keymap_user::keymap_path();
                let _ = meow_engine::keymap_user::ensure_starter_keymap();
                self.open_config_file(path, cx);
                true
            }
            "keymap.reload" => {
                self.load_user_keymaps();
                self.show_toast(
                    format!(
                        "Keymap reloaded: {} overrides",
                        self.keymap_ui.user_keymaps.len()
                    ),
                    cx,
                );
                true
            }
            _ => false,
        }
    }
}
