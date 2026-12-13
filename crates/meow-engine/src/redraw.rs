use meow_core::{Cell, CursorShape, DefaultColors, GridEvent, HighlightAttr};
use rmpv::Value;
use std::collections::HashMap;

pub struct RedrawParser {
    hl_table: HashMap<u32, HighlightAttr>,
    default_colors: DefaultColors,
    cursor_shape: CursorShape,
}

impl RedrawParser {
    pub fn new() -> Self {
        Self {
            hl_table: HashMap::new(),
            default_colors: DefaultColors::new(0xffffff, 0x1e1e1e, 0x1e1e1e),
            cursor_shape: CursorShape::Block,
        }
    }

    pub fn hl_table(&self) -> &HashMap<u32, HighlightAttr> {
        &self.hl_table
    }

    pub fn default_colors(&self) -> DefaultColors {
        self.default_colors
    }

    pub fn cursor_shape(&self) -> CursorShape {
        self.cursor_shape
    }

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
            "mode_info_set" => self.parse_mode_info_set(params),
            "flush" => Some(GridEvent::Flush),
            _ => None,
        }
    }

    pub fn parse_redraw_batch(&mut self, params: &[Value]) -> Vec<GridEvent> {
        let mut events = Vec::new();
        for group in params {
            let Some(group_arr) = group.as_array() else {
                continue;
            };
            if group_arr.is_empty() {
                continue;
            }
            let Some(method) = group_arr.first().and_then(|v| v.as_str()) else {
                continue;
            };
            let group_params = &group_arr[1..];
            if let Some(event) = self.parse_notification(method, group_params) {
                events.push(event);
            }
        }
        events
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
        let mut last_hl_id: u32 = 0;
        for cell_val in cells_val {
            let cell_arr = cell_val.as_array()?;
            let text = cell_arr.first()?.as_str()?;
            let hl_id = cell_arr.get(1).and_then(|v| v.as_u64()).map(|v| v as u32);
            let repeat = cell_arr
                .get(2)
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(1);

            if let Some(id) = hl_id {
                last_hl_id = id;
            }
            let attr = self.hl_table.get(&last_hl_id).copied().unwrap_or_default();
            let ch = text.chars().next().unwrap_or(' ');
            for _ in 0..repeat {
                cells.push(Cell { char: ch, attr });
            }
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
        let rows = params.get(5)?.as_i64()? as i32;
        let cols = params.get(6)?.as_i64()? as i32;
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
        let rgb_attr = params.get(1)?.as_map()?;
        let mut fg = None;
        let mut bg = None;
        let mut special = None;
        let mut bold = false;
        let mut italic = false;
        let mut underline = false;
        let mut undercurl = false;
        let mut reverse = false;
        for (key, val) in rgb_attr {
            match key.as_str()? {
                "foreground" => fg = val.as_u64().map(|v| v as u32),
                "background" => bg = val.as_u64().map(|v| v as u32),
                "special" => special = val.as_u64().map(|v| v as u32),
                "bold" => bold = val.as_bool().unwrap_or(false),
                "italic" => italic = val.as_bool().unwrap_or(false),
                "underline" => underline = val.as_bool().unwrap_or(false),
                "undercurl" => undercurl = val.as_bool().unwrap_or(false),
                "reverse" => reverse = val.as_bool().unwrap_or(false),
                _ => {}
            }
        }
        let attr = HighlightAttr {
            fg,
            bg,
            special,
            bold,
            italic,
            underline,
            undercurl,
            reverse,
        };
        self.hl_table.insert(id, attr);
        Some(GridEvent::HlAttrDefine {
            id,
            fg,
            bg,
            special,
            bold,
            italic,
            underline,
            undercurl,
            reverse,
        })
    }

    fn parse_mode_change(&mut self, params: &[Value]) -> Option<GridEvent> {
        let mode = params.first()?.as_str()?.to_string();
        let mode_idx = params.get(1)?.as_u64()? as u32;
        let shape = match mode.as_str() {
            "insert" | "cmdline_normal" => CursorShape::Vertical,
            "replace" => CursorShape::Horizontal,
            "normal" | "visual" => CursorShape::Block,
            _ => CursorShape::Block,
        };
        self.cursor_shape = shape;
        Some(GridEvent::ModeChange { mode, mode_idx })
    }

    fn parse_default_colors_set(&mut self, params: &[Value]) -> Option<GridEvent> {
        let fg = params.first()?.as_u64()? as u32;
        let bg = params.get(1)?.as_u64()? as u32;
        let sp = params.get(2)?.as_u64()? as u32;
        self.default_colors = DefaultColors::new(fg, bg, sp);
        Some(GridEvent::DefaultColorsSet { fg, bg, sp })
    }

    fn parse_mode_info_set(&mut self, _params: &[Value]) -> Option<GridEvent> {
        None
    }
}

