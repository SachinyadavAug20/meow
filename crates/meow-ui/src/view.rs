use crate::{
    canvas::EditorCanvas, canvas_painting, keymap::to_key_input, overlays, sidebar, status_bar,
    tab_bar, theme::Theme,
};
use gpui::{
    App, Background, Context, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window, div,
};
use meow_core::{Buffer, EditorCommand, Mode, Position, Selection};
use meow_engine::{syntax::Highlighter, vim::VimEngine, workspace::Workspace};

pub struct EditorView {
    workspace: Workspace,
    vim: VimEngine,
    theme: Theme,
    focus_handle: FocusHandle,
    focused: bool,
    selection: Selection,
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EditorView {
    pub fn new(workspace: Workspace, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        cx.activate(true);

        Self {
            workspace,
            vim: VimEngine::new(),
            theme: Theme::dark(),
            focus_handle,
            focused: false,
            selection: Selection::caret(Position::origin()),
        }
    }

    fn get_buffer(&self) -> &Buffer {
        self.workspace.active_buffer().expect("no active buffer")
    }

    fn apply_command(&mut self, cmd: EditorCommand, cx: &mut Context<Self>) {
        match cmd {
            EditorCommand::SetMode(mode) => {
                self.vim.mode = mode;
                cx.notify();
            }
            EditorCommand::SetSelection(sel) => {
                self.selection = sel;
                cx.notify();
            }
            EditorCommand::MoveCursor(dir, count) => {
                let buf = self.get_buffer();
                let mut pos = buf.cursor_position();
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                self.selection = Selection::caret(pos);
                cx.notify();
            }
            EditorCommand::OpenFilePicker => {
                self.vim.mode = Mode::FilePicker;
                cx.notify();
            }
            EditorCommand::Quit => {
                cx.quit();
            }
            other => {
                if let Some(new_pos) = self.workspace.apply_command(other) {
                    self.selection = Selection::caret(new_pos);
                }
                cx.notify();
            }
        }
    }

    fn cursor_visible(&self) -> bool {
        matches!(
            self.vim.mode,
            Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine | Mode::Replace
        )
    }

    fn handle_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(key_input) = to_key_input(event) {
            let vim_key = key_input.to_core_key();
            let cmds = self.vim.process_key(vim_key);
            for cmd in cmds {
                self.apply_command(cmd, cx);
            }
        }
        cx.notify();
    }

    fn handle_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let vertical = event.delta.pixel_delta(gpui::px(14.0)).y.to_f64();
        if vertical.abs() < 1.0 {
            return;
        }
        let scroll_lines = if vertical > 0.0 { 3 } else { -3 };
        let new_top = self
            .workspace
            .scroll_top
            .saturating_add_signed(scroll_lines);
        self.workspace.scroll_top = new_top;
        cx.notify();
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }

        let buf = self.get_buffer();
        let buf_title = buf.title().to_string();
        let cursor_pos = buf.cursor_position();
        let line_count = buf.line_count();
        let language_str = match buf.language {
            meow_core::Language::Rust => "Rust",
            meow_core::Language::Toml => "TOML",
            meow_core::Language::TypeScript => "TypeScript",
            meow_core::Language::JavaScript => "JavaScript",
            meow_core::Language::Python => "Python",
            meow_core::Language::Go => "Go",
            meow_core::Language::Json => "JSON",
            meow_core::Language::Markdown => "Markdown",
            meow_core::Language::PlainText => "Text",
        }
        .to_string();
        let mode_label = self.vim.mode_label().to_string();
        let mode_color = self.theme.mode_color(self.vim.mode);
        let vim_mode = self.vim.mode;
        let theme = self.theme.clone();
        let cursor_visible = self.cursor_visible();
        let selection = self.selection;
        let scroll_top = self.workspace.scroll_top;
        let scroll_left = self.workspace.scroll_left;
        let sidebar_open = self.workspace.sidebar_open;
        let status_msg = self
            .workspace
            .status_message
            .as_deref()
            .unwrap_or("")
            .to_string();

        let highlighter = Highlighter::default();
        let visible_rows_est = 100;
        let mut visible_lines: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = Vec::new();
        for i in 0..visible_rows_est {
            let row = scroll_top + i;
            if row >= line_count {
                break;
            }
            let line_str = buf.line_str(row).unwrap_or_default();
            let spans = highlighter.highlight_line(buf.language, &line_str);
            visible_lines.push((row, line_str, spans));
        }

        let tab_labels: Vec<String> = self
            .workspace
            .buffers
            .iter()
            .map(|b| {
                let dirty_mark = if b.dirty { " ●" } else { "" };
                format!("{}{}", b.title(), dirty_mark)
            })
            .collect();

        let status_text = format!(
            "{} | {} | Ln {}, Col {} | {}",
            mode_label,
            buf_title,
            cursor_pos.line + 1,
            cursor_pos.col + 1,
            language_str
        );

        let theme_for_canvas = theme.clone();
        let font = gpui::font("FiraCode Nerd Font");

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.background)))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .child(tab_bar::render_tab_bar(&tab_labels, &theme))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(if sidebar_open {
                        sidebar::render_sidebar(true, &theme)
                    } else {
                        div()
                    })
                    .child(
                        gpui::canvas(
                            move |bounds, window, _cx| {
                                let width = bounds.size.width.to_f64() as f32;
                                let height = bounds.size.height.to_f64() as f32;
                                let (cell_w, cell_h) =
                                    canvas_painting::measure_cell_metrics(window, width, height);
                                (
                                    cell_w,
                                    cell_h,
                                    font.clone(),
                                    visible_lines.clone(),
                                    cursor_pos,
                                    selection,
                                    scroll_top,
                                    theme_for_canvas.clone(),
                                    vim_mode,
                                    cursor_visible,
                                    line_count,
                                    scroll_left,
                                )
                            },
                            move |bounds,
                                  (
                                cell_w,
                                cell_h,
                                font,
                                visible_lines,
                                cursor_pos,
                                selection,
                                scroll_top,
                                theme,
                                vim_mode,
                                cursor_visible,
                                line_count,
                                scroll_left,
                            ),
                                  window,
                                  cx| {
                                let mut canvas = EditorCanvas::new(theme);
                                canvas.paint(
                                    bounds,
                                    window,
                                    cx,
                                    cell_w,
                                    cell_h,
                                    &font,
                                    &visible_lines,
                                    cursor_pos,
                                    selection,
                                    scroll_top,
                                    vim_mode,
                                    cursor_visible,
                                    line_count,
                                    scroll_left,
                                );
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(status_bar::render_status_bar(
                &mode_label,
                mode_color,
                &status_text,
                &status_msg,
                &theme,
            ))
            .child(overlays::render_overlays())
    }
}
