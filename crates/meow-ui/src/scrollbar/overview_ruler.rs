//! Pure overview-ruler geometry: document line numbers -> clamped vertical
//! offsets (`0.0..=1.0`) for rendering tick marks inside the scrollbar track.

/// Map a document line index (`0..total_lines`) to a clamped vertical offset
/// in `0.0..=1.0` for rendering in the scrollbar track.
///
/// - `total_lines == 0` (empty document) → `0.0`.
/// - `total_lines == 1` → the single line maps to `0.0` (no range).
/// - The last line maps to `1.0`.
/// - Intermediate lines map proportionally.
///
/// The result is always clamped to `0.0..=1.0`, so extreme line counts
/// (e.g. `100_000+`) never overflow or divide by zero.
pub fn line_to_ratio(line: usize, total_lines: usize) -> f32 {
    if total_lines <= 1 {
        return 0.0;
    }
    let last = total_lines - 1;
    let line = line.min(last);
    (line as f32) / (last as f32)
}

/// Convert a `0.0..=1.0` ratio into a vertical pixel offset within a track of
/// `track_height` px, clamped to the track bounds.
pub fn ratio_to_offset(ratio: f32, track_height: f32) -> f32 {
    let ratio = ratio.clamp(0.0, 1.0);
    ratio * track_height.clamp(0.0, f32::MAX)
}

/// The kind of overview-ruler tick to render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewTickKind {
    /// LSP diagnostic error on the line.
    Error,
    /// LSP diagnostic warning on the line.
    Warning,
    /// Active find/search match on the line.
    FindMatch,
    /// The line containing the text cursor.
    CursorLine,
}

impl OverviewTickKind {
    /// Theme token color for the tick kind.
    pub fn color(&self, theme: &crate::theme::Theme) -> u32 {
        match self {
            OverviewTickKind::Error => theme.error,
            OverviewTickKind::Warning => theme.warning,
            OverviewTickKind::FindMatch => theme.accent,
            OverviewTickKind::CursorLine => theme.accent,
        }
    }
}

/// A single overview-ruler tick: which document line it refers to and its kind.
#[derive(Clone, Copy, Debug)]
pub struct OverviewTick {
    pub line: usize,
    pub kind: OverviewTickKind,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_document_maps_to_zero() {
        assert_eq!(line_to_ratio(0, 0), 0.0);
        assert_eq!(line_to_ratio(5, 0), 0.0);
    }

    #[test]
    fn single_line_maps_to_zero() {
        assert_eq!(line_to_ratio(0, 1), 0.0);
    }

    #[test]
    fn first_and_last_line_bounds() {
        assert_eq!(line_to_ratio(0, 100), 0.0);
        assert_eq!(line_to_ratio(99, 100), 1.0);
        assert_eq!(line_to_ratio(0, 100_000), 0.0);
        assert_eq!(line_to_ratio(99_999, 100_000), 1.0);
    }

    #[test]
    fn middle_line_proportional() {
        // line / (total - 1): 50/99, 25/99, 75/99.
        assert!((line_to_ratio(50, 100) - (50.0 / 99.0)).abs() < f32::EPSILON);
        assert!((line_to_ratio(25, 100) - (25.0 / 99.0)).abs() < f32::EPSILON);
        assert!((line_to_ratio(75, 100) - (75.0 / 99.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn line_above_total_is_clamped() {
        assert_eq!(line_to_ratio(1_000_000, 100), 1.0);
        assert_eq!(line_to_ratio(50, 10), 1.0);
    }

    #[test]
    fn ratio_to_offset_clamps() {
        assert_eq!(ratio_to_offset(0.0, 100.0), 0.0);
        assert_eq!(ratio_to_offset(1.0, 100.0), 100.0);
        assert!((ratio_to_offset(0.5, 100.0) - 50.0).abs() < f32::EPSILON);
        assert_eq!(ratio_to_offset(-1.0, 100.0), 0.0);
        assert_eq!(ratio_to_offset(2.0, 100.0), 100.0);
    }

    #[test]
    fn tick_kind_colors_use_theme_tokens() {
        let theme = crate::theme::Theme::default();
        assert_eq!(OverviewTickKind::Error.color(&theme), theme.error);
        assert_eq!(OverviewTickKind::Warning.color(&theme), theme.warning);
        assert_eq!(OverviewTickKind::FindMatch.color(&theme), theme.accent);
        assert_eq!(OverviewTickKind::CursorLine.color(&theme), theme.accent);
    }
}
