use meow_engine::{NvimProcess, RedrawParser};
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

fn reader_thread(stdout: std::process::ChildStdout, tx: mpsc::Sender<rmpv::Value>) {
    let mut reader = BufReader::new(stdout);
    let mut buf = Vec::new();
    loop {
        if buf.is_empty() {
            let mut tmp = [0u8; 4096];
            match reader.read(&mut tmp) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
                Err(_) => break,
            }
        }
        let mut cursor = std::io::Cursor::new(&buf);
        match rmpv::decode::read_value(&mut cursor) {
            Ok(value) => {
                let consumed = cursor.position() as usize;
                buf.drain(..consumed);
                if tx.send(value).is_err() {
                    break;
                }
            }
            Err(_) => {
                let mut tmp = [0u8; 4096];
                match reader.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    Err(_) => break,
                }
            }
        }
    }
}

#[test]
fn test_live_nvim_attach() {
    let mut process = NvimProcess::spawn(&[]).expect("failed to spawn nvim");
    let mut stdin = process.take_stdin().expect("failed to get nvim stdin");
    let stdout = process.take_stdout().expect("failed to get nvim stdout");
    let _child_handle = process.id();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        reader_thread(stdout, tx);
    });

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

    // Read initial messages (response + redraw with option_set, etc.)
    let mut parser = RedrawParser::new();
    for i in 0..20 {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(value) => {
                eprintln!(
                    "INIT #{}: {:?}",
                    i,
                    value
                        .as_array()
                        .and_then(|a| a.get(1).and_then(|v| v.as_str()))
                );
            }
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // Send input to trigger mode_change + grid_line + flush
    let input_request = rmpv::Value::Array(vec![
        rmpv::Value::Integer(0i64.into()),
        rmpv::Value::Integer(2i64.into()),
        rmpv::Value::String("nvim_input".into()),
        rmpv::Value::Array(vec![rmpv::Value::String("i".into())]),
    ]);
    let mut input_buf = Vec::new();
    rmpv::encode::write_value(&mut input_buf, &input_request).unwrap();
    stdin.write_all(&input_buf).unwrap();
    stdin.flush().unwrap();

    // Read messages until we get any grid-related event from nvim
    let mut found_grid_event = false;

    for _ in 0..200 {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(value) => {
                if let Some((method, params)) = meow_engine::rpc::parse_notification(&value) {
                    if method == "redraw" {
                        let events = parser.parse_redraw_batch(params);
                        for event in events {
                            match event {
                                meow_core::GridEvent::GridLine { .. }
                                | meow_core::GridEvent::GridResize { .. }
                                | meow_core::GridEvent::Flush => {
                                    found_grid_event = true;
                                }
                                _ => {}
                            }
                        }
                    } else {
                        if let Some(event) = parser.parse_notification(method, params) {
                            match event {
                                meow_core::GridEvent::GridLine { .. }
                                | meow_core::GridEvent::GridResize { .. }
                                | meow_core::GridEvent::Flush
                                | meow_core::GridEvent::ModeChange { .. } => {
                                    found_grid_event = true;
                                }
                                _ => {}
                            }
                        }
                    }
                    if found_grid_event {
                        break;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    assert!(found_grid_event, "expected grid event from nvim UI attach");

    // Clean up: send quit command
    let quit_request = rmpv::Value::Array(vec![
        rmpv::Value::Integer(0i64.into()),
        rmpv::Value::Integer(3i64.into()),
        rmpv::Value::String("nvim_command".into()),
        rmpv::Value::Array(vec![rmpv::Value::String("qa!".into())]),
    ]);
    let mut quit_buf = Vec::new();
    rmpv::encode::write_value(&mut quit_buf, &quit_request).unwrap();
    let _ = stdin.write_all(&quit_buf);
    let _ = stdin.flush();
}
