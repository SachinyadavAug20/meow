//! File Explorer panel UI — Wave 4 daily-driver workspace tree.
//!
//! Renders the explorer sidebar: header toolbar (New File / New Folder /
//! Collapse All / Reveal Active File / Refresh), inline live tree filter,
//! scrollable git-decorated tree rows, and a right-click context menu
//! (FocusStack-layered, viewport-clamped). All geometry uses the sharp
//! 0px corporate grid and `theme.*` tokens — zero hardcoded hex colors.

mod context_menu;
mod delete_modal;
mod filter;
mod header;
mod inline_input;
mod rows;

use crate::{
    explorer::context_menu::ExplorerContextMenu,
    explorer::delete_modal::{DeleteConfirm, render_delete_confirm_modal},
    explorer::filter::FilterState,
    explorer::header::HeaderState,
    explorer::rows::render_explorer_rows,
    project_search_ui::view::render_search_panel,
    theme::Theme,
    view::EditorView,
};
use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::git_status::GitStatus;

/// Persistent UI-only explorer panel state (selection, filter, expanded set,
/// context menu) layered on top of the pure `meow_engine::explorer::FileExplorer`.
#[derive(Clone, Default)]
pub struct ExplorerPanelState {
    /// Whether the explorer panel is open.
    pub open: bool,
    /// Inline tree filter text.
    pub filter: FilterState,
    /// Header toolbar interaction state (hovered button id).
    pub header: HeaderState,
    /// Open context menu, if any.
    pub context_menu: Option<ExplorerContextMenu>,
    /// Open delete-confirmation modal, if any.
    pub delete_confirm: Option<DeleteConfirm>,
    /// Scroll handle for the tree list.
    pub scroll: ScrollHandle,
}

impl ExplorerPanelState {
    pub fn new() -> Self {
        Self {
            open: false,
            filter: FilterState::new(),
            header: HeaderState::new(),
            context_menu: None,
            delete_confirm: None,
            scroll: ScrollHandle::new(),
        }
    }
}

impl EditorView {
    /// Render the full explorer panel (header + filter + tree + context menu).
    ///
    /// Replaces the legacy sidebar-based explorer rendering. Sharp `0px`
    /// corners, crisp `1px` dividers, `theme.*` tokens throughout.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_explorer_panel(
        &self,
        sidebar_width: f32,
        git_status: &GitStatus,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        // Project Search panel takes over the sidebar slot when open.
        if self.session.workspace.search_panel_open {
            return render_search_panel(self, theme, cx);
        }

        let sidebar_w = sidebar_width.clamp(180.0, 480.0);
        let workspace = &self.session.workspace;

        // Snapshot explorer data before handing out shared borrows to the
        // header/filter/rows sub-renderers (all mutation happens via `this`
        // inside the event handlers, not during render).
        let (items, selected) = if let Some(explorer) = &self.session.explorer {
            (explorer.items.clone(), explorer.selected)
        } else {
            (
                meow_engine::workspace_tree::flatten_file_tree(&workspace.file_tree),
                0,
            )
        };
        let active_path = workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .map(|p| p.to_path_buf());

        let visible_indexes = if let Some(explorer) = &self.session.explorer {
            meow_engine::explorer_filter::visible_row_indexes(explorer)
        } else {
            (0..items.len()).collect::<Vec<_>>()
        };

        let header = EditorView::render_explorer_header(theme, cx, &self.explorer_panel.header);

        // Inline create/rename input row (shown when an explorer prompt is
        // active), validated live via `explorer_validate`.
        let inline_input = EditorView::render_explorer_inline_input(self, theme);

        let filter = EditorView::render_explorer_filter(theme, cx, &self.explorer_panel.filter);

        let tree = render_explorer_rows(
            theme,
            cx,
            &items,
            &visible_indexes,
            selected,
            active_path.as_deref(),
            git_status,
        );

        let body = div()
            .id("explorer-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.explorer_panel.scroll)
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .child(filter)
            .child(inline_input)
            .children(tree);

        let mut panel = div()
            .w(px(sidebar_w))
            .h_full()
            .flex_shrink_0()
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_r_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .rounded_none()
            .overflow_hidden()
            .flex()
            .flex_col()
            .min_h_0()
            .child(header)
            .child(body);

        // Context menu overlay (FocusStack layered, viewport-clamped).
        if let Some(menu) = &self.explorer_panel.context_menu {
            panel = panel.child(EditorView::render_explorer_context_menu(theme, cx, menu));
        }

        // Delete confirmation modal overlay (FocusStack layered).
        if let Some(confirm) = &self.explorer_panel.delete_confirm {
            panel = panel.child(render_delete_confirm_modal(
                theme,
                cx,
                confirm,
                self.viewport_w,
                self.viewport_h,
            ));
        }

        panel
    }
}
