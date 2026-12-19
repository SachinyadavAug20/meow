use meow_engine::grep::LiveGrep;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Unique temp dir per test invocation to avoid collisions when tests run
/// in parallel (default `cargo test` uses multiple threads).
fn tmp_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "meow-test-{}-{}-{}",
        name,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ))
}

fn write_tmp(dir: &std::path::Path, name: &str, content: &str) -> std::path::PathBuf {
    let p = dir.join(name);
    fs::write(&p, content).unwrap();
    p
}

#[test]
fn one_match_per_line() {
    let dir = tmp_dir("one_match");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    // Line with many occurrences of the query.
    write_tmp(
        &dir,
        "dup.txt",
        "foo bar foo bar foo\nother line\nfoo only once\n",
    );
    let mut grep = LiveGrep::new(&dir);
    grep.set_query("foo".to_string());
    grep.search();
    assert_eq!(grep.matches.len(), 2, "expected one match per line");
    assert_eq!(grep.matches[0].line_num, 0);
    assert_eq!(grep.matches[1].line_num, 2);
    // Only one match for line 0 (the first occurrence).
    assert_eq!(grep.matches.iter().filter(|m| m.line_num == 0).count(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn skips_lockfiles_and_huge_files() {
    let dir = tmp_dir("skip");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    write_tmp(&dir, "Cargo.lock", "foo\nfoo\nfoo\n");
    write_tmp(&dir, "small.rs", "foo fn bar\n");
    // A file larger than MAX_FILE_BYTES.
    let big = "x".repeat(meow_engine::grep::MAX_FILE_BYTES as usize + 1) + "\nfoo\n";
    write_tmp(&dir, "huge.log", &big);
    let mut grep = LiveGrep::new(&dir);
    grep.set_query("foo".to_string());
    grep.search();
    let paths: Vec<String> = grep
        .matches
        .iter()
        .map(|m| m.path.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert!(
        !paths.iter().any(|p| p == "Cargo.lock"),
        "lockfiles must be skipped: {paths:?}"
    );
    assert!(
        !paths.iter().any(|p| p == "huge.log"),
        "oversized files must be skipped: {paths:?}"
    );
    assert!(
        paths.iter().any(|p| p == "small.rs"),
        "small.rs must match: {paths:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn caps_at_max_matches() {
    let dir = tmp_dir("cap");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    // Create many files each with one matching line.
    for i in 0..(meow_engine::grep::MAX_MATCHES + 50) {
        write_tmp(
            &dir,
            &format!("file_{i:04}.txt"),
            &format!("match_query_here\n"),
        );
    }
    let mut grep = LiveGrep::new(&dir);
    grep.set_query("match_query_here".to_string());
    grep.search();
    assert!(
        grep.matches.len() <= meow_engine::grep::MAX_MATCHES,
        "matches must be capped at {}, got {}",
        meow_engine::grep::MAX_MATCHES,
        grep.matches.len()
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn smart_case_behavior() {
    let dir = tmp_dir("smart");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    write_tmp(&dir, "case.txt", "Hello World\nhello world\nHELLO WORLD\n");
    // Lowercase query → case-insensitive, matches all 3 lines.
    let mut grep = LiveGrep::new(&dir);
    grep.set_query("hello".to_string());
    grep.search();
    assert_eq!(grep.matches.len(), 3, "lowercase query is case-insensitive");
    // Uppercase query → case-sensitive, matches only "Hello World".
    let mut grep = LiveGrep::new(&dir);
    grep.set_query("Hello".to_string());
    grep.search();
    assert_eq!(grep.matches.len(), 1, "uppercase query is case-sensitive");
    assert_eq!(grep.matches[0].line_num, 0);
    let _ = fs::remove_dir_all(&dir);
}
