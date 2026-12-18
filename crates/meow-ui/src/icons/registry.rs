//! Public resolution entrypoints for the file & folder icon system.
//!
//!   - resolve_file_icon(name) -> FileIconSpec   (4-tier: exact → compound →
//!     extension → generic fallback)
//!   - resolve_folder_icon(name, is_open) -> FolderIconSpec

use std::path::Path;

use crate::icons::extension_match::extension_match;
use crate::icons::matchers::{compound_match, exact_filename_match};
use crate::icons::svg_folders::resolve_folder_variant;
use crate::icons::{FileIconSpec, FolderIconSpec};

/// Generic fallback file icon (muted slate #8993A5).
pub const ICON_FILE_DEFAULT: FileIconSpec = FileIconSpec {
    path: crate::icons::svg_files_ops::TXT_PATH,
    color: 0x8993A5,
};

/// Resolve a file icon spec from a path or bare name.
pub fn resolve_file_icon(path_or_name: &str) -> FileIconSpec {
    let p = Path::new(path_or_name);
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path_or_name);
    let lower = name.to_lowercase();

    if let Some(spec) = exact_filename_match(&lower) {
        return spec;
    }
    if let Some(spec) = compound_match(&lower) {
        return spec;
    }
    if let Some(ext) = name.split('.').nth_back(0) {
        let ext_lower = ext.to_lowercase();
        if let Some(spec) = extension_match(&ext_lower) {
            return spec;
        }
    }
    ICON_FILE_DEFAULT
}

/// Resolve a folder icon spec (closed or open variant + semantic colors).
pub fn resolve_folder_icon(name: &str, is_open: bool) -> FolderIconSpec {
    let (_variant, closed, open) = resolve_folder_variant(name);
    let path = crate::icons::svg_folders::folder_svg_path(is_open);
    let color = if is_open { open } else { closed };
    FolderIconSpec {
        path,
        color,
        closed_color: closed,
        open_color: open,
        is_open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::svg_folders::{FOLDER_SRC_CLOSED, FOLDER_SRC_OPEN};

    #[test]
    fn folder_open_closed_differ() {
        let closed = resolve_folder_icon("src", false);
        let open = resolve_folder_icon("src", true);
        assert_ne!(closed.path, open.path);
        assert_eq!(closed.color, FOLDER_SRC_CLOSED);
        assert_eq!(open.color, FOLDER_SRC_OPEN);
    }

    #[test]
    fn unknown_folder_resolves_to_default() {
        let spec = resolve_folder_icon("weird_name", false);
        assert_eq!(spec.color, 0x7E8AA2);
        assert_eq!(spec.path, "icons/folder.svg");
    }
}
