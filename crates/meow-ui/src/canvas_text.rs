use gpui::rgb;

/// Build a styled `TextRun` for a segment of line text.
pub(crate) fn make_run(
    text: &str,
    font: &gpui::Font,
    color: u32,
    italic: bool,
    bold: bool,
) -> gpui::TextRun {
    let mut f = font.clone();
    if bold {
        f = f.bold();
    }
    if italic {
        f = f.italic();
    }
    gpui::TextRun {
        len: text.len(),
        font: f,
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

/// Strip line-ending characters that GPUI's text system rejects, and return a
/// sanitized string together with runs whose byte lengths sum to its exact
/// length. Returns `None` when the input is empty after sanitization (caller
/// should skip `shape_line`). `fallback_color` paints any trailing text not
/// covered by the supplied runs; `fallback_font` is used for that trailing
/// text (the active code font, never a hardcoded face).
pub(crate) fn sanitize_for_shape<'a>(
    text: &'a str,
    runs: &'a [gpui::TextRun],
    fallback_color: u32,
    fallback_font: &gpui::Font,
) -> Option<(gpui::SharedString, Vec<gpui::TextRun>)> {
    let sanitized = text.trim_end_matches(['\r', '\n']);
    if sanitized.is_empty() {
        return None;
    }
    let mut fixed_runs: Vec<gpui::TextRun> = Vec::with_capacity(runs.len());
    let mut consumed = 0usize;
    for run in runs {
        if consumed >= sanitized.len() {
            break;
        }
        let take = run.len.min(sanitized.len().saturating_sub(consumed));
        fixed_runs.push(gpui::TextRun {
            len: take,
            ..run.clone()
        });
        consumed += take;
    }
    if consumed < sanitized.len() {
        fixed_runs.push(gpui::TextRun {
            len: sanitized.len().saturating_sub(consumed),
            font: fallback_font.clone(),
            color: rgb(fallback_color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    }
    Some((gpui::SharedString::new(sanitized), fixed_runs))
}
