//! Integration tests for the tab-stop snippet engine (`meow_engine::snippets`).
//! Uses only the public API.

use meow_engine::snippets::{SnippetTemplate, parse_tab_stops};

#[test]
fn parses_bare_dollar_stops() {
    let t: SnippetTemplate = parse_tab_stops("fn $1($2) { $0 }");
    assert_eq!(t.expanded, "fn () {  }");
    assert_eq!(t.stops.len(), 3);
    assert_eq!(t.stops[0].index, 1);
    assert_eq!(t.stops[0].placeholder, "");
    assert_eq!(t.stops[0].byte_range, 3..3);
    assert_eq!(t.stops[0].char_range, 3..3);
    assert_eq!(t.stops[1].index, 2);
    assert_eq!(t.stops[1].byte_range, 4..4);
    assert_eq!(t.stops[2].index, 0);
    assert_eq!(t.stops[2].byte_range, 8..8);
    assert_eq!(t.final_stop, Some(2));
}

#[test]
fn parses_braced_placeholder() {
    let t: SnippetTemplate = parse_tab_stops("fn ${1:name}(${2:args}) -> ${3:ReturnType} { $0 }");
    assert_eq!(t.expanded, "fn name(args) -> ReturnType {  }");
    assert_eq!(t.stops.len(), 4);
    assert_eq!(t.stops[0].index, 1);
    assert_eq!(t.stops[0].placeholder, "name");
    assert_eq!(t.stops[0].byte_range, 3..7);
    assert_eq!(t.stops[0].char_range, 3..7);
    assert_eq!(t.stops[1].index, 2);
    assert_eq!(t.stops[1].placeholder, "args");
    assert_eq!(t.stops[2].index, 3);
    assert_eq!(t.stops[2].placeholder, "ReturnType");
    assert_eq!(t.stops[3].index, 0);
    assert_eq!(t.final_stop, Some(3));
}

#[test]
fn escaped_dollar_is_literal() {
    let t: SnippetTemplate = parse_tab_stops("cost \\$5 = $1");
    assert_eq!(t.expanded, "cost $5 = ");
    assert_eq!(t.stops.len(), 1);
    assert_eq!(t.stops[0].index, 1);
}

#[test]
fn dedupes_repeated_stop_numbers() {
    let t: SnippetTemplate = parse_tab_stops("$1 and $1 again");
    assert_eq!(t.expanded, " and  again");
    assert_eq!(t.stops.len(), 1);
    assert_eq!(t.stops[0].index, 1);
    assert_eq!(t.stops[0].byte_range, 0..0);
}

#[test]
fn lone_dollar_is_literal() {
    let t: SnippetTemplate = parse_tab_stops("price $ only");
    assert_eq!(t.expanded, "price $ only");
    assert!(t.stops.is_empty());
}

#[test]
fn utf8_safe_ranges() {
    let t: SnippetTemplate = parse_tab_stops("héllo $1 wörld ${2:☃} $0");
    assert_eq!(t.expanded, "héllo  wörld ☃ ");
    assert_eq!(t.stops[0].byte_range, 7..7);
    assert_eq!(t.stops[0].char_range, 6..6);
    assert_eq!(t.stops[1].byte_range, 15..18);
    assert_eq!(t.stops[1].char_range, 13..14);
    assert_eq!(t.stops[1].placeholder, "☃");
    assert_eq!(t.stops[2].index, 0);
}

#[test]
fn empty_body() {
    let t: SnippetTemplate = parse_tab_stops("");
    assert_eq!(t.expanded, "");
    assert!(t.stops.is_empty());
    assert_eq!(t.final_stop, None);
}

#[test]
fn malformed_brace_without_colon_ignored() {
    let t: SnippetTemplate = parse_tab_stops("${abc} $1");
    assert_eq!(t.expanded, "${abc} ");
    assert_eq!(t.stops.len(), 1);
    assert_eq!(t.stops[0].index, 1);
}
