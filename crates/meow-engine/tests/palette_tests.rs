use meow_engine::palette::PaletteRegistry;

#[test]
fn palette_has_built_in_commands() {
    let registry = PaletteRegistry::all();
    assert!(!registry.commands.is_empty());
    let ids: Vec<&str> = registry.commands.iter().map(|c| c.id.as_str()).collect();
    assert!(ids.contains(&"theme.select"));
    assert!(ids.contains(&"explorer.toggle"));
    assert!(ids.contains(&"setting.soft-wrap"));
}

#[test]
fn palette_filter_matches_title_category_and_id() {
    let registry = PaletteRegistry::all();
    let all = registry.filter("").len();
    let theme = registry.filter("theme").len();
    let grep = registry.filter("grep").len();
    let soft = registry.filter("soft wrap").len();
    assert!(theme > 0 && theme <= all);
    assert!(grep > 0);
    assert_eq!(soft, 1);
    assert_eq!(registry.filter("").len(), all);
}

#[test]
fn palette_filter_is_case_insensitive() {
    let registry = PaletteRegistry::all();
    assert_eq!(
        registry.filter("THEME").len(),
        registry.filter("theme").len()
    );
}

#[test]
fn palette_find_by_id() {
    let registry = PaletteRegistry::all();
    assert!(registry.find("theme.select").is_some());
    assert!(registry.find("does-not-exist").is_none());
}

#[test]
fn palette_empty_registry_filter_does_not_panic() {
    // Simulates the Command Palette opening on the Home Screen with no
    // active buffer and no registered commands. filter("") must return an
    // empty vec without panicking, and filter with any query must also be safe.
    let registry = PaletteRegistry { commands: vec![] };
    assert!(registry.filter("").is_empty());
    assert!(registry.filter("theme").is_empty());
    assert!(registry.find("anything").is_none());
    assert_eq!(registry.ids(), Vec::<String>::new());
}
