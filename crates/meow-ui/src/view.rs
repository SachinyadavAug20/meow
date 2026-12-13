use crate::keymap::to_key_input;
use crate::theme::Theme;
use gpui::{
    App, Background, BorderStyle, Bounds, Corners, Edges, FocusHandle, Focusable, FontWeight, Hsla,
    InteractiveElement, KeyDownEvent, ParentElement, Pixels, ScrollWheelEvent, Styled, Window,
};
use gpui::{Context, Render, px};
use meow_core::{Buffer, EditorCommand, Mode, MoveDirection, Position, Selection};
use meow_engine::{syntax::Highlighter, vim::VimEngine, workspace::Workspace};

const TAB_BAR_HEIGHT: f32 = 34.0;
const STATUS_BAR_HEIGHT: f32 = 26.0;
const SIDEBAR_WIDTH: f32 = 240.0;
const LINE_NUMBER_WIDTH: f32 = 56.0;
const FONT_SIZE: f32 = 14.0;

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

    fn get_buffer_mut(&mut self) -> &mut Buffer {
        self.workspace
            .active_buffer_mut()
            .expect("no active buffer")
    }

    fn apply_command(&mut self, cmd: EditorCommand, cx: &mut Context<Self>) {
        match cmd {
            EditorCommand::InsertText(text) => {
                let buf = self.get_buffer_mut();
                let pos = buf.cursor_position();
                let ch = text.chars().next().unwrap_or(' ');
                let new_pos = buf.insert_char(pos, ch);
                self.selection = Selection::caret(new_pos);
                cx.notify();
            }
            EditorCommand::InsertNewline => {
                let buf = self.get_buffer_mut();
                let pos = buf.cursor_position();
                buf.insert_str(pos, "\n");
                let new_pos = buf.cursor_position();
                self.selection = Selection::caret(new_pos);
                cx.notify();
            }
            EditorCommand::DeleteBackward => {
                let buf = self.get_buffer_mut();
                let pos = buf.cursor_position();
                if pos.col > 0 {
                    let char_idx = buf.pos_to_char(pos);
                    buf.delete_range(char_idx - 1, char_idx);
                    self.selection = Selection::caret(buf.char_to_pos(char_idx - 1));
                    cx.notify();
                }
            }
            EditorCommand::DeleteForward => {
                let buf = self.get_buffer_mut();
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                buf.delete_range(char_idx, char_idx + 1);
                cx.notify();
            }
            EditorCommand::DeleteToEndOfLine => {
                let buf = self.get_buffer_mut();
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if char_idx < line_len {
                    buf.delete_range(char_idx, line_len);
                }
                cx.notify();
            }
            EditorCommand::MoveCursor(dir, count) => {
                let buf = self.get_buffer();
                let mut pos = buf.cursor_position();
                for _ in 0..count {
                    pos = self.move_cursor_in_buffer(buf, pos, &dir);
                }
                self.selection = Selection::caret(pos);
                cx.notify();
            }
            EditorCommand::SetSelection(sel) => {
                self.selection = sel;
                cx.notify();
            }
            EditorCommand::SetMode(mode) => {
                self.vim.mode = mode;
                cx.notify();
            }
            EditorCommand::SaveBuffer => {
                if let Err(e) = self.get_buffer_mut().save() {
                    self.workspace.set_status(format!("Save failed: {e}"));
                } else {
                    self.workspace.set_status("Saved".to_string());
                }
                cx.notify();
            }
            EditorCommand::SaveBufferAs(path) => {
                match self.get_buffer_mut().save_as(path) {
                    Ok(()) => self.workspace.set_status("Saved".to_string()),
                    Err(e) => self.workspace.set_status(format!("Save failed: {e}")),
                }
                cx.notify();
            }
            EditorCommand::OpenFile(path) => {
                self.workspace.open_file(&path);
                cx.notify();
            }
            EditorCommand::CloseBuffer => {
                self.workspace.close_active_buffer();
                cx.notify();
            }
            EditorCommand::NextBuffer => {
                self.workspace.next_buffer();
                cx.notify();
            }
            EditorCommand::PrevBuffer => {
                self.workspace.prev_buffer();
                cx.notify();
            }
            EditorCommand::ToggleSidebar => {
                self.workspace.toggle_sidebar();
                cx.notify();
            }
            EditorCommand::OpenFilePicker => {
                self.vim.mode = meow_core::Mode::FilePicker;
                cx.notify();
            }
            EditorCommand::Quit => {
                cx.quit();
            }
            EditorCommand::Undo => {
                if let Some(new_pos) = self.get_buffer_mut().undo() {
                    self.selection = Selection::caret(new_pos);
                }
                cx.notify();
            }
            EditorCommand::Redo => {
                if let Some(new_pos) = self.get_buffer_mut().redo() {
                    self.selection = Selection::caret(new_pos);
                }
                cx.notify();
            }
            EditorCommand::StatusMessage(msg) => {
                self.workspace.set_status(msg);
                cx.notify();
            }
            EditorCommand::DeleteSelection => {
                let buf = self.get_buffer_mut();
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                if char_idx < buf.len_chars() {
                    buf.delete_range(char_idx, char_idx + 1);
                }
                cx.notify();
            }
        }
    }

    fn move_cursor_in_buffer(&self, buf: &Buffer, pos: Position, dir: &MoveDirection) -> Position {
        let line_count = buf.line_count();
        if line_count == 0 {
            return pos;
        }

        match dir {
            MoveDirection::Left => {
                if pos.col > 0 {
                    Position {
                        line: pos.line,
                        col: pos.col - 1,
                    }
                } else if pos.line > 0 {
                    let prev_line = pos.line - 1;
                    let prev_len = buf.line_len(prev_line).unwrap_or(0);
                    Position {
                        line: prev_line,
                        col: prev_len,
                    }
                } else {
                    pos
                }
            }
            MoveDirection::Right => {
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if pos.col < line_len {
                    Position {
                        line: pos.line,
                        col: pos.col + 1,
                    }
                } else if pos.line < line_count - 1 {
                    Position {
                        line: pos.line + 1,
                        col: 0,
                    }
                } else {
                    pos
                }
            }
            MoveDirection::Up => {
                if pos.line > 0 {
                    let new_line = pos.line - 1;
                    let new_line_len = buf.line_len(new_line).unwrap_or(0);
                    let col = pos.col.min(new_line_len);
                    Position {
                        line: new_line,
                        col,
                    }
                } else {
                    pos
                }
            }
            MoveDirection::Down => {
                if pos.line < line_count - 1 {
                    let new_line = pos.line + 1;
                    let new_line_len = buf.line_len(new_line).unwrap_or(0);
                    let col = pos.col.min(new_line_len);
                    Position {
                        line: new_line,
                        col,
                    }
                } else {
                    pos
                }
            }
            MoveDirection::LineStart => Position {
                line: pos.line,
                col: 0,
            },
            MoveDirection::LineEnd => {
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                Position {
                    line: pos.line,
                    col: line_len,
                }
            }
            MoveDirection::DocumentStart => Position::origin(),
            MoveDirection::DocumentEnd => {
                let last_line = line_count - 1;
                let last_len = buf.line_len(last_line).unwrap_or(0);
                Position {
                    line: last_line,
                    col: last_len,
                }
            }
            MoveDirection::WordForward => Position {
                line: pos.line,
                col: pos.col + 1,
            },
            MoveDirection::WordBackward => {
                if pos.col > 0 {
                    Position {
                        line: pos.line,
                        col: pos.col - 1,
                    }
                } else {
                    pos
                }
            }
            MoveDirection::PageUp => Position {
                line: pos.line.saturating_sub(10),
                col: pos.col,
            },
            MoveDirection::PageDown => Position {
                line: pos.line + 10,
                col: pos.col,
            },
            MoveDirection::HalfPageUp => Position {
                line: pos.line.saturating_sub(5),
                col: pos.col,
            },
            MoveDirection::HalfPageDown => Position {
                line: pos.line + 5,
                col: pos.col,
            },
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
        event: &KeyDownEvent,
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
        event: &ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let vertical = event.delta.pixel_delta(gpui::px(FONT_SIZE)).y.to_f64();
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

    fn paint_quad(window: &mut gpui::Window, bounds: Bounds<Pixels>, color: u32) {
        let quad = gpui::PaintQuad {
            bounds,
            corner_radii: Corners::default(),
            background: Background::from(gpui::rgb(color)),
            border_widths: Edges::default(),
            border_color: Hsla::default(),
            border_style: BorderStyle::default(),
        };
        window.paint_quad(quad);
    }

    fn make_run(
        text: &str,
        font: &gpui::Font,
        color: u32,
        italic: bool,
        bold: bool,
    ) -> gpui::TextRun {
        let mut f = font.clone();
        if bold {
            f = f.bold();
        }
        if italic {
            f = f.italic();
        }
        gpui::TextRun {
            len: text.len(),
            font: f,
            color: gpui::rgb(color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }
    }

    fn measure_cell_metrics(window: &Window, width: f32, height: f32) -> (f32, f32) {
        if width <= 0.0 || height <= 0.0 {
            return (6.0, 12.0);
        }

        let text_system = window.text_system();
        let font = gpui::font("FiraCode Nerd Font");
        let font_id = text_system.resolve_font(&font);
        let font_size = gpui::px(FONT_SIZE);

        let cell_w = text_system
            .advance(font_id, font_size, 'M')
            .map(|s| s.width.to_f64() as f32)
            .unwrap_or(6.0)
            .max(6.0);

        let cell_h = text_system.ascent(font_id, font_size).to_f64() as f32
            + text_system.descent(font_id, font_size).to_f64().abs() as f32;
        let cell_h = cell_h.max(12.0);

        (cell_w, cell_h)
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_row_owned(
        window: &mut gpui::Window,
        cx: &mut gpui::App,
        line_text: &str,
        spans: &[meow_core::HighlightSpan],
        origin_x: f32,
        y: f32,
        _cell_w: f32,
        cell_h: f32,
        font: &gpui::Font,
        scroll_left: usize,
        theme: &Theme,
    ) {
        let mut runs: Vec<gpui::TextRun> = Vec::new();
        let mut last_end = 0;
        for span in spans {
            if span.start_byte > last_end {
                let segment = &line_text[last_end..span.start_byte];
                runs.push(Self::make_run(
                    segment,
                    font,
                    theme.foreground,
                    false,
                    false,
                ));
            }
            let segment = &line_text[span.start_byte..span.end_byte];
            runs.push(Self::make_run(
                segment,
                font,
                Highlighter::color_for(span.kind),
                span.kind == meow_core::TokenKind::Comment,
                false,
            ));
            last_end = span.end_byte;
        }
        if last_end < line_text.len() {
            let segment = &line_text[last_end..];
            runs.push(Self::make_run(
                segment,
                font,
                theme.foreground,
                false,
                false,
            ));
        }

        let row_text: String = line_text.chars().skip(scroll_left).collect();

        if !row_text.is_empty() {
            let text = gpui::SharedString::new(row_text);
            let shaped = window
                .text_system()
                .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
            let _ = shaped.paint(
                gpui::point(px(origin_x + LINE_NUMBER_WIDTH), px(y)),
                gpui::px(cell_h),
                window,
                cx,
            );
        }
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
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
        let mode_color = gpui::rgb(self.theme.mode_color(self.vim.mode));
        let vim_mode = self.vim.mode;
        let theme = self.theme.clone();
        let theme_ui = theme.clone();
        let theme_status = theme.clone();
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
        let mut visible_lines: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = Vec::new();
        let visible_rows_est = 100;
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

        gpui::div()
            .flex()
            .flex_col()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.background)))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .child(
                gpui::div()
                    .h(gpui::px(TAB_BAR_HEIGHT))
                    .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
                    .flex()
                    .items_center()
                    .pl(gpui::px(12.0))
                    .children(
                        tab_labels
                            .into_iter()
                            .map(|label| gpui::div().text_color(gpui::rgb(0x9aa5b1)).child(label)),
                    ),
            )
            .child(
                gpui::div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(if sidebar_open {
                        gpui::div()
                            .w(gpui::px(SIDEBAR_WIDTH))
                            .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
                            .border_r_1()
                            .child(gpui::div().p_2().text_sm().child("📁 Explorer"))
                    } else {
                        gpui::div()
                    })
                    .child(
                        gpui::canvas(
                            move |bounds, window, _cx| {
                                let width = bounds.size.width.to_f64() as f32;
                                let height = bounds.size.height.to_f64() as f32;
                                let (cell_w, cell_h) =
                                    Self::measure_cell_metrics(window, width, height);
                                let theme_for_tuple = theme_ui.clone();
                                (
                                    cell_w,
                                    cell_h,
                                    gpui::font("FiraCode Nerd Font"),
                                    visible_lines.clone(),
                                    cursor_pos,
                                    selection,
                                    scroll_top,
                                    theme_for_tuple,
                                    vim_mode,
                                    cursor_visible,
                                    line_count,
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
                            ),
                                  window,
                                  cx| {
                                let origin_x = bounds.origin.x.to_f64() as f32;
                                let origin_y = bounds.origin.y.to_f64() as f32;
                                let w = bounds.size.width.to_f64() as f32;
                                let h = bounds.size.height.to_f64() as f32;

                                Self::paint_quad(window, bounds, theme.background);

                                Self::paint_quad(
                                    window,
                                    Bounds::new(
                                        gpui::point(px(origin_x), px(origin_y)),
                                        gpui::size(px(LINE_NUMBER_WIDTH), px(h)),
                                    ),
                                    theme.gutter_bg,
                                );

                                let active_y = origin_y
                                    + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;
                                if active_y >= origin_y && active_y < origin_y + h {
                                    Self::paint_quad(
                                        window,
                                        Bounds::new(
                                            gpui::point(
                                                px(origin_x + LINE_NUMBER_WIDTH),
                                                px(active_y),
                                            ),
                                            gpui::size(px(w - LINE_NUMBER_WIDTH), px(cell_h)),
                                        ),
                                        theme.active_line,
                                    );
                                }

                                if !selection.is_empty() {
                                    let sel = selection;
                                    let start = sel.start();
                                    let end = sel.end();
                                    for row in start.line..=end.line {
                                        let row_y =
                                            origin_y + (row as f32 - scroll_top as f32) * cell_h;
                                        if row_y < origin_y || row_y >= origin_y + h {
                                            continue;
                                        }
                                        let x_start = if row == start.line {
                                            origin_x + LINE_NUMBER_WIDTH + start.col as f32 * cell_w
                                        } else {
                                            origin_x + LINE_NUMBER_WIDTH
                                        };
                                        let x_end = if row == end.line {
                                            origin_x + LINE_NUMBER_WIDTH + end.col as f32 * cell_w
                                        } else {
                                            origin_x + LINE_NUMBER_WIDTH + 2000.0
                                        };
                                        Self::paint_quad(
                                            window,
                                            Bounds::new(
                                                gpui::point(px(x_start), px(row_y)),
                                                gpui::size(px(x_end - x_start), px(cell_h)),
                                            ),
                                            theme.selection,
                                        );
                                    }
                                }

                                let visible_rows = ((h / cell_h).max(1.0)) as usize;
                                for i in 0..visible_rows {
                                    if i >= visible_lines.len() {
                                        break;
                                    }
                                    let (row, line_text, spans) = &visible_lines[i];
                                    let _ = row;
                                    let row_y = origin_y + (i as f32) * cell_h;
                                    Self::paint_row_owned(
                                        window,
                                        cx,
                                        line_text,
                                        spans,
                                        origin_x,
                                        row_y,
                                        cell_w,
                                        cell_h,
                                        &font,
                                        scroll_left,
                                        &theme,
                                    );
                                }

                                let cursor_x =
                                    origin_x + LINE_NUMBER_WIDTH + cursor_pos.col as f32 * cell_w;
                                let cursor_y = origin_y
                                    + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;

                                if cursor_visible {
                                    let cursor_color = theme.cursor;
                                    match vim_mode {
                                        Mode::Normal | Mode::Visual | Mode::VisualLine => {
                                            Self::paint_quad(
                                                window,
                                                Bounds::new(
                                                    gpui::point(px(cursor_x), px(cursor_y)),
                                                    gpui::size(px(cell_w), px(cell_h)),
                                                ),
                                                cursor_color,
                                            );
                                            if cursor_pos.line < line_count
                                                && let Some((_, line_text, _)) = visible_lines
                                                    .iter()
                                                    .find(|(r, _, _)| *r == cursor_pos.line)
                                                && let Some(ch) =
                                                    line_text.chars().nth(cursor_pos.col)
                                                && ch != ' '
                                            {
                                                let runs = vec![Self::make_run(
                                                    &ch.to_string(),
                                                    &font,
                                                    theme.background,
                                                    false,
                                                    false,
                                                )];
                                                let text = gpui::SharedString::new(ch.to_string());
                                                let shaped = window.text_system().shape_line(
                                                    text,
                                                    gpui::px(FONT_SIZE),
                                                    &runs,
                                                    None,
                                                );
                                                let _ = shaped.paint(
                                                    gpui::point(px(cursor_x), px(cursor_y)),
                                                    gpui::px(cell_h),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        }
                                        Mode::Insert | Mode::Replace => {
                                            let width = if matches!(vim_mode, Mode::Replace) {
                                                cell_w
                                            } else {
                                                2.0
                                            };
                                            let height = if matches!(vim_mode, Mode::Replace) {
                                                2.0
                                            } else {
                                                cell_h
                                            };
                                            let y_offset = if matches!(vim_mode, Mode::Replace) {
                                                cursor_y + cell_h - 2.0
                                            } else {
                                                cursor_y
                                            };
                                            Self::paint_quad(
                                                window,
                                                Bounds::new(
                                                    gpui::point(px(cursor_x), px(y_offset)),
                                                    gpui::size(px(width), px(height)),
                                                ),
                                                cursor_color,
                                            );
                                        }
                                        _ => {}
                                    }
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(
                gpui::div()
                    .h(gpui::px(STATUS_BAR_HEIGHT))
                    .bg(Background::from(gpui::rgb(theme_status.status_bg)))
                    .flex()
                    .items_center()
                    .pl(gpui::px(12.0))
                    .pr(gpui::px(12.0))
                    .child(
                        gpui::div()
                            .text_color(mode_color)
                            .font_weight(FontWeight::BOLD)
                            .child(mode_label),
                    )
                    .child(gpui::div().text_color(gpui::rgb(0x9aa5b1)).child("  |  "))
                    .child(
                        gpui::div()
                            .text_color(gpui::rgb(theme_status.foreground))
                            .child(status_text),
                    )
                    .child(gpui::div().flex_1())
                    .child(gpui::div().text_color(gpui::rgb(0x9aa5b1)).child(
                        if !status_msg.is_empty() {
                            status_msg
                        } else {
                            "UTF-8".to_string()
                        },
                    )),
            )
    }
}
