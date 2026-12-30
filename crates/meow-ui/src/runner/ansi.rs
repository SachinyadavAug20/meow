//! ANSI SGR escape-sequence parser for the Command Runner output.
//!
//! Strips control sequences from raw runner output and maps standard SGR
//! color/bold codes onto semantic `theme.*` tokens (zero hardcoded hex, zero
//! raw escape garbage in rendered output). Clickable `file:line[:col]`
//! diagnostic links are detected on the de-colored plain text so they keep
//! working alongside color.

use crate::theme::Theme;
use crate::tokens::TEXT_CHROME;
use gpui::{Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div, font, px};

/// A single foreground color emitted by an SGR sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiFg {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

/// The resolved style of a run of text after parsing SGR escapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnsiStyle {
    pub bold: bool,
    pub fg: Option<AnsiFg>,
}

/// One colored run of text produced by [`parse_ansi`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnsiSegment {
    pub text: String,
    pub style: AnsiStyle,
}

/// Parse an SGR parameter substring (the text between `ESC[` and `m`) into a
/// list of style mutations applied in order. Unknown/unsupported codes are
/// ignored (never panic).
fn apply_sgr(params: &str, style: &mut AnsiStyle) {
    if params.is_empty() {
        // `ESC[m` with no params = reset (SGR 0).
        *style = AnsiStyle::default();
        return;
    }
    for part in params.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let code: u32 = match part.parse() {
            Ok(c) => c,
            Err(_) => continue,
        };
        match code {
            0 => *style = AnsiStyle::default(), // reset
            1 => style.bold = true,
            30 => style.fg = Some(AnsiFg::Black),
            31 => style.fg = Some(AnsiFg::Red),
            32 => style.fg = Some(AnsiFg::Green),
            33 => style.fg = Some(AnsiFg::Yellow),
            34 => style.fg = Some(AnsiFg::Blue),
            35 => style.fg = Some(AnsiFg::Magenta),
            36 => style.fg = Some(AnsiFg::Cyan),
            37 => style.fg = Some(AnsiFg::White),
            90 => style.fg = Some(AnsiFg::BrightBlack),
            91 => style.fg = Some(AnsiFg::BrightRed),
            92 => style.fg = Some(AnsiFg::BrightGreen),
            93 => style.fg = Some(AnsiFg::BrightYellow),
            94 => style.fg = Some(AnsiFg::BrightBlue),
            95 => style.fg = Some(AnsiFg::BrightMagenta),
            96 => style.fg = Some(AnsiFg::BrightCyan),
            97 => style.fg = Some(AnsiFg::BrightWhite),
            // 22 (not bold), 39 (default fg) are treated as best-effort:
            22 => style.bold = false,
            39 => style.fg = None,
            _ => {}
        }
    }
}

/// Resolve an [`AnsiStyle`] to an RGB `u32` using semantic theme tokens.
pub fn style_to_rgb(style: &AnsiStyle, theme: &crate::theme::Theme) -> u32 {
    match style.fg {
        Some(AnsiFg::Black) | Some(AnsiFg::BrightBlack) => theme.fg_muted,
        Some(AnsiFg::Red) | Some(AnsiFg::BrightRed) => theme.error,
        Some(AnsiFg::Green) | Some(AnsiFg::BrightGreen) => theme.success,
        Some(AnsiFg::Yellow) | Some(AnsiFg::BrightYellow) => theme.warning,
        Some(AnsiFg::Blue) | Some(AnsiFg::BrightBlue) => theme.accent,
        Some(AnsiFg::Magenta) | Some(AnsiFg::BrightMagenta) => theme.fg_secondary,
        Some(AnsiFg::Cyan) | Some(AnsiFg::BrightCyan) => theme.accent,
        Some(AnsiFg::White) | Some(AnsiFg::BrightWhite) => theme.fg_primary,
        None => theme.fg_primary,
    }
}

/// Render a non-link output line as ANSI-colored monospace segments.
pub(crate) fn render_ansi_line(theme: &Theme, i: usize, line: &str) -> Stateful<Div> {
    let mut row = div()
        .id(("runner-line", i))
        .flex()
        .flex_row()
        .items_center()
        .text_size(px(TEXT_CHROME))
        .font(font(theme.code_font.clone()));
    for seg in parse_ansi(line) {
        let mut cell = div()
            .text_color(gpui::rgb(style_to_rgb(&seg.style, theme)))
            .child(seg.text);
        if seg.style.bold {
            cell = cell.font_weight(FontWeight::BOLD);
        }
        row = row.child(cell);
    }
    row
}

