use meow_core::{Cell, GridEvent, HighlightAttr, RedrawBatch};
use rmpv::Value;

pub struct RedrawParser {
    batch: RedrawBatch,
    highlight_attrs: Vec<HighlightAttr>,
}

impl RedrawParser {
    pub fn new() -> Self {
        Self {
            batch: RedrawBatch::new(),
            highlight_attrs: Vec::new(),
        }
    }

    /// Parse a nvim notification `[method, params]` into a GridEvent.
    /// Returns `None` if the notification should be ignored.
    pub fn parse_notification(&mut self, method: &str, params: &[Value]) -> Option<GridEvent> {
        match method {
            "grid_resize" => self.parse_grid_resize(params),
            "grid_line" => self.parse_grid_line(params),
            "grid_clear" => self.parse_grid_clear(params),
            "grid_scroll" => self.parse_grid_scroll(params),
            "grid_cursor_goto" => self.parse_grid_cursor_goto(params),
            "hl_attr_define" => self.parse_hl_attr_define(params),
            "mode_change" => self.parse_mode_change(params),
            "default_colors_set" => self.parse_default_colors_set(params),
            "flush" => Some(GridEvent::Flush),
            _ => None,
        }
    }

    pub fn set_events(&mut self, events: Vec<GridEvent>) {
        self.batch.events = events;
    }

    pub fn take_batch(&mut self) -> RedrawBatch {
        std::mem::take(&mut self.batch)
    }

    pub fn highlight_attrs(&self) -> &[HighlightAttr] {
        &self.highlight_attrs
    }

    fn parse_grid_resize(&mut self, params: &[Value]) -> Option<GridEvent> {
        let _grid = params.first()?.as_u64()? as u32;
        let cols = params.get(1)?.as_u64()? as u32;
        let rows = params.get(2)?.as_u64()? as u32;
        Some(GridEvent::GridResize { cols, rows })
    }

    fn parse_grid_line(&mut self, params: &[Value]) -> Option<GridEvent> {
        let _grid = params.first()?.as_u64()? as u32;
        let row = params.get(1)?.as_u64()? as u32;
        let col_start = params.get(2)?.as_u64()? as u32;
        let cells_val = params.get(3)?.as_array()?;
        let mut cells = Vec::new();
        for cell_val in cells_val {
            let cell = self.parse_cell(cell_val)?;
            cells.push(cell);
        }
        Some(GridEvent::GridLine {
            grid: 0,
            row,
            col_start,
            cells,
        })
    }

    fn parse_grid_clear(&mut self, params: &[Value]) -> Option<GridEvent> {
        let _grid = params.first()?.as_u64()? as u32;
        Some(GridEvent::GridClear { grid: 0 })
    }

    fn parse_grid_scroll(&mut self, params: &[Value]) -> Option<GridEvent> {
        let _grid = params.first()?.as_u64()? as u32;
        let top = params.get(1)?.as_u64()? as u32;
        let bot = params.get(2)?.as_u64()? as u32;
        let left = params.get(3)?.as_u64()? as u32;
        let right = params.get(4)?.as_u64()? as u32;
        let rows = params.get(5)?.as_u64()? as u32;
        let cols = params.get(6)?.as_u64()? as u32;
        Some(GridEvent::GridScroll {
            grid: 0,
            top,
            bot,
            left,
            right,
            rows,
            cols,
        })
    }

    fn parse_grid_cursor_goto(&mut self, params: &[Value]) -> Option<GridEvent> {
        let _grid = params.first()?.as_u64()? as u32;
        let row = params.get(1)?.as_u64()? as u32;
        let col = params.get(2)?.as_u64()? as u32;
        Some(GridEvent::GridCursorGoto { grid: 0, row, col })
    }

    fn parse_hl_attr_define(&mut self, params: &[Value]) -> Option<GridEvent> {
        let id = params.first()?.as_u64()? as u32;
        let attrs = params.get(1)?.as_array()?;
        let mut fg = None;
        let mut bg = None;
        let mut bold = false;
        let mut italic = false;
        let mut underline = false;
        for attr in attrs {
            let arr = attr.as_array()?;
            let name = arr.first()?.as_str()?;
            let val = arr.get(1)?;
            match name {
                "foreground" => fg = val.as_u64().map(|v| v as u32),
                "background" => bg = val.as_u64().map(|v| v as u32),
                "bold" => bold = val.as_bool().unwrap_or(false),
                "italic" => italic = val.as_bool().unwrap_or(false),
                "underline" => underline = val.as_bool().unwrap_or(false),
                _ => {}
            }
        }
        let attr = HighlightAttr {
            fg,
            bg,
            bold,
            italic,
            underline,
        };
        if (id as usize) < self.highlight_attrs.len() {
            self.highlight_attrs[id as usize] = attr;
        } else {
            self.highlight_attrs
                .resize(id as usize + 1, HighlightAttr::plain());
            self.highlight_attrs[id as usize] = attr;
        }
        Some(GridEvent::HlAttrDefine {
            id,
            fg,
            bg,
            bold,
            italic,
            underline,
        })
    }

    fn parse_mode_change(&mut self, _params: &[Value]) -> Option<GridEvent> {
        // Mode change notifications don't directly affect the grid,
        // but we could use them to track cursor shape. For now, ignore.
        None
    }

    fn parse_default_colors_set(&mut self, _params: &[Value]) -> Option<GridEvent> {
        // Default colors changed - could update theme, but ignore for V1.
        None
    }

    fn parse_cell(&self, val: &Value) -> Option<Cell> {
        let arr = val.as_array()?;
        let cell_text = arr.first()?.as_str()?;
        let hl_id = arr.get(1)?.as_u64()? as u32;
        let _repeat = arr.get(2)?.as_u64()? as usize;
        let attr = self
            .highlight_attrs
            .get(hl_id as usize)
            .copied()
            .unwrap_or_default();
        let ch = cell_text.chars().next().unwrap_or(' ');
        Some(Cell { char: ch, attr })
    }
}

impl Default for RedrawParser {
    fn default() -> Self {
        Self::new()
    }
}
