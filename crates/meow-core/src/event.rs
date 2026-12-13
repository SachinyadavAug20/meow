use crate::grid::Cell;

#[derive(Debug, Clone)]
pub enum GridEvent {
    GridResize {
        cols: u32,
        rows: u32,
    },
    GridLine {
        grid: u32,
        row: u32,
        col_start: u32,
        cells: Vec<Cell>,
    },
    GridScroll {
        grid: u32,
        top: u32,
        bot: u32,
        left: u32,
        right: u32,
        rows: i32,
        cols: i32,
    },
    GridClear {
        grid: u32,
    },
    GridCursorGoto {
        grid: u32,
        row: u32,
        col: u32,
    },
    HlAttrDefine {
        id: u32,
        fg: Option<u32>,
        bg: Option<u32>,
        special: Option<u32>,
        bold: bool,
        italic: bool,
        underline: bool,
        undercurl: bool,
        reverse: bool,
    },
    DefaultColorsSet {
        fg: u32,
        bg: u32,
        sp: u32,
    },
    ModeChange {
        mode: String,
        mode_idx: u32,
    },
    Flush,
    Shutdown,
}

#[derive(Debug, Clone, Default)]
pub struct RedrawBatch {
    pub events: Vec<GridEvent>,
}

impl RedrawBatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, event: GridEvent) {
        self.events.push(event);
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DefaultColors {
    pub fg: u32,
    pub bg: u32,
    pub sp: u32,
}

impl DefaultColors {
    pub fn new(fg: u32, bg: u32, sp: u32) -> Self {
        Self { fg, bg, sp }
    }
}
