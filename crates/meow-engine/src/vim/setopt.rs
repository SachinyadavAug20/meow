use meow_core::EditorCommand;

/// Parse a `:set` flag into an editor command.
///
/// Handles boolean flags (`nu`, `nonu`, `invnuer`, `rnu`, `nornu`, `wrap`,
/// `nowrap`, `ic`, `noic`, `hls`, `nohls`, `minimap`, `nominimap`) and
/// numeric flags (`so=5`, `scrolloff=8`). Returns `None` for unknown flags.
pub(crate) fn parse_set_option(flag: &str) -> Option<EditorCommand> {
    let flag = flag.trim();
    if flag.is_empty() {
        return None;
    }

    // Numeric option: `so=N` / `scrolloff=N`.
    if let Some((name, value)) = flag.split_once('=') {
        let name = name.trim();
        let value: usize = value.trim().parse().ok()?;
        match name {
            "so" | "scrolloff" => return Some(EditorCommand::SetScrolloff(value)),
            _ => return None,
        }
    }

    let (name, enabled) = flag.strip_prefix("no").map_or((flag, true), |n| (n, false));
    let canonical = match name.strip_prefix("inv").unwrap_or(name) {
        "ic" | "ignorecase" => "ignorecase",
        "is" | "incsearch" => "incsearch",
        "hls" | "hlsearch" => "hlsearch",
        "nu" | "number" => "number",
        "rnu" | "relativenumber" => "relativenumber",
        "wrap" => "wrap",
        "minimap" => "minimap",
        _ => return None,
    };
    Some(EditorCommand::SetOption(canonical.to_string(), enabled))
}
