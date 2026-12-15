/// A single command exposed through the `Ctrl+P` Command Palette.
///
/// The registry (owned by the engine) holds command *metadata*: id, title,
/// category, and shortcut. Execution is interpreted by the UI layer
/// (`meow-ui`, which owns `EditorView`) by matching on `id`.
pub struct PaletteCommand {
    pub id: String,
    pub title: String,
    pub category: String,
    pub shortcut: Option<String>,
}

/// Built-in command registry for the Command Palette.
pub struct PaletteRegistry {
    pub commands: Vec<PaletteCommand>,
}

impl PaletteRegistry {
    /// All built-in commands, ordered by category.
    pub fn all() -> Self {
        let mut commands: Vec<PaletteCommand> = Vec::new();
        for (id, title, category, shortcut) in crate::palette_cmds::BUILTIN_COMMANDS {
            commands.push(PaletteCommand {
                id: id.to_string(),
                title: title.to_string(),
                category: category.to_string(),
                shortcut: shortcut.map(|s| s.to_string()),
            });
        }
        Self { commands }
    }

    /// All command ids, in order.
    pub fn ids(&self) -> Vec<String> {
        self.commands.iter().map(|c| c.id.to_string()).collect()
    }

    /// Register task commands under the `TASK` category.
    pub fn register_tasks(&mut self, tasks: &[meow_core::Task]) {
        for task in tasks {
            self.commands.push(PaletteCommand {
                id: format!("task.{}", task.name),
                title: format!("Task: {}", task.name),
                category: "TASK".to_string(),
                shortcut: None,
            });
        }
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
