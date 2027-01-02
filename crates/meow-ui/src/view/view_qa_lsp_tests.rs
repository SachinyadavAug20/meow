#[cfg(test)]
mod tests {
    use meow_engine::lsp_state::CompletionKind as EngineCompletionKind;

    #[test]
    fn completion_items_have_expected_kind_labels() {
        let kinds = [
            EngineCompletionKind::Function,
            EngineCompletionKind::Struct,
            EngineCompletionKind::Enum,
            EngineCompletionKind::Variable,
            EngineCompletionKind::Keyword,
            EngineCompletionKind::Module,
        ];
        let labels: Vec<&str> = kinds.iter().map(|k| k.badge_label()).collect();
        assert_eq!(labels, ["fn", "st", "en", "vr", "kw", "md"]);
    }
}
