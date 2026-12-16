use crate::markdown::MarkdownSpan;

/// Thematic break: `---`, `***`, `___` possibly with spaces.
pub(crate) fn is_thematic_break(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    let ch = match trimmed.chars().next() {
        Some(ch) => ch,
        None => return false,
    };
    if !matches!(ch, '-' | '*' | '_') {
        return false;
    }
    let non_space = trimmed.chars().filter(|c| *c == ch).count();
    let only = trimmed.chars().all(|c| c == ch || c == ' ');
    non_space >= 3 && only
}

/// List marker detection: returns (ordered, marker_len).
pub(crate) fn parse_list_marker(line: &str) -> Option<(bool, usize)> {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("- ") {
        return Some((false, trimmed.len() - rest.len()));
    }
    if let Some(rest) = trimmed.strip_prefix("* ") {
        return Some((false, trimmed.len() - rest.len()));
    }
    let digits: usize = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let after = &trimmed[digits..];
        if let Some(_rest) = after.strip_prefix(". ") {
            return Some((true, digits + 2));
        }
        if let Some(_rest) = after.strip_prefix(") ") {
            return Some((true, digits + 2));
        }
    }
    None
}

/// Parse a single list item line: returns (checked, content).
pub(crate) fn parse_list_item(line: &str) -> Option<(Option<bool>, &str)> {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("- [x] ") {
        return Some((Some(true), rest));
    }
    if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
        return Some((Some(false), rest));
    }
    let (_ordered, marker_len) = parse_list_marker(line)?;
    let content = trimmed[marker_len..].trim_start();
    Some((None, content))
}

/// Table separator row: `| --- | --- |`.
pub(crate) fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    let cells: Vec<&str> = trimmed.split('|').filter(|c| !c.is_empty()).collect();
    !cells.is_empty()
        && cells.iter().all(|c| {
            let c = c.trim();
            !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
        })
}

/// Parse a table row into cell strings (stripping surrounding pipes).
pub(crate) fn parse_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_start_matches('|').trim_end_matches('|');
    trimmed.split('|').map(|c| c.trim().to_string()).collect()
}

/// Length of the opening fence run (backticks or tildes), or None.
pub(crate) fn fence_prefix_len(line: &str) -> Option<usize> {
    let mut chars = line.chars();
    let first = chars.next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let mut len = 1;
    while chars.next() == Some(first) {
        len += 1;
    }
    Some(len)
}

/// Inline span parser: bold, italic, code, strikethrough, links.
pub(crate) fn parse_inline(text: &str) -> Vec<MarkdownSpan> {
    let mut out: Vec<MarkdownSpan> = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        // Link: [label](url).
        if let Some(rest_after) = rest.strip_prefix('[')
            && let Some(li) = rest_after.find(']')
        {
            let after_label = &rest_after[li + 1..];
            if let Some(rest_after_paren) = after_label.strip_prefix('(')
                && let Some(ui) = rest_after_paren.find(')')
            {
                let label = &rest_after[..li];
                let url = &rest_after_paren[..ui];
                out.push(MarkdownSpan::Link {
                    label: label.to_string(),
                    url: url.to_string(),
                });
                rest = &rest_after_paren[ui + 1..];
                continue;
            }
        }
        // Inline code.
        if let Some(rest_after) = rest.strip_prefix('`')
            && let Some(ei) = rest_after.find('`')
        {
            out.push(MarkdownSpan::Code(rest_after[..ei].to_string()));
            rest = &rest_after[ei + 1..];
            continue;
        }
        // Strikethrough ~~.
        if let Some(rest_after) = rest.strip_prefix("~~")
            && let Some(ei) = rest_after.find("~~")
        {
            let inner = parse_inline(&rest_after[..ei]);
            out.push(MarkdownSpan::Strikethrough { spans: inner });
            rest = &rest_after[ei + 2..];
            continue;
        }
        // Bold **.
        if let Some(rest_after) = rest.strip_prefix("**")
            && let Some(ei) = rest_after.find("**")
        {
            let inner = parse_inline(&rest_after[..ei]);
            out.push(MarkdownSpan::Bold { spans: inner });
            rest = &rest_after[ei + 2..];
            continue;
        }
        // Italic *. Use the UTF-8 byte length of the leading `*` so we never
        // slice at a non-character boundary, and require at least one character
        // between the stars so `**` (bold) and a trailing lone `*` don't
        // collapse into an empty italic span.
        if let Some(rest_after) = rest.strip_prefix('*') {
            let first_len = rest_after.chars().next().map(|c| c.len_utf8()).unwrap_or(0);
            if let Some(ei) = rest_after[first_len..]
                .find('*')
                .map(|e| first_len + e)
                .filter(|&ei| ei > first_len)
            {
                let inner = parse_inline(&rest_after[first_len..ei]);
                out.push(MarkdownSpan::Italic { spans: inner });
                rest = &rest_after[ei + 1..];
                continue;
            }
        }
        // Literal text up to the next special char. `find` returns a *byte*
        // index (not a char index), so slicing is always on a char boundary.
        let special = rest.find(|c| "[`*~".contains(c));
        match special {
            Some(n) => {
                if n > 0 {
                    out.push(MarkdownSpan::Text(rest[..n].to_string()));
                    rest = &rest[n..];
                } else {
                    // n == 0: the current char is a special char that did not
                    // open a valid span (e.g. an unmatched `[`, `` ` ``, `*`,
                    // `**`, or `~~`). Consume it as a single literal character
                    // so `rest` strictly shrinks on every iteration — this is
                    // what prevents an infinite loop on arbitrary input.
                    let ch_len = rest.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                    out.push(MarkdownSpan::Text(rest[..ch_len].to_string()));
                    rest = &rest[ch_len..];
                }
            }
            None => {
                out.push(MarkdownSpan::Text(rest.to_string()));
                rest = "";
            }
        }
    }
    out
}
