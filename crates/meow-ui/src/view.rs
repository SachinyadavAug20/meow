use gpui::{ParentElement, Render, Styled, Window};
use meow_core::{CoreError, EditorEngine, GridEvent, RedrawBatch};
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

type EngineArc = Arc<AsyncMutex<Box<dyn EditorEngine<Error = CoreError>>>>;

#[cfg(feature = "gpui")]
pub struct EditorView {
    engine: Option<EngineArc>,
    grid: meow_core::GridBuffer,
    theme: crate::theme::Theme,
    renderer: crate::renderer::Renderer,
    rows: u32,
    cols: u32,
    attached: bool,
}

#[cfg(feature = "gpui")]
impl EditorView {
    pub fn new(_window: &mut Window, _cx: &mut gpui::Context<Self>, engine: EngineArc) -> Self {
        Self {
            engine: Some(engine),
            grid: meow_core::GridBuffer::default(),
            theme: crate::theme::Theme::dark(),
            renderer: crate::renderer::Renderer::new(),
            rows: 24,
            cols: 80,
            attached: false,
        }
    }

    pub fn apply_batch(&mut self, batch: RedrawBatch) {
        for event in batch.events {
            match event {
                GridEvent::GridResize { cols, rows } => {
                    self.cols = cols;
                    self.rows = rows;
                    self.grid.resize(rows as usize, cols as usize);
                }
                GridEvent::GridClear { .. } => {
                    self.grid.resize(self.grid.rows(), self.grid.cols());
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
                GridEvent::GridCursorGoto { row, col, .. } => {
                    let _ = self.grid.set_cursor(row as usize, col as usize);
                }
                GridEvent::Flush => {}
                _ => {}
            }
        }
    }
}

#[cfg(feature = "gpui")]
impl Render for EditorView {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        // Attach nvim on first render
        if !self.attached {
            self.attached = true;
            if let Some(engine) = self.engine.as_ref().map(|e| e.clone()) {
                cx.spawn(async move |_this, _cx| {
                    let mut engine = engine.lock().await;
                    let _ = engine.attach(80, 24).await;
                })
                .detach();
            }
        }

        // Drain all pending redraw batches from engine (non-blocking)
        let mut updated = false;
        if let Some(engine_arc) = self.engine.as_ref().map(|e| e.clone()) {
            let lock_result = engine_arc.try_lock();
            if let Ok(mut engine) = lock_result {
                while let Some(batch) = engine.try_next_batch() {
                    self.apply_batch(batch);
                    updated = true;
                }
            }
        }
        if updated {
            cx.notify();
        }

        // Build grid text
        let mut text = String::with_capacity(self.grid.rows() * self.grid.cols());
        for r in 0..self.grid.rows() {
            for c in 0..self.grid.cols() {
                let cell = self
                    .grid
                    .get(r, c)
                    .unwrap_or_else(|_| meow_core::Cell::blank());
                text.push(cell.char);
            }
            text.push('\n');
        }

        let cursor = self.grid.cursor();
        let _status = format!(
            "Cursor: ({}, {}) | {}x{}",
            cursor.row, cursor.col, self.cols, self.rows
        );

        let _ = &self.theme;
        let _ = &self.renderer;

        gpui::div()
            .bg(self.theme.background)
            .text_color(self.theme.foreground)
            .text_size(self.renderer.font_size_px())
            .child(text)
    }
}

#[cfg(not(feature = "gpui"))]
pub struct EditorView;

#[cfg(not(feature = "gpui"))]
impl EditorView {
    pub fn new() -> Self {
        Self
    }
}
