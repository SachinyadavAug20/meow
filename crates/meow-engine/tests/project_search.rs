//! Integration tests for `meow_engine::project_search` using only the public API.

use std::io::Write;

use meow_engine::project_search::{
    CaseSensitivity, MatchMode, Matcher, SearchError, SearchPlan, replace_file, search,
};

fn root_dir() -> std::path::PathBuf {
    static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "meow-project-search-integration-{}-{:06x}",
        std::process::id(),
        n
    ))
}

fn write_file(root: &std::path::Path, rel: &str, contents: &str) -> std::path::PathBuf {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let mut f = std::fs::File::create(&p).unwrap();
    f.write_all(contents.as_bytes()).unwrap();
    p
}

fn literal_plan() -> SearchPlan {
    SearchPlan {
        root: std::path::PathBuf::new(),
        query: String::new(),
        mode: MatchMode::Literal,
        case: CaseSensitivity::Insensitive,
        replacement: String::new(),
        include: Vec::new(),
        exclude: Vec::new(),
        respect_gitignore: false,
        skip_binary: true,
    }
}

#[test]
fn search_counts_and_files() {
    let root = root_dir();
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    write_file(&root, "a.rs", "fn foo() {}\nfn foo() {}\n");
    write_file(&root, "b.rs", "fn bar() {}\n");
    write_file(&root, "c.txt", "foo\nfoo\nfoo\n");

    let mut plan = literal_plan();
    plan.root = root.clone();
    plan.query = "foo".to_string();
    plan.include = vec!["*.rs".to_string()];

    let result = search(&plan).unwrap();
    assert_eq!(result.total_files, 1);
    assert_eq!(result.total_replacements, 2);
    assert_eq!(result.files[0].rel_path, "a.rs");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn exclude_glob_filters_files() {
    let root = root_dir();
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    write_file(&root, "a.rs", "foo\n");
    write_file(&root, "target/b.rs", "foo\n");

    let mut plan = literal_plan();
    plan.root = root.clone();
    plan.query = "foo".to_string();
    plan.exclude = vec!["target/**".to_string()];

    let result = search(&plan).unwrap();
    assert_eq!(result.total_files, 1);
    assert_eq!(result.files[0].rel_path, "a.rs");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn invalid_regex_returns_error_no_panic() {
    let root = root_dir();
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    write_file(&root, "a.rs", "fn foo() {}\n");

    let plan = SearchPlan {
        root: root.clone(),
        query: "[".to_string(),
        mode: MatchMode::Regex,
        case: CaseSensitivity::default(),
        replacement: String::new(),
        include: Vec::new(),
        exclude: Vec::new(),
        respect_gitignore: false,
        skip_binary: true,
    };
    let err = search(&plan).unwrap_err();
    assert!(matches!(err, SearchError::InvalidPattern(_)));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn replace_file_atomic_and_counts() {
    let root = root_dir();
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let p = write_file(&root, "a.rs", "foo foo\nfoo\n");
    let matcher = Matcher::new("foo", MatchMode::Literal, CaseSensitivity::Insensitive).unwrap();
    let n = replace_file(&p, &matcher, "bar").unwrap();
    assert_eq!(n, 3);
    let contents = std::fs::read_to_string(&p).unwrap();
    assert_eq!(contents, "bar bar\nbar\n");

    // No trailing newline preserved.
    let p2 = write_file(&root, "b.rs", "foo foo");
    let n2 = replace_file(&p2, &matcher, "bar").unwrap();
    assert_eq!(n2, 2);
    assert_eq!(std::fs::read_to_string(&p2).unwrap(), "bar bar");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn whole_word_search() {
    let root = root_dir();
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    write_file(&root, "a.rs", "foo bar foo_ foofoo\n");

    let mut plan = literal_plan();
    plan.root = root.clone();
    plan.query = "foo".to_string();
    plan.mode = MatchMode::WholeWord;

    let result = search(&plan).unwrap();
    assert_eq!(result.total_files, 1);
    // Only the leading "foo" is a whole word ("foo_" and "foofoo" excluded).
    assert_eq!(result.total_replacements, 1);

    let _ = std::fs::remove_dir_all(&root);
}
