fn render_context_toolbar(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let has_buffer = view
        .session
        .workspace
        .active_buffer()
        .and_then(|b| b.path.clone())
        .is_some();

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .child(context_micro_button(
            cx,
            "+ File",
            ContextPillKind::File,
            theme,
            has_buffer,
        ))
        .child(context_micro_button(
            cx,
            "+ Sel",
            ContextPillKind::Sel,
            theme,
            has_buffer,
        ))
        .child(context_micro_button(
            cx,
            "+ Diag",
            ContextPillKind::Diag,
            theme,
            has_buffer,
        ))
        .child(context_micro_button(
            cx,
            "+ Sym",
            ContextPillKind::Sym,
            theme,
            has_buffer,
        ))
        .child(crate::luna::composer_rules::render_rules_badge(
            view, cx, theme,
        ))
}

/// One context-pill micro-button: `theme.fg_primary` on `theme.bg_elevated`