impl Default for RedrawParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmpv::Value;

    fn map_value(pairs: Vec<(&str, Value)>) -> Value {
        Value::Map(
            pairs
                .into_iter()
                .map(|(k, v)| (Value::String(k.into()), v))
                .collect(),
        )
    }

    #[test]
    fn test_parse_grid_resize() {
        let mut parser = RedrawParser::new();
        let params = vec![
            Value::Integer(0i64.into()),
            Value::Integer(120i64.into()),
            Value::Integer(40i64.into()),
        ];
        let event = parser.parse_notification("grid_resize", &params).unwrap();
        match event {
            GridEvent::GridResize { cols, rows } => {
                assert_eq!(cols, 120);
                assert_eq!(rows, 40);
            }
            _ => panic!("expected GridResize"),
        }
    }

    #[test]
    fn test_parse_hl_attr_define_map() {
        let mut parser = RedrawParser::new();
        let params = vec![
            Value::Integer(1i64.into()),
            map_value(vec![
                ("foreground", Value::Integer(0xffffff.into())),
                ("background", Value::Integer(0x1e1e1e.into())),
                ("bold", Value::Boolean(true)),
                ("italic", Value::Boolean(false)),
                ("underline", Value::Boolean(true)),
                ("undercurl", Value::Boolean(false)),
                ("reverse", Value::Boolean(false)),
                ("special", Value::Integer(0x00ffff.into())),
            ]),
        ];
        let event = parser
            .parse_notification("hl_attr_define", &params)
            .unwrap();
        match event {
            GridEvent::HlAttrDefine {
                id,
                fg,
                bg,
                bold,
                italic,
                underline,
                reverse,
                ..
            } => {
                assert_eq!(id, 1);
                assert_eq!(fg, Some(0xffffff));
                assert_eq!(bg, Some(0x1e1e1e));
                assert!(bold);
                assert!(!italic);
                assert!(underline);
                assert!(!reverse);
            }
            _ => panic!("expected HlAttrDefine"),
        }
        let attr = parser.hl_table().get(&1).unwrap();
        assert_eq!(attr.fg, Some(0xffffff));
        assert!(attr.bold);
    }

    #[test]
    fn test_parse_grid_line_with_omitted_hl_id_and_repeat() {
        let mut parser = RedrawParser::new();
        let params = vec![
            Value::Integer(0i64.into()),
            Value::Integer(0i64.into()),
            Value::Integer(0i64.into()),
            Value::Array(vec![
                Value::Array(vec![
                    Value::String("A".into()),
                    Value::Integer(5i64.into()),
                    Value::Integer(1i64.into()),
                ]),
                Value::Array(vec![Value::String("B".into())]),
                Value::Array(vec![
                    Value::String("C".into()),
                    Value::Integer(5i64.into()),
                    Value::Integer(3i64.into()),
                ]),
            ]),
        ];
        let event = parser.parse_notification("grid_line", &params).unwrap();
        match event {
            GridEvent::GridLine { cells, .. } => {
                assert_eq!(cells.len(), 5);
                assert_eq!(cells[0].char, 'A');
                assert_eq!(cells[1].char, 'B');
                assert_eq!(cells[2].char, 'C');
                assert_eq!(cells[3].char, 'C');
                assert_eq!(cells[4].char, 'C');
            }
            _ => panic!("expected GridLine"),
        }
    }

    #[test]
    fn test_parse_grid_line_last_hl_id_inheritance() {
        let mut parser = RedrawParser::new();
        parser.parse_notification(
            "hl_attr_define",
            &[
                Value::Integer(10i64.into()),
                map_value(vec![("background", Value::Integer(0xff0000.into()))]),
            ],
        );
        let params = vec![
            Value::Integer(0i64.into()),
            Value::Integer(0i64.into()),
            Value::Integer(0i64.into()),
            Value::Array(vec![
                Value::Array(vec![
                    Value::String("X".into()),
                    Value::Integer(10i64.into()),
                ]),
                Value::Array(vec![Value::String("Y".into())]),
            ]),
        ];
        let event = parser.parse_notification("grid_line", &params).unwrap();
        match event {
            GridEvent::GridLine { cells, .. } => {
                assert_eq!(cells.len(), 2);
                assert_eq!(cells[0].attr.bg, Some(0xff0000));
                assert_eq!(cells[1].attr.bg, Some(0xff0000));
            }
            _ => panic!("expected GridLine"),
        }
    }

    #[test]
    fn test_parse_grid_scroll_signed() {
        let mut parser = RedrawParser::new();
        let params = vec![
            Value::Integer(0i64.into()),
            Value::Integer(0i64.into()),
            Value::Integer(4i64.into()),
            Value::Integer(0i64.into()),
            Value::Integer(4i64.into()),
            Value::Integer(2i64.into()),
            Value::Integer(0i64.into()),
        ];
        let event = parser.parse_notification("grid_scroll", &params).unwrap();
        match event {
            GridEvent::GridScroll { rows, cols, .. } => {
                assert_eq!(rows, 2);
                assert_eq!(cols, 0);
            }
            _ => panic!("expected GridScroll"),
        }

        let params = vec![
            Value::Integer(0i64.into()),
            Value::Integer(0i64.into()),
            Value::Integer(4i64.into()),
            Value::Integer(0i64.into()),
            Value::Integer(4i64.into()),
            Value::Integer((-2i64).into()),
            Value::Integer(0i64.into()),
        ];
        let event = parser.parse_notification("grid_scroll", &params).unwrap();
        match event {
            GridEvent::GridScroll { rows, cols, .. } => {
                assert_eq!(rows, -2);
                assert_eq!(cols, 0);
            }
            _ => panic!("expected GridScroll"),
        }
    }

    #[test]
    fn test_parse_default_colors_set() {
        let mut parser = RedrawParser::new();
        let params = vec![
            Value::Integer(0xffffff.into()),
            Value::Integer(0x1e1e1e.into()),
            Value::Integer(0x00ff00.into()),
        ];
        let event = parser
            .parse_notification("default_colors_set", &params)
            .unwrap();
        match event {
            GridEvent::DefaultColorsSet { fg, bg, sp } => {
                assert_eq!(fg, 0xffffff);
                assert_eq!(bg, 0x1e1e1e);
                assert_eq!(sp, 0x00ff00);
            }
            _ => panic!("expected DefaultColorsSet"),
        }
        assert_eq!(parser.default_colors().fg, 0xffffff);
        assert_eq!(parser.default_colors().bg, 0x1e1e1e);
    }

    #[test]
    fn test_parse_mode_change() {
        let mut parser = RedrawParser::new();
        let event = parser
            .parse_notification(
                "mode_change",
                &[Value::String("insert".into()), Value::Integer(1i64.into())],
            )
            .unwrap();
        match event {
            GridEvent::ModeChange { mode, mode_idx } => {
                assert_eq!(mode, "insert");
                assert_eq!(mode_idx, 1);
            }
            _ => panic!("expected ModeChange"),
        }
        assert_eq!(parser.cursor_shape(), CursorShape::Vertical);

        parser.parse_notification(
            "mode_change",
            &[Value::String("normal".into()), Value::Integer(0i64.into())],
        );
        assert_eq!(parser.cursor_shape(), CursorShape::Block);

        parser.parse_notification(
            "mode_change",
            &[Value::String("replace".into()), Value::Integer(2i64.into())],
        );
        assert_eq!(parser.cursor_shape(), CursorShape::Horizontal);
    }

    #[test]
    fn test_parse_flush() {
        let mut parser = RedrawParser::new();
        let event = parser.parse_notification("flush", &[]).unwrap();
        assert!(matches!(event, GridEvent::Flush));
    }

    #[test]
    fn test_parse_redraw_batch_full() {
        let mut parser = RedrawParser::new();
        let groups = vec![
            Value::Array(vec![
                Value::String("grid_resize".into()),
                Value::Integer(0i64.into()),
                Value::Integer(80i64.into()),
                Value::Integer(24i64.into()),
            ]),
            Value::Array(vec![
                Value::String("hl_attr_define".into()),
                Value::Integer(1i64.into()),
                map_value(vec![("bold", Value::Boolean(true))]),
            ]),
            Value::Array(vec![
                Value::String("grid_line".into()),
                Value::Integer(0i64.into()),
                Value::Integer(0i64.into()),
                Value::Integer(0i64.into()),
                Value::Array(vec![Value::Array(vec![
                    Value::String("hello".into()),
                    Value::Integer(1i64.into()),
                ])]),
            ]),
            Value::Array(vec![Value::String("flush".into())]),
        ];
        let events = parser.parse_redraw_batch(&groups);
        assert_eq!(events.len(), 4);
        assert!(matches!(events[0], GridEvent::GridResize { .. }));
        assert!(matches!(events[1], GridEvent::HlAttrDefine { .. }));
        assert!(matches!(events[2], GridEvent::GridLine { .. }));
        assert!(matches!(events[3], GridEvent::Flush));
    }
}
