use meow_engine::{NvimProcess, RedrawParser};
use std::io::{BufReader, Read, Write};

fn read_nvim_message(reader: &mut BufReader<std::process::ChildStdout>) -> Option<rmpv::Value> {
    let mut buf = Vec::new();
    loop {
        if buf.is_empty() {
            let mut tmp = [0u8; 4096];
            let n = reader.read(&mut tmp).ok()?;
            if n == 0 {
                return None;
            }
            buf.extend_from_slice(&tmp[..n]);
        }
        let mut cursor = std::io::Cursor::new(&buf);
        match rmpv::decode::read_value(&mut cursor) {
            Ok(value) => {
                let consumed = cursor.position() as usize;
                buf.drain(..consumed);
                return Some(value);
            }
            Err(_) => {
                let mut tmp = [0u8; 4096];
                let n = reader.read(&mut tmp).ok()?;
                if n == 0 {
                    return None;
                }
                buf.extend_from_slice(&tmp[..n]);
            }
        }
    }
}

#[test]
#[ignore = "requires live nvim --embed process; run manually with cargo test --test integration -- --ignored"]
fn test_live_nvim_attach() {
    let mut process = NvimProcess::spawn(&[]).expect("failed to spawn nvim");
    let mut stdin = process.take_stdin().expect("failed to get nvim stdin");
    let stdout = process.take_stdout().expect("failed to get nvim stdout");
    let _child_handle = process.id();

    let mut reader = BufReader::new(stdout);

    // Send nvim_ui_attach request: [0, 1, "nvim_ui_attach", [80, 24, {}]]
    let request = rmpv::Value::Array(vec![
        rmpv::Value::Integer(0i64.into()),
        rmpv::Value::Integer(1i64.into()),
        rmpv::Value::String("nvim_ui_attach".into()),
        rmpv::Value::Array(vec![
            rmpv::Value::Integer(80i64.into()),
            rmpv::Value::Integer(24i64.into()),
            rmpv::Value::Map(vec![]),
        ]),
    ]);
    let mut buf = Vec::new();
    rmpv::encode::write_value(&mut buf, &request).unwrap();
    stdin.write_all(&buf).unwrap();
    stdin.flush().unwrap();

    // Read messages until we get a redraw notification with grid_resize + flush
    let mut found_grid_resize = false;
    let mut found_flush = false;
    let mut parser = RedrawParser::new();

    for _ in 0..100 {
        let value = match read_nvim_message(&mut reader) {
            Some(v) => v,
            None => break,
        };
        if let Some((method, params)) = meow_engine::rpc::parse_notification(&value) {
            if method == "redraw" {
                let events = parser.parse_redraw_batch(params);
                for event in events {
                    match event {
                        meow_core::GridEvent::GridResize { .. } => found_grid_resize = true,
                        meow_core::GridEvent::Flush => found_flush = true,
                        _ => {}
                    }
                }
                if found_grid_resize && found_flush {
                    break;
                }
            }
        }
    }

    assert!(
        found_grid_resize,
        "expected GridResize event from nvim UI attach"
    );
    assert!(found_flush, "expected Flush event from nvim UI attach");

    // Clean up: send quit command
    let quit_request = rmpv::Value::Array(vec![
        rmpv::Value::Integer(0i64.into()),
        rmpv::Value::Integer(2i64.into()),
        rmpv::Value::String("nvim_command".into()),
        rmpv::Value::Array(vec![rmpv::Value::String("qa!".into())]),
    ]);
    let mut quit_buf = Vec::new();
    rmpv::encode::write_value(&mut quit_buf, &quit_request).unwrap();
    let _ = stdin.write_all(&quit_buf);
    let _ = stdin.flush();
}
