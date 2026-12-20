//! Inline Markdown span rendering.
//!
//! Builds [`StyledText`]/[`InteractiveText`] runs from [`MarkdownSpan`]s so
//! prose, bold, italic, inline code, and links wrap at word boundaries like a
//! real browser. Block-level layout lives in [`crate::preview::markdown_blocks_ui`].

use std::ops::Range;

use gpui::{
    AbsoluteLength, Background, FontStyle, FontWeight, HighlightStyle, Hsla, InteractiveText,
    IntoElement, ParentElement, StrikethroughStyle, Styled, StyledText, TextStyle, UnderlineStyle,
    div, px, rgb,
};
use meow_core::MarkdownSpan;

use crate::theme::Theme;

/// Render inline spans into flowing text.
///
/// Uses [`StyledText`] so prose, bold, italic, inline code, and links wrap at
/// word boundaries like a real browser instead of being forced into separate
/// blocks. Links are clickable via [`InteractiveText`].
///
/// `id_seed` makes the `InteractiveText` element ID unique per block so that
/// multiple blocks in the same document never collide on element state.
pub(crate) fn render_spans(
    theme: &Theme,
    spans: &[MarkdownSpan],
    id_seed: usize,
) -> impl IntoElement {
    let base = TextStyle {
        color: Hsla::from(rgb(theme.fg_primary)),
        font_size: AbsoluteLength::Pixels(px(14.0)),
        font_family: theme.ui_font.clone().into(),
        ..TextStyle::default()
    };

    let mut pieces: Vec<(String, HighlightStyle, Option<String>)> = Vec::new();
    collect_spans(spans, theme, &mut pieces);

    // Build a flex row container so inline code spans render as bordered chips
    // alongside plain text runs.
    let mut row = div().flex().flex_row().items_center();

    // Non-code inline pieces are accumulated into a StyledText run and flushed
    // as a single element. Code spans render as individual bordered chips so
    // they can carry a 1px border (StyledText runs cannot paint borders).
    let mut text_pieces: Vec<(String, HighlightStyle, Option<String>)> = Vec::new();

    for (txt, style, url) in pieces {
        if txt.trim().is_empty() {
            continue;
        }

        // Inline code spans render as bordered monospace chips so they are
        // visually distinct from prose and accent-underlined links.
        if style.background_color.is_some() {
            // Flush any accumulated non-code text as a StyledText run.
            if !text_pieces.is_empty() {
                let (t, h, links) = build_styled_runs(&text_pieces);
                let styled = StyledText::new(t).with_default_highlights(&base, h);
                let mut interactive = InteractiveText::new(("md-inline", id_seed), styled);
                if !links.is_empty() {
                    let ranges: Vec<Range<usize>> = links.iter().map(|(r, _)| r.clone()).collect();
                    let urls: Vec<String> = links.iter().map(|(_, u)| u.clone()).collect();
                    interactive = interactive.on_click(ranges, move |ix, _window, app| {
                        if let Some(url) = urls.get(ix) {
                            app.open_url(url);
                        }
                    });
                }
                row = row.child(interactive);
                text_pieces.clear();
            }

            row = row.child(
                div()
                    .flex_shrink_0()
                    .bg(Background::from(gpui::rgb(theme.bg_panel)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .px(px(4.0))
                    .font_family(theme.code_font.clone())
                    .text_size(px(12.0))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .whitespace_nowrap()
                    .child(txt.clone()),
            );
        } else {
            text_pieces.push((txt.clone(), style, url.clone()));
        }
    }

    // Flush any remaining non-code text runs.
    if !text_pieces.is_empty() {
        let (t, h, links) = build_styled_runs(&text_pieces);
        let styled = StyledText::new(t).with_default_highlights(&base, h);
        let mut interactive = InteractiveText::new(("md-inline", id_seed), styled);
        if !links.is_empty() {
            let ranges: Vec<Range<usize>> = links.iter().map(|(r, _)| r.clone()).collect();
            let urls: Vec<String> = links.iter().map(|(_, u)| u.clone()).collect();
            interactive = interactive.on_click(ranges, move |ix, _window, app| {
                if let Some(url) = urls.get(ix) {
                    app.open_url(url);
                }
            });
        }
        row = row.child(interactive);
    }

    row
}

type StyledRuns = (
    String,
    Vec<(Range<usize>, HighlightStyle)>,
    Vec<(Range<usize>, String)>,
);

/// Build the styled-text runs from flattened inline pieces; ranges are valid
/// UTF-8 byte boundaries, sorted, non-overlapping, and `end <= text.len()`.
fn build_styled_runs(pieces: &[(String, HighlightStyle, Option<String>)]) -> StyledRuns {
    let mut text = String::new();
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut links: Vec<(Range<usize>, String)> = Vec::new();
    for (txt, style, url) in pieces {
        // Skip empty/whitespace-only inline code (and other empty pieces) so
        // they never paint a stray highlight box.
        if txt.trim().is_empty() {
            continue;
        }
        let start = text.len();
        text.push_str(txt);
        let end = text.len();
        debug_assert!(
            text.is_char_boundary(start) && text.is_char_boundary(end) && end <= text.len()
        );
        if start < end {
            highlights.push((start..end, *style));
        }
        if let Some(url) = url {
            links.push((start..end, url.clone()));
        }
    }
    (text, highlights, links)
}

/// Recursively flatten [`MarkdownSpan`]s into `(text, style, url)` pieces.
fn collect_spans(
    spans: &[MarkdownSpan],
    theme: &Theme,
    out: &mut Vec<(String, HighlightStyle, Option<String>)>,
) {
    let accent = Hsla::from(rgb(theme.accent));
    let link_underline = UnderlineStyle {
        thickness: px(1.0),
        color: None,
        wavy: false,
    };
    for span in spans {
        match span {
            MarkdownSpan::Text(t) => {
                out.push((t.clone(), HighlightStyle::default(), None));
            }
            MarkdownSpan::Bold { spans } => {
                let mut sub = Vec::new();
                collect_spans(spans, theme, &mut sub);
                for (t, s, u) in sub {
                    out.push((
                        t,
                        HighlightStyle {
                            font_weight: Some(FontWeight::BOLD),
                            ..s
                        },
                        u,
                    ));
                }
            }
            MarkdownSpan::Italic { spans } => {
                let mut sub = Vec::new();
                collect_spans(spans, theme, &mut sub);
                for (t, s, u) in sub {
                    out.push((
                        t,
                        HighlightStyle {
                            font_style: Some(FontStyle::Italic),
                            ..s
                        },
                        u,
                    ));
                }
            }
            MarkdownSpan::Code(s) => {
                // Inline code: monospace chip with subtle background so it
                // reads as distinct from links (accent + underline) and prose.
                if s.trim().is_empty() {
                    continue;
                }
                out.push((
                    s.clone(),
                    HighlightStyle {
                        color: Some(accent),
                        background_color: Some({
                            let mut c = gpui::Hsla::from(gpui::rgb(theme.bg_panel));
                            c.a = 0.6;
                            c
                        }),
                        font_weight: Some(FontWeight::MEDIUM),
                        ..HighlightStyle::default()
                    },
                    None,
                ));
            }
            MarkdownSpan::Strikethrough { spans } => {
                let mut sub = Vec::new();
                collect_spans(spans, theme, &mut sub);
                for (t, s, u) in sub {
                    out.push((
                        t,
                        HighlightStyle {
                            strikethrough: Some(StrikethroughStyle::default()),
                            ..s
                        },
                        u,
                    ));
                }
            }
            MarkdownSpan::Link { label, url } => {
                out.push((
                    label.clone(),
                    HighlightStyle {
                        color: Some(accent),
                        underline: Some(link_underline),
                        ..HighlightStyle::default()
                    },
                    Some(url.clone()),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_styled_runs_utf8_byte_ranges() {
        let s1 = HighlightStyle::default();
        let s2 = HighlightStyle {
            color: None,
            ..HighlightStyle::default()
        };
        let pieces = vec![
            ("ab — cd".to_string(), s1, None),
            ("`x`".to_string(), s2, None),
            (" ef".to_string(), s1, None),
        ];
        let (text, highlights, _links) = build_styled_runs(&pieces);
        assert_eq!(text, "ab — cd`x` ef");
        let mut prev_end = 0usize;
        for (i, (r, _)) in highlights.iter().enumerate() {
            assert!(text.is_char_boundary(r.start) && text.is_char_boundary(r.end));
            assert!(r.end <= text.len() && r.start >= prev_end);
            assert_eq!(&text[r.start..r.end], pieces[i].0);
            prev_end = r.end;
        }
        assert_eq!(&text[highlights[1].0.start..highlights[1].0.end], "`x`");
    }
}
