use crate::keymap::to_neovim_notation;
use crate::renderer::grid_element;
use crate::theme::Theme;
use gpui::{
    App, AppContext, AsyncApp, Background, FocusHandle, Focusable, InteractiveElement,
    KeyDownEvent, ParentElement, ScrollWheelEvent, Styled, WeakEntity, Window,
};
use gpui::{Context, Entity, Render, Task};
use meow_core::{EngineHandle, EngineReceiver, GridBuffer, GridEvent, RedrawBatch};

const FONT_SIZE: f32 = 14.0;
const MIN_CELL_W: f32 = 6.0;
const MIN_CELL_H: f32 = 12.0;
const MIN_COLS: u32 = 20;
const MIN_ROWS: u32 = 5;

pub struct EditorView {
    engine: Option<EngineHandle>,
    receiver: EngineReceiver,
    grid: GridBuffer,
    theme: Theme,
    focus_handle: FocusHandle,
    attached: bool,
    focused: bool,
    cols: u32,
    rows: u32,
    entity: Option<Entity<Self>>,
    background_task: Option<Task<()>>,
    _resize_subscription: Option<gpui::Subscription>,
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
            receiver,
            grid: GridBuffer::default(),
            theme: Theme::dark(),
            focus_handle,
            attached: false,
            focused: false,
            cols: 80,
            rows: 24,
            entity: None,
            background_task: None,
            _resize_subscription: None,
        }
    }

    /// Measure real cell dimensions from a resolved monospace font so the initial
    /// `cols`/`rows` (and therefore the initial `attach`) are derived from the actual
    /// window bounds rather than a hardcoded guess.
    fn measure_cell_metrics(window: &Window, width: f32, height: f32) -> (f32, f32) {
        if width <= 0.0 || height <= 0.0 {
            return (MIN_CELL_W, MIN_CELL_H);
        }

        let text_system = window.text_system();
        let font = gpui::font("FiraCode Nerd Font");
        let font_id = text_system.resolve_font(&font);
        let font_size = gpui::px(FONT_SIZE);

        let cell_w = text_system
            .advance(font_id, font_size, 'M')
            .map(|s| s.width.to_f64() as f32)
            .unwrap_or(MIN_CELL_W)
            .max(MIN_CELL_W);

        let cell_h = text_system.ascent(font_id, font_size).to_f64() as f32
            + text_system.descent(font_id, font_size).to_f64().abs() as f32;
        let cell_h = cell_h.max(MIN_CELL_H);

        (cell_w, cell_h)
    }

    fn apply_batch(&mut self, batch: RedrawBatch, cx: &mut Context<Self>) {
        let debug = std::env::var("MEOW_DEBUG").is_ok();
        if debug {
            let non_space = batch
                .events
                .iter()
                .filter_map(|e| match e {
                    GridEvent::GridLine { cells, .. } => {
                        Some(cells.iter().filter(|c| c.char != ' ').count())
                    }
                    _ => None,
                })
                .sum::<usize>();
            eprintln!(
                "MEOW_DEBUG: apply_batch events={} grid={}x{} non_space_cells={}",
                batch.events.len(),
                self.grid.cols(),
                self.grid.rows(),
                non_space
            );
        }

        for event in batch.events {
            match event {
                GridEvent::GridResize { cols, rows } => {
                    // Only resize the grid when the dimensions actually changed.
                    if (cols, rows) != (self.cols, self.rows) {
                        if debug {
                            eprintln!(
                                "MEOW_DEBUG: resize({cols}, {rows}) (was {}x{})",
                                self.cols, self.rows
                            );
                        }
                        self.cols = cols;
                        self.rows = rows;
                        self.grid.resize(rows as usize, cols as usize);
                    }
                    // Attach happens exactly once, driven by the first valid paint bounds,
                    // not by grid_resize events.
                    if !self.attached {
                        self.attached = true;
                    }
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

    /// Send `nvim_ui_attach` exactly once, using the real window bounds and measured
    /// cell metrics. Subsequent size changes use `nvim_ui_try_resize` (`Resize`), never
    /// `Attach` again.
    fn maybe_attach(&mut self, window: &Window) {
        if self.attached {
            return;
        }
        let bounds = window.bounds();
        let size = bounds.size;
        let width = size.width.to_f64() as f32;
        let height = size.height.to_f64() as f32;
        if width <= 0.0 || height <= 0.0 {
            return; // Wait for the layout engine to give us a real size.
        }

        let (cell_w, cell_h) = Self::measure_cell_metrics(window, width, height);
        let cols = (width / cell_w).floor() as u32;
        let rows = (height / cell_h).floor() as u32;
        let cols = cols.max(MIN_COLS);
        let rows = rows.max(MIN_ROWS);

        if let Some(engine) = &self.engine {
            let _ = engine.attach(cols, rows);
        }
        self.cols = cols;
        self.rows = rows;
        self.grid.resize(rows as usize, cols as usize);
        self.attached = true;

        if debug() {
            eprintln!(
                "MEOW_DEBUG: attach({cols}, {rows}) cell_w={cell_w:.1} cell_h={cell_h:.1} bounds={width:.1}x{height:.1}"
            );
        }
    }

    /// Start the background redraw task. This runs once on first render. It awaits
    /// `RedrawBatch`es from the engine asynchronously (no polling inside `render()`)
    /// and applies them via `entity.update()`, calling `cx.notify()` only on `Flush`.
    fn spawn_background_task(&mut self, cx: &mut Context<Self>) {
        if self.background_task.is_some() {
            return;
        }
        let entity = cx.entity();
        let app = cx.to_async();
        let receiver = self.receiver.clone();

        self.background_task = Some(cx.spawn(
            move |_this: WeakEntity<Self>, _app: &mut AsyncApp| async move {
                let mut app = app;
                while let Some(batch) = receiver.recv().await {
                    let _ = app.update_entity(&entity, |view, cx| {
                        view.apply_batch(batch, cx);
                    });
                }
            },
        ));
    }

    /// Observe window bounds changes so that Hyprland tiling/resize triggers
    /// `nvim_ui_try_resize` whenever the grid dimensions change. This keeps the
    /// statusline and command line visible at all times.
    fn observe_resize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self._resize_subscription.is_some() {
            return;
        }
        self._resize_subscription =
            Some(cx.observe_window_bounds(window, move |view, window, cx| {
                let bounds = window.bounds();
                let size = bounds.size;
                let width = size.width.to_f64() as f32;
                let height = size.height.to_f64() as f32;
                if width <= 0.0 || height <= 0.0 || !view.attached {
                    return;
                }

                let (cell_w, cell_h) = Self::measure_cell_metrics(window, width, height);
                let new_cols = (width / cell_w).floor() as u32;
                let new_rows = (height / cell_h).floor() as u32;
                let new_cols = new_cols.max(MIN_COLS);
                let new_rows = new_rows.max(MIN_ROWS);

                if (new_cols, new_rows) != (view.cols, view.rows) {
                    if debug() {
                        eprintln!(
                            "MEOW_DEBUG: window resize {}x{} -> {}x{} cells",
                            view.cols, view.rows, new_cols, new_rows
                        );
                    }
                    view.cols = new_cols;
                    view.rows = new_rows;
                    if let Some(engine) = &view.engine {
                        let _ = engine.resize(new_cols, new_rows);
                    }
                    // Resize the local grid immediately so rendering doesn't lag
                    view.grid.resize(new_rows as usize, new_cols as usize);
                    cx.notify();
                }
            }));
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
        event: &ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Convert scroll delta to Neovim mouse wheel input.
        let vertical = event.delta.pixel_delta(gpui::px(FONT_SIZE)).y.to_f64();
        if vertical.abs() < 1.0 {
            return;
        }
        let (button, action) = if vertical > 0.0 {
            ("wheel", "down")
        } else {
            ("wheel", "up")
        };
        if let Some(engine) = &self.engine {
            let _ = engine.mouse(button, action, "", 1, 0, 0);
        }
        cx.notify();
    }
}

fn debug() -> bool {
    std::env::var("MEOW_DEBUG").is_ok()
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        // Store entity handle on first render.
        if self.entity.is_none() {
            self.entity = Some(cx.entity());
        }

        // Attach exactly once on the first render with valid (non-zero) bounds.
        self.maybe_attach(window);

        // Start the event-driven background redraw task (runs once).
        self.spawn_background_task(cx);

        // Observe window bounds for dynamic resize (Hyprland tiling).
        self.observe_resize(window, cx);

        // Focus the view so typing works immediately without clicking first.
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }

        let bg_color = self.theme.background;

        gpui::div()
            .flex()
            .flex_col()
            .size_full()
            .bg(Background::from(bg_color))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .child(grid_element(&self.grid))
    }
}
