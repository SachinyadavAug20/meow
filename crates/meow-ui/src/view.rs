use crate::{
    canvas, canvas_painting, keymap::to_key_input, overlays, sidebar, status_bar, tab_bar,
    theme::Theme,
};
use canvas_painting::LINE_NUMBER_WIDTH;
use gpui::{
    App, Background, Context, FocusHandle, Focusable, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, Styled, Window, div,
};
use meow_core::{Buffer, EditorCommand, Mode, Position, Selection};
use meow_engine::{syntax::Highlighter, vim::VimEngine, workspace::Workspace};
use std::path::PathBuf;
pub struct EditorView {
    workspace: Workspace,
    vim: VimEngine,
    theme: Theme,
    focus_handle: FocusHandle,
    focused: bool,
    selection: Selection,
    cell_w: f32,
    cell_h: f32,
    screen_rows: usize,
    canvas_origin_x: f32,
    canvas_origin_y: f32,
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
            cell_w: 8.0,
            cell_h: 16.0,
            screen_rows: 30,
            canvas_origin_x: 0.0,
            canvas_origin_y: 0.0,
        }
    }
    fn get_buffer(&self) -> &Buffer {
        self.workspace.active_buffer().expect("no active buffer")
    }
    fn sync_scroll(&mut self, cursor_line: usize) {
        let buf = self.get_buffer();
        let max_top = buf.line_count().saturating_sub(self.screen_rows);
        let top = &mut self.workspace.scroll_top;
        *top = if cursor_line < *top + 4 {
            cursor_line.saturating_sub(4)
        } else if cursor_line >= *top + self.screen_rows.saturating_sub(4) {
            cursor_line - self.screen_rows + 5
        } else {
            *top
        };
        *top = (*top).min(max_top);
    }
    fn handle_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(key_input) = to_key_input(event) {
            for cmd in self.vim.process_key(key_input.to_core_key()) {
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
        if event.delta.pixel_delta(gpui::px(14.0)).y.to_f64().abs() < 1.0 {
            return;
        }
        self.workspace.scroll_top = self.workspace.scroll_top.saturating_add_signed(
            if event.delta.pixel_delta(gpui::px(14.0)).y.to_f64() > 0.0 {
                3
            } else {
                -3
            },
        );
        cx.notify();
    }
    fn handle_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        let canvas_x = event.position.x.to_f64() as f32 - self.canvas_origin_x;
        if canvas_x < 0.0 {
            return;
        }
        let canvas_y = event.position.y.to_f64() as f32 - self.canvas_origin_y;
        let line = (self.workspace.scroll_top as f32 + canvas_y / self.cell_h) as usize;
        let col = if canvas_x <= LINE_NUMBER_WIDTH {
            0
        } else {
            ((canvas_x - LINE_NUMBER_WIDTH) / self.cell_w) as usize
        };
        let pos = self.get_buffer().clamp_pos(Position { line, col }, true);
        if let Some(b) = self.workspace.active_buffer_mut() {
            b.set_cursor_position(pos);
        }
        self.selection = Selection::caret(pos);
        self.vim.mode = Mode::Normal;
        cx.notify();
    }
    pub(crate) fn switch_buffer(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.workspace.buffers.len() {
            self.workspace.active_buffer = idx;
            cx.notify();
        }
    }
    pub(crate) fn open_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.workspace.open_file(&path);
        cx.notify();
    }
    fn apply_command(&mut self, cmd: EditorCommand, cx: &mut Context<Self>) {
        match cmd {
            EditorCommand::SetMode(mode) => {
                let was_input = matches!(self.vim.mode, Mode::Insert | Mode::Replace);
                self.vim.mode = mode;
                if was_input && mode == Mode::Normal {
                    self.workspace.clamp_cursor_to_normal();
                }
            }
            EditorCommand::SetSelection(sel) => self.selection = sel,
            EditorCommand::OpenFilePicker => self.vim.mode = Mode::FilePicker,
            EditorCommand::Quit => cx.quit(),
            other => {
                if let Some(pos) =
                    self.workspace
                        .apply_command(&mut self.vim, &mut self.selection, other)
                {
                    self.selection = Selection::caret(pos);
                    self.sync_scroll(pos.line);
                }
            }
        }
        cx.notify();
    }
    fn update_geometry(&mut self, window: &Window) {
        let bounds = window.bounds();
        (self.cell_w, self.cell_h) = canvas_painting::measure_cell_metrics(
            window,
            bounds.size.width.to_f64() as f32,
            bounds.size.height.to_f64() as f32,
        );
        self.screen_rows = ((bounds.size.height.to_f64()
            - tab_bar::TAB_BAR_HEIGHT as f64
            - status_bar::STATUS_BAR_HEIGHT as f64)
            / self.cell_h as f64)
            .max(5.0) as usize;
        self.canvas_origin_x = if self.workspace.sidebar_open {
            sidebar::SIDEBAR_WIDTH
        } else {
            0.0
        };
        self.canvas_origin_y = tab_bar::TAB_BAR_HEIGHT;
    }
}
impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        self.update_geometry(window);
        let buf = self.get_buffer();
        let buf_title = buf.title().to_string();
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
        let theme = self.theme.clone();
        let cursor_visible = matches!(
            self.vim.mode,
            Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine | Mode::Replace
        );
        let status_msg = self.workspace.status_message.as_deref().unwrap_or("");
        let highlighter = Highlighter::default();
        let visible_lines: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = (0..self
            .screen_rows)
            .map(|i| self.workspace.scroll_top + i)
            .take_while(|&row| row < buf.line_count())
            .map(|row| {
                let line_str = buf.line_str(row).unwrap_or_default();
                let spans = highlighter.highlight_line(buf.language, &line_str);
                (row, line_str, spans)
            })
            .collect();
        let tabs = tab_bar::render_tab_bar(
            &self.workspace.buffers,
            self.workspace.active_buffer,
            &theme,
            cx,
        );
        let dirty_mark = if self.get_buffer().dirty { " [+]" } else { "" };
        let status_text = format!(
            "{dirty_mark} {} | Ln {}, Col {} | {}",
            buf_title,
            buf.cursor_position().line + 1,
            buf.cursor_position().col + 1,
            language_str
        );
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.background)))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .child(tabs)
            .child({
                let mut editor_area = div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(if self.workspace.sidebar_open {
                        sidebar::render_sidebar_container(&theme)
                            .child(sidebar::render_sidebar_header(&theme))
                            .children(sidebar::render_file_entries(
                                &self.workspace.file_tree,
                                &theme,
                                cx,
                            ))
                    } else {
                        div()
                    })
                    .child(canvas::render_canvas(canvas::CanvasProps {
                        visible_lines: visible_lines.clone(),
                        cursor_pos: buf.cursor_position(),
                        selection: self.selection,
                        scroll_top: self.workspace.scroll_top,
                        vim_mode: self.vim.mode,
                        cursor_visible,
                        line_count: buf.line_count(),
                        scroll_left: self.workspace.scroll_left,
                        show_relative: self.workspace.show_relative_numbers,
                        theme: theme.clone(),
                        font: gpui::font("FiraCode Nerd Font"),
                    }));
                editor_area
                    .interactivity()
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down));
                editor_area
            })
            .child(if matches!(self.vim.mode, Mode::Command) {
                overlays::render_command_bar(&self.vim, &theme)
            } else {
                div()
            })
            .child(if matches!(self.vim.mode, Mode::Search { .. }) {
                overlays::render_search_bar(&self.vim, &theme)
            } else {
                div()
            })
            .child(status_bar::render_status_bar(
                &mode_label,
                mode_color,
                &status_text,
                status_msg,
                &theme,
            ))
            .child(if matches!(self.vim.mode, Mode::FilePicker) {
                overlays::render_file_picker(window, &self.vim, &self.workspace, &theme)
            } else {
                div()
            })
    }
}
