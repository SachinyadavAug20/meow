//! Explorer header toolbar — compact icon buttons for file/folder creation,
//! collapse-all, reveal-active-file, and refresh.

use crate::{
    icons::{collapse_all_icon, plus_icon, refresh_icon},
    theme::Theme,
    tokens::{ICON_MD, SPACE_MD, TEXT_CHROME},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful,
    Styled, Window, div, px,
};
use meow_core::Mode;
use meow_engine::explorer::{ExplorerAction, FileExplorer};

/// Hovered header button id, used to render tooltip pills.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum HeaderBtn {
    #[default]
    None,
    NewFile,
    NewFolder,
    CollapseAll,
    Reveal,
    Refresh,
}

#[derive(Clone, Default)]
pub struct HeaderState {
    pub hovered: HeaderBtn,
}

impl HeaderState {
    pub fn new() -> Self {
        Self::default()
    }
}

impl EditorView {
    /// Render the explorer header toolbar.
    ///
    /// Buttons: New File, New Folder, Collapse All, Reveal Active File,
    /// Refresh. Sharp `0px` corners, `theme.*` colors, tooltip pill on hover.
    pub(crate) fn render_explorer_header(
        theme: &Theme,
        cx: &mut Context<Self>,
        state: &HeaderState,
    ) -> Div {
        div()
            .h(px(30.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_b_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .text_size(px(TEXT_CHROME))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(gpui::rgb(theme.fg_primary))
            .child("EXPLORER")
            .child(div().flex_1())
            .child(Self::explorer_header_btn(
                theme,
                cx,
                state,
                HeaderBtn::NewFile,
                plus_icon(ICON_MD),
                "New file",
                |this, cx| {
                    this.session.vim.mode = Mode::FileExplorer;
                    #[allow(clippy::collapsible_if)]
                    if this.session.explorer.is_none() {
                        if let Some(root) = this.session.workspace.root_dir.as_deref() {
                            this.session.explorer = Some(FileExplorer::new(root));
                        }
                    }
                    if let Some(e) = &mut this.session.explorer {
                        e.start_prompt(ExplorerAction::Create);
                    }
                    cx.notify();
                },
            ))
            .child(Self::explorer_header_btn(
                theme,
                cx,
                state,
                HeaderBtn::NewFolder,
                plus_icon(ICON_MD),
                "New folder",
                |this, cx| {
                    this.session.vim.mode = Mode::FileExplorer;
                    #[allow(clippy::collapsible_if)]
                    if this.session.explorer.is_none() {
                        if let Some(root) = this.session.workspace.root_dir.as_deref() {
                            this.session.explorer = Some(FileExplorer::new(root));
                        }
                    }
                    if let Some(e) = &mut this.session.explorer {
                        e.start_prompt(ExplorerAction::Create);
                    }
                    cx.notify();
                },
            ))
            .child(Self::explorer_header_btn(
                theme,
                cx,
                state,
                HeaderBtn::CollapseAll,
                collapse_all_icon(ICON_MD, theme.fg_secondary),
                "Collapse all",
                |this, cx| {
                    if let Some(e) = &mut this.session.explorer {
                        e.expanded.clear();
                        e.refresh();
                    }
                    this.session.workspace.set_status("Explorer collapsed");
                    cx.notify();
                },
            ))
            .child(Self::explorer_header_btn(
                theme,
                cx,
                state,
                HeaderBtn::Reveal,
                refresh_icon(ICON_MD, theme.fg_secondary),
                "Reveal active file",
                |this, cx| {
                    this.reveal_active_file_if_explorer();
                    cx.notify();
                },
            ))
            .child(Self::explorer_header_btn(
                theme,
                cx,
                state,
                HeaderBtn::Refresh,
                refresh_icon(ICON_MD, theme.fg_secondary),
                "Refresh",
                |this, cx| {
                    this.session.workspace.build_file_tree();
                    if let Some(e) = &mut this.session.explorer {
                        e.refresh();
                    }
                    this.session.workspace.set_status("File tree refreshed");
                    cx.notify();
                },
            ))
    }

    /// Single compact explorer header icon button with hover tooltip pill.
    ///
    /// `cx` is borrowed once for both listener registrations; all state
    /// mutation happens via `this: &mut EditorView` inside the handlers.
    fn explorer_header_btn<F>(
        theme: &Theme,
        cx: &mut Context<Self>,
        state: &HeaderState,
        btn: HeaderBtn,
        icon: gpui::Svg,
        label: &'static str,
        on_activate: F,
    ) -> Stateful<Div>
    where
        F: Fn(&mut EditorView, &mut Context<Self>) + 'static,
    {
        let hovered = state.hovered == btn;
        let hovered_id = btn;
        let mut btn_el = div()
            .id(btn.id())
            .w(px(22.0))
            .h(px(22.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_none()
            .cursor_pointer()
            .flex_shrink_0()
            .text_color(if hovered {
                gpui::rgb(theme.fg_primary)
            } else {
                gpui::rgb(theme.fg_secondary)
            })
            .bg(if hovered {
                Background::from(gpui::rgb(theme.bg_hover))
            } else {
                Background::from(gpui::transparent_black())
            })
            .child(icon);

        if hovered {
            btn_el = btn_el.child(
                div()
                    .absolute()
                    .left(px(26.0))
                    .top(px(2.0))
                    .px(px(7.0))
                    .py(px(3.0))
                    .bg(Background::from(gpui::rgb(theme.bg_panel)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .rounded_none()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child(label),
            );
        }

        let handler = move |this: &mut EditorView,
                            _event: &gpui::MouseDownEvent,
                            _window: &mut Window,
                            mut_cx: &mut gpui::Context<Self>| {
            on_activate(this, mut_cx);
            mut_cx.notify();
        };
        let hover_handler = move |this: &mut EditorView,
                                  hovered: &bool,
                                  _window: &mut Window,
                                  _cx: &mut gpui::Context<Self>| {
            this.explorer_panel.header.hovered = if *hovered {
                hovered_id
            } else {
                HeaderBtn::None
            };
        };

        btn_el
            .interactivity()
            .on_mouse_down(MouseButton::Left, cx.listener(handler));
        btn_el.interactivity().on_hover(cx.listener(hover_handler));
        btn_el
    }
}

impl HeaderBtn {
    fn id(self) -> &'static str {
        match self {
            HeaderBtn::NewFile => "explorer-btn-new-file",
            HeaderBtn::NewFolder => "explorer-btn-new-folder",
            HeaderBtn::CollapseAll => "explorer-btn-collapse-all",
            HeaderBtn::Reveal => "explorer-btn-reveal",
            HeaderBtn::Refresh => "explorer-btn-refresh",
            HeaderBtn::None => "explorer-btn-none",
        }
    }
}
