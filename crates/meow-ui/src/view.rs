use crate::keymap::to_neovim_notation;
use crate::renderer::grid_element;
use gpui::{
    App, FocusHandle, Focusable, InteractiveElement, KeyDownEvent, ParentElement, ScrollWheelEvent,
    Window,
};
use gpui::{Context, Render, Styled};
use meow_core::{EngineHandle, EngineReceiver, GridBuffer, GridEvent, RedrawBatch};

pub struct EditorView {
    engine: Option<EngineHandle>,
    receiver: Option<EngineReceiver>,
    grid: GridBuffer,
    focus_handle: FocusHandle,
    attached: bool,
    cols: u32,
    rows: u32,
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EditorView {
    pub fn new(engine: EngineHandle, receiver: EngineReceiver, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        cx.activate(true);

        Self {
            engine: Some(engine),
            receiver: Some(receiver),
            grid: GridBuffer::default(),
            focus_handle,
            attached: false,
            cols: 80,
            rows: 24,
        }
    }

    fn apply_batch(&mut self, batch: RedrawBatch, cx: &mut Context<Self>) {
        for event in batch.events {
            match event {
                GridEvent::GridResize { cols, rows } => {
                    self.cols = cols;
                    self.rows = rows;
                    self.grid.resize(rows as usize, cols as usize);
                    self.attached = true;
                }
                GridEvent::GridClear { .. } => {
                    self.grid.clear();
                }
                GridEvent::GridLine {
                    row,
                    col_start,
                    cells,
                    ..
                } => {
                    let row = row as usize;
                    for (col, cell) in (col_start as usize..).zip(cells) {
                        let _ = self.grid.set(row, col, cell);
                    }
                }
                GridEvent::GridScroll {
                    top,
                    bot,
                    left,
                    right,
                    rows,
                    ..
                } => {
                    self.grid.scroll(
                        top as usize,
                        bot as usize,
                        left as usize,
                        right as usize,
                        rows,
                    );
                }
                GridEvent::GridCursorGoto { row, col, .. } => {
                    let _ = self.grid.set_cursor(row as usize, col as usize);
                }
                GridEvent::DefaultColorsSet { fg, bg, sp } => {
                    self.grid.set_default_colors(fg, bg, sp);
                }
                GridEvent::ModeChange { mode, .. } => {
                    let shape = match mode.as_str() {
                        "insert" | "cmdline_normal" => meow_core::CursorShape::Vertical,
                        "replace" => meow_core::CursorShape::Horizontal,
                        "normal" | "visual" => meow_core::CursorShape::Block,
                        _ => meow_core::CursorShape::Block,
                    };
                    self.grid.set_cursor_shape(shape);
                }
                GridEvent::Flush => {
                    cx.notify();
                }
                GridEvent::Shutdown => {
                    cx.quit();
                }
                _ => {}
            }
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(key_str) = to_neovim_notation(event)
            && let Some(engine) = &self.engine
        {
            let _ = engine.input(&key_str);
        }
        cx.notify();
    }

    fn handle_scroll_wheel(
        &mut self,
        _event: &ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.notify();
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        // Send Attach on first render
        if !self.attached {
            if let Some(engine) = &self.engine {
                let _ = engine.attach(self.cols, self.rows);
            }
            self.attached = true;
        }

        // Drain pending redraw batches
        let batches: Vec<RedrawBatch> = if let Some(receiver) = &mut self.receiver {
            let mut v = Vec::new();
            while let Some(batch) = receiver.try_recv() {
                v.push(batch);
            }
            v
        } else {
            Vec::new()
        };
        for batch in batches {
            self.apply_batch(batch, cx);
        }

        gpui::div()
            .size_full()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .child(grid_element(&self.grid))
    }
}
