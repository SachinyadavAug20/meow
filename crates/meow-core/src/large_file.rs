//! Pure large-file classifier used to gate heavy per-frame work so the editor
//! stays snappy (120 FPS) on massive or minified files.

/// A buffer is treated as a "large file" when any of these thresholds hold:
const BYTE_LEN_THRESHOLD: u64 = 2_000_000; // 2 MB
const LINE_COUNT_THRESHOLD: usize = 50_000; // 50k lines
const SAMPLE_LINE_LEN_THRESHOLD: usize = 10_000; // minified bundles, etc.

/// Outcome of classifying a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LargeFileMode {
    #[default]
    Normal,
    Large,
}

/// Classify a buffer based on its byte length, line count, and (optionally)
/// sampled per-line lengths. `sampled_line_lengths` are char-lengths of lines
/// that are expensive to compute (e.g. a minified single line); if any exceed
/// `SAMPLE_LINE_LEN_THRESHOLD` the buffer is classified as large.
pub fn classify(byte_len: u64, line_count: usize, sampled_line_lengths: &[usize]) -> LargeFileMode {
    if byte_len > BYTE_LEN_THRESHOLD {
        return LargeFileMode::Large;
    }
    if line_count > LINE_COUNT_THRESHOLD {
        return LargeFileMode::Large;
    }
    if sampled_line_lengths
        .iter()
        .any(|&n| n > SAMPLE_LINE_LEN_THRESHOLD)
    {
        return LargeFileMode::Large;
    }
    LargeFileMode::Normal
}

/// Whether heavy per-frame extras (word-occurrence scans, minimap density
/// sampling, sticky scroll, FIM triggers) should be bypassed for this mode.
pub fn is_heavy_gated(mode: LargeFileMode) -> bool {
    matches!(mode, LargeFileMode::Large)
}

/// Classify the raw file bytes: byte length, newline-delimited line count, and
/// whether any single line exceeds the minified-line threshold.
pub fn classify_bytes(bytes: &[u8]) -> LargeFileMode {
    let byte_len = bytes.len() as u64;
    let line_count = bytes.iter().filter(|&&b| b == b'\n').count() + 1;
    let has_huge_line = bytes
        .split(|&b| b == b'\n')
        .any(|l| l.len() > SAMPLE_LINE_LEN_THRESHOLD);
    let sampled = if has_huge_line {
        &[SAMPLE_LINE_LEN_THRESHOLD + 1][..]
    } else {
        &[][..]
    };
    classify(byte_len, line_count, sampled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_file_stays_normal() {
        assert_eq!(classify(10_000, 100, &[]), LargeFileMode::Normal);
    }

    #[test]
    fn over_byte_threshold_is_large() {
        assert_eq!(
            classify(BYTE_LEN_THRESHOLD + 1, 1, &[]),
            LargeFileMode::Large
        );
    }

    #[test]
    fn at_byte_threshold_is_normal() {
        assert_eq!(classify(BYTE_LEN_THRESHOLD, 1, &[]), LargeFileMode::Normal);
    }

    #[test]
    fn over_line_threshold_is_large() {
        assert_eq!(
            classify(1, LINE_COUNT_THRESHOLD + 1, &[]),
            LargeFileMode::Large
        );
    }

    #[test]
    fn minified_long_line_is_large() {
        assert_eq!(
            classify(1, 1, &[SAMPLE_LINE_LEN_THRESHOLD + 1]),
            LargeFileMode::Large
        );
    }

    #[test]
    fn long_line_at_threshold_is_normal() {
        assert_eq!(
            classify(1, 1, &[SAMPLE_LINE_LEN_THRESHOLD]),
            LargeFileMode::Normal
        );
    }

    #[test]
    fn heavy_gated_only_for_large() {
        assert!(!is_heavy_gated(LargeFileMode::Normal));
        assert!(is_heavy_gated(LargeFileMode::Large));
    }

    #[test]
    fn classify_bytes_over_size_is_large() {
        let bytes = vec![b'x'; BYTE_LEN_THRESHOLD as usize + 1];
        assert_eq!(classify_bytes(&bytes), LargeFileMode::Large);
    }

    #[test]
    fn classify_bytes_huge_line_is_large() {
        let bytes = format!("{}\n", "x".repeat(SAMPLE_LINE_LEN_THRESHOLD + 1)).into_bytes();
        assert_eq!(classify_bytes(&bytes), LargeFileMode::Large);
    }
}
