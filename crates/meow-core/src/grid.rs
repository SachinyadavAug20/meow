use crate::{CoreError, event::DefaultColors};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HighlightAttr {
    pub fg: Option<u32>,
    pub bg: Option<u32>,
    pub special: Option<u32>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub undercurl: bool,
    pub reverse: bool,
}

impl HighlightAttr {
    pub fn plain() -> Self {
        Self::default()
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorShape {
    #[default]
    Block,
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorState {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
    pub shape: CursorShape,
}

impl CursorState {
    pub fn new(row: usize, col: usize) -> Self {
        Self {
            row,
            col,
            visible: true,
            shape: CursorShape::default(),
        }
    }
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            visible: true,
            shape: CursorShape::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub char: char,
    pub attr: HighlightAttr,
}

impl Cell {
    pub fn blank() -> Self {
        Self {
            char: ' ',
            attr: HighlightAttr::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GridBuffer {
    rows: usize,
    cols: usize,
    cells: Vec<Cell>,
    cursor: CursorState,
    default_colors: crate::event::DefaultColors,
    dirty_rows: Vec<bool>,
}

impl GridBuffer {
    pub fn new(rows: usize, cols: usize) -> Self {
        let blank = Cell::blank();
        let dirty_rows = vec![true; rows];
        Self {
            rows,
            cols,
            cells: vec![blank; rows * cols],
            cursor: CursorState::default(),
            default_colors: DefaultColors::new(0xffffff, 0x1e1e1e, 0x1e1e1e),
            dirty_rows,
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn cursor(&self) -> CursorState {
        self.cursor
    }

    pub fn cursor_shape(&self) -> CursorShape {
        self.cursor.shape
    }

    pub fn default_colors(&self) -> crate::event::DefaultColors {
        self.default_colors
    }

    pub fn dirty_rows(&self) -> &[bool] {
        &self.dirty_rows
    }

    pub fn mark_dirty(&mut self, row: usize) {
        if row < self.dirty_rows.len() {
            self.dirty_rows[row] = true;
        }
    }

    pub fn mark_clean(&mut self, row: usize) {
        if row < self.dirty_rows.len() {
            self.dirty_rows[row] = false;
        }
    }

    pub fn all_dirty(&self) -> bool {
        self.dirty_rows.iter().all(|&d| d)
    }

    pub fn set_cursor(&mut self, row: usize, col: usize) -> Result<(), CoreError> {
        if row >= self.rows || col >= self.cols {
            return Err(CoreError::OutOfBounds { row, col });
        }
        self.cursor = CursorState::new(row, col);
        self.mark_dirty(row);
        Ok(())
    }

    pub fn set_cursor_shape(&mut self, shape: CursorShape) {
        self.cursor.shape = shape;
    }

    pub fn get(&self, row: usize, col: usize) -> Result<Cell, CoreError> {
        if row >= self.rows || col >= self.cols {
            return Err(CoreError::OutOfBounds { row, col });
        }
        Ok(self.cells[row * self.cols + col])
    }

    pub fn set(&mut self, row: usize, col: usize, cell: Cell) -> Result<(), CoreError> {
        if row >= self.rows || col >= self.cols {
            return Err(CoreError::OutOfBounds { row, col });
        }
        self.cells[row * self.cols + col] = cell;
        self.mark_dirty(row);
        Ok(())
    }

    pub fn clear(&mut self) {
        let blank = Cell::blank();
        for cell in self.cells.iter_mut() {
            *cell = blank;
        }
        for row in 0..self.rows {
            self.mark_dirty(row);
        }
    }

    pub fn scroll(&mut self, top: usize, bot: usize, left: usize, right: usize, rows: i32) {
        if top >= self.rows || bot >= self.rows || left >= self.cols || right >= self.cols {
            return;
        }
        if top > bot || left > right {
            return;
        }

        let height = bot - top + 1;
        let _width = right - left + 1;

        if rows == 0 {
            return;
        }

        let abs_rows = rows.unsigned_abs() as usize;
        let effective_rows = abs_rows.min(height);

        if effective_rows == 0 {
            return;
        }

        let blank = Cell::blank();

        if rows > 0 {
            // Scroll up: lines move up, vacated lines at bottom are blanked
            for r in top..=bot {
                let src = r + effective_rows;
                let dst = r;
                if src <= bot {
                    for c in left..=right {
                        self.cells[dst * self.cols + c] = self.cells[src * self.cols + c];
                    }
                } else {
                    for c in left..=right {
                        self.cells[dst * self.cols + c] = blank;
                    }
                }
                self.mark_dirty(r);
            }
        } else {
            // Scroll down: lines move down, vacated lines at top are blanked
            for r in (top..=bot).rev() {
                let dst = r;
                if r >= effective_rows {
                    let src = r - effective_rows;
                    if src >= top {
                        for c in left..=right {
                            self.cells[dst * self.cols + c] = self.cells[src * self.cols + c];
                        }
                    } else {
                        for c in left..=right {
                            self.cells[dst * self.cols + c] = blank;
                        }
                    }
                } else {
                    for c in left..=right {
                        self.cells[dst * self.cols + c] = blank;
                    }
                }
                self.mark_dirty(r);
            }
        }
    }

    pub fn resize(&mut self, rows: usize, cols: usize) {
        let mut new_cells = vec![Cell::blank(); rows * cols];
        let min_rows = self.rows.min(rows);
        let min_cols = self.cols.min(cols);
        for r in 0..min_rows {
            for c in 0..min_cols {
                new_cells[r * cols + c] = self.cells[r * self.cols + c];
            }
        }
        self.rows = rows;
        self.cols = cols;
        self.cells = new_cells;
        self.dirty_rows = vec![true; rows];
        self.cursor.row = self.cursor.row.min(rows.saturating_sub(1));
        self.cursor.col = self.cursor.col.min(cols.saturating_sub(1));
    }

    pub fn set_default_colors(&mut self, fg: u32, bg: u32, sp: u32) {
        self.default_colors = crate::event::DefaultColors::new(fg, bg, sp);
        for row in 0..self.rows {
            self.mark_dirty(row);
        }
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
}

impl Default for GridBuffer {
    fn default() -> Self {
        Self::new(24, 80)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_new_default_size() {
        let grid = GridBuffer::new(5, 10);
        assert_eq!(grid.rows(), 5);
        assert_eq!(grid.cols(), 10);
    }

    #[test]
    fn test_grid_get_set_cell() {
        let mut grid = GridBuffer::new(3, 3);
        let cell = Cell {
            char: 'X',
            attr: HighlightAttr::plain(),
        };
        grid.set(1, 1, cell).unwrap();
        assert_eq!(grid.get(1, 1).unwrap(), cell);
    }

    #[test]
    fn test_grid_get_out_of_bounds() {
        let grid = GridBuffer::new(3, 3);
        assert!(grid.get(3, 0).is_err());
        assert!(grid.get(0, 3).is_err());
    }

    #[test]
    fn test_grid_set_out_of_bounds() {
        let mut grid = GridBuffer::new(3, 3);
        let cell = Cell::blank();
        assert!(grid.set(3, 0, cell).is_err());
        assert!(grid.set(0, 3, cell).is_err());
    }

    #[test]
    fn test_grid_set_cursor() {
        let mut grid = GridBuffer::new(5, 10);
        grid.set_cursor(2, 3).unwrap();
        assert_eq!(grid.cursor(), CursorState::new(2, 3));
    }

    #[test]
    fn test_grid_set_cursor_out_of_bounds() {
        let mut grid = GridBuffer::new(3, 3);
        assert!(grid.set_cursor(5, 5).is_err());
    }

    #[test]
    fn test_grid_resize_grows() {
        let mut grid = GridBuffer::new(2, 2);
        grid.set(
            0,
            0,
            Cell {
                char: 'A',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.resize(4, 4);
        assert_eq!(grid.rows(), 4);
        assert_eq!(grid.cols(), 4);
        assert_eq!(grid.get(0, 0).unwrap().char, 'A');
    }

    #[test]
    fn test_grid_resize_shrinks() {
        let mut grid = GridBuffer::new(5, 5);
        grid.resize(2, 2);
        assert_eq!(grid.rows(), 2);
        assert_eq!(grid.cols(), 2);
    }

    #[test]
    fn test_cell_blank() {
        let cell = Cell::blank();
        assert_eq!(cell.char, ' ');
        assert_eq!(cell.attr, HighlightAttr::plain());
    }

    #[test]
    fn test_cursor_default() {
        let cursor = CursorState::default();
        assert_eq!(cursor.row, 0);
        assert_eq!(cursor.col, 0);
        assert!(cursor.visible);
    }

    #[test]
    fn test_grid_clear() {
        let mut grid = GridBuffer::new(3, 3);
        grid.set(
            0,
            0,
            Cell {
                char: 'X',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.clear();
        assert_eq!(grid.get(0, 0).unwrap(), Cell::blank());
        assert!(grid.dirty_rows().iter().all(|&d| d));
    }

    #[test]
    fn test_grid_scroll_up() {
        let mut grid = GridBuffer::new(5, 5);
        grid.set(
            0,
            0,
            Cell {
                char: 'A',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.set(
            1,
            0,
            Cell {
                char: 'B',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.set(
            2,
            0,
            Cell {
                char: 'C',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.scroll(0, 4, 0, 4, 1);
        assert_eq!(grid.get(0, 0).unwrap().char, 'B');
        assert_eq!(grid.get(1, 0).unwrap().char, 'C');
        assert_eq!(grid.get(4, 0).unwrap().char, ' ');
    }

    #[test]
    fn test_grid_scroll_down() {
        let mut grid = GridBuffer::new(5, 5);
        grid.set(
            0,
            0,
            Cell {
                char: 'A',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.set(
            1,
            0,
            Cell {
                char: 'B',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.set(
            2,
            0,
            Cell {
                char: 'C',
                attr: HighlightAttr::plain(),
            },
        )
        .unwrap();
        grid.scroll(0, 4, 0, 4, -1);
        assert_eq!(grid.get(0, 0).unwrap().char, ' ');
        assert_eq!(grid.get(1, 0).unwrap().char, 'A');
        assert_eq!(grid.get(2, 0).unwrap().char, 'B');
    }

    #[test]
    fn test_highlight_attr_is_default() {
        assert!(HighlightAttr::plain().is_default());
        let attr = HighlightAttr {
            fg: Some(0xffffff),
            ..Default::default()
        };
        assert!(!attr.is_default());
    }

    #[test]
    fn test_cursor_shape_default() {
        assert_eq!(CursorState::default().shape, CursorShape::Block);
    }
}