/// Strip all ANSI escape sequences from `line`, returning the plain text.
pub fn strip_ansi(line: &str) -> String {
    let mut out = String::new();
    let mut bytes = line.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b != 0x1b {
            out.push(b as char);
            continue;
        }
        // Possible CSI sequence: ESC [ ... letter
        if bytes.peek() == Some(&b'[') {
            let _ = bytes.next();
            while let Some(&b) = bytes.peek() {
                let c = b as char;
                if c.is_ascii_alphabetic() {
                    let _ = bytes.next();
                    break;
                }
                let _ = bytes.next();
            }
        } else {
            // A lone ESC or ESC followed by a non-`[` char: skip ESC, keep the
            // next char if it's a two-letter escape (e.g. ESC c) — simplest to
            // drop ESC and continue.
        }
    }
    out
}

/// Parse `line` into a sequence of [`AnsiSegment`]s, splitting on SGR changes.
/// Escapes are removed; each segment carries the style in effect for its text.
pub fn parse_ansi(line: &str) -> Vec<AnsiSegment> {
    let mut segments: Vec<AnsiSegment> = Vec::new();
    let mut style = AnsiStyle::default();
    let mut buf = String::new();

    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\u{1b}' {
            buf.push(ch);
            continue;
        }
        // Flush any pending text under the current style.
        if !buf.is_empty() {
            segments.push(AnsiSegment {
                text: std::mem::take(&mut buf),
                style,
            });
        }
        // Expect CSI: ESC [
        if chars.peek() == Some(&'[') {
            let _ = chars.next();
            let mut params = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_ascii_alphabetic() {
                    let _ = chars.next();
                    if c == 'm' {
                        apply_sgr(&params, &mut style);
                    }
                    break;
                }
                params.push(c);
                let _ = chars.next();
            }
        }
        // Lone ESC or non-CSI escape: drop the ESC and continue.
    }
    // Flush trailing text.
    if !buf.is_empty() {
        segments.push(AnsiSegment { text: buf, style });
    }
    if segments.is_empty() {
        // No escapes at all: single segment with default style.
        segments.push(AnsiSegment {
            text: line.to_string(),
            style: AnsiStyle::default(),
        });
    }
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style_of(line: &str) -> Vec<AnsiSegment> {
        parse_ansi(line)
    }

    #[test]
    fn plain_line_single_segment() {
        let segs = style_of("hello world");
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].text, "hello world");
        assert_eq!(segs[0].style, AnsiStyle::default());
    }

    #[test]
    fn bold_then_reset() {
        let segs = style_of("\u{1b}[1mbold\u{1b}[0m plain");
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].text, "bold");
        assert!(segs[0].style.bold);
        assert_eq!(segs[1].text, " plain");
        assert!(!segs[1].style.bold);
    }

    #[test]
    fn red_foreground() {
        let segs = style_of("\u{1b}[31merror\u{1b}[0m");
        assert_eq!(segs[0].style.fg, Some(AnsiFg::Red));
        assert_eq!(segs[0].text, "error");
    }

    #[test]
    fn bright_colors() {
        let segs = style_of("\u{1b}[91mbright red\u{1b}[0m");
        assert_eq!(segs[0].style.fg, Some(AnsiFg::BrightRed));
    }

    #[test]
    fn multiple_params() {
        let segs = style_of("\u{1b}[1;31mbold red\u{1b}[0m");
        assert!(segs[0].style.bold);
        assert_eq!(segs[0].style.fg, Some(AnsiFg::Red));
    }

    #[test]
    fn unknown_codes_ignored() {
        let segs = style_of("\u{1b}[38;5;196mcolor\u{1b}[0m");
        // 38;5;196 is unsupported: ignored, style stays default until reset.
        assert_eq!(segs[0].style, AnsiStyle::default());
        assert_eq!(segs[0].text, "color");
    }

    #[test]
    fn strip_ansi_removes_escapes() {
        assert_eq!(strip_ansi("\u{1b}[31mhi\u{1b}[0m there"), "hi there");
        assert_eq!(strip_ansi("no escapes"), "no escapes");
        assert_eq!(strip_ansi(""), "");
    }

    #[test]
    fn reset_to_default() {
        let segs = style_of("\u{1b}[32mgreen\u{1b}[0m\u{1b}[34mblue");
        assert_eq!(segs[0].style.fg, Some(AnsiFg::Green));
        assert_eq!(segs[1].style.fg, Some(AnsiFg::Blue));
    }

    #[test]
    fn style_to_rgb_maps_to_theme() {
        let theme = crate::theme::Theme::default();
        let red = AnsiStyle {
            bold: false,
            fg: Some(AnsiFg::Red),
        };
        assert_eq!(style_to_rgb(&red, &theme), theme.error);
        let bold_white = AnsiStyle {
            bold: true,
            fg: Some(AnsiFg::White),
        };
        assert_eq!(style_to_rgb(&bold_white, &theme), theme.fg_primary);
    }
}
