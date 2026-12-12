pub fn to_neovim_notation(key: &str) -> String {
    match key {
        "Enter" => "<CR>".to_string(),
        "Backspace" => "<BS>".to_string(),
        "Tab" => "<Tab>".to_string(),
        "Escape" => "<Esc>".to_string(),
        "Delete" => "<Del>".to_string(),
        "Left" => "<Left>".to_string(),
        "Right" => "<Right>".to_string(),
        "Up" => "<Up>".to_string(),
        "Down" => "<Down>".to_string(),
        key if key.len() == 1 => key.to_string(),
        _ => key.to_string(),
    }
}

pub fn parse_modifiers(mods: u32) -> Vec<&'static str> {
    let mut out = Vec::new();
    if mods & 0x1 != 0 {
        out.push("C");
    } // Ctrl
    if mods & 0x2 != 0 {
        out.push("M");
    } // Alt/Meta
    if mods & 0x4 != 0 {
        out.push("S");
    } // Shift
    out
}

pub fn format_key(mods: u32, key: &str) -> String {
    let prefix = parse_modifiers(mods).join("-");
    let key = to_neovim_notation(key);
    if prefix.is_empty() {
        key
    } else {
        format!("<{}-{}>", prefix, key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enter_maps_to_cr() {
        assert_eq!(to_neovim_notation("Enter"), "<CR>");
    }

    #[test]
    fn test_backspace_maps_to_bs() {
        assert_eq!(to_neovim_notation("Backspace"), "<BS>");
    }

    #[test]
    fn test_escape_maps_to_esc() {
        assert_eq!(to_neovim_notation("Escape"), "<Esc>");
    }

    #[test]
    fn test_single_char_passthrough() {
        assert_eq!(to_neovim_notation("a"), "a");
    }

    #[test]
    fn test_ctrl_c_format() {
        assert_eq!(format_key(0x1, "c"), "<C-c>");
    }

    #[test]
    fn test_ctrl_shift_c_format() {
        assert_eq!(format_key(0x1 | 0x4, "c"), "<C-S-c>");
    }

    #[test]
    fn test_alt_x_format() {
        assert_eq!(format_key(0x2, "x"), "<M-x>");
    }
}
