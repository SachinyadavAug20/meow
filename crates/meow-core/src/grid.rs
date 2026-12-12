use crate::CoreError;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HighlightAttr {
    pub fg: Option<u32>,
    pub bg: Option<u32>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl HighlightAttr {
    pub fn plain() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorState {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
}

impl CursorState {
    pub fn new(row: usize, col: usize) -> Self {
        Self {
            row,
            col,
            visible: true,
        }
    }
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            visible: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GridBuffer {
    rows: usize,
    cols: usize,
    cells: Vec<Cell>,
    cursor: CursorState,
}

impl GridBuffer {
    pub fn new(rows: usize, cols: usize) -> Self {
        let blank = Cell::blank();
        Self {
            rows,
            cols,
            cells: vec![blank; rows * cols],
            cursor: CursorState::default(),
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

    pub fn set_cursor(&mut self, row: usize, col: usize) -> Result<(), CoreError> {
        if row >= self.rows || col >= self.cols {
            return Err(CoreError::OutOfBounds { row, col });
        }
        self.cursor = CursorState::new(row, col);
        Ok(())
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
        Ok(())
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
        self.cursor.row = self.cursor.row.min(rows.saturating_sub(1));
        self.cursor.col = self.cursor.col.min(cols.saturating_sub(1));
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
}
