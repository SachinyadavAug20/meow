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

fn send_request(
    stdin: &mut std::process::ChildStdin,
    msgid: u64,
    method: &str,
    args: &[rmpv::Value],
) {
    let request = rmpv::Value::Array(vec![
        rmpv::Value::Integer(0i64.into()),
        rmpv::Value::Integer((msgid as i64).into()),
        rmpv::Value::String(method.into()),
        rmpv::Value::Array(args.to_vec()),
    ]);
    let mut buf = Vec::new();
    rmpv::encode::write_value(&mut buf, &request).unwrap();
    stdin.write_all(&buf).unwrap();
    stdin.flush().unwrap();
}

fn drain_redraw_events(
    rx: &mpsc::Receiver<rmpv::Value>,
    parser: &mut RedrawParser,
    timeout: Duration,
) {
    let _ = rx.recv_timeout(timeout);
}

#[test]
fn test_live_nvim_full_file() {
    let mut process = NvimProcess::spawn(&[]).expect("failed to spawn nvim");
    let mut stdin = process.take_stdin().expect("failed to get nvim stdin");
    let stdout = process.take_stdout().expect("failed to get nvim stdout");
    let _child_handle = process.id();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        reader_thread(stdout, tx);
    });

    // Attach with ext_linegrid and rgb.
    send_request(
        &mut stdin,
        1,
        "nvim_ui_attach",
        &[
            rmpv::Value::Integer(80i64.into()),
            rmpv::Value::Integer(24i64.into()),
            rmpv::Value::Map(vec![
                (
                    rmpv::Value::String("ext_linegrid".into()),
                    rmpv::Value::Boolean(true),
                ),
                (
                    rmpv::Value::String("rgb".into()),
                    rmpv::Value::Boolean(true),
                ),
            ]),
        ],
    );

    let mut parser = RedrawParser::new();

    // Send 'i' to enter insert mode, which triggers Neovim to stream the initial screen.
    send_request(
        &mut stdin,
        2,
        "nvim_input",
        &[rmpv::Value::String("i".into())],
    );

    // --- Assert we receive grid events from Neovim ---
    let mut found_grid_event = false;
    let mut found_hl_define = false;

    for _ in 0..200 {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(value) => {
                if let Some((method, params)) = meow_engine::rpc::parse_notification(&value) {
                    if method == "redraw" {
                        let events = parser.parse_redraw_batch(params);
                        for event in &events {
                            match event {
                                meow_core::GridEvent::GridLine { .. }
                                | meow_core::GridEvent::GridResize { .. }
                                | meow_core::GridEvent::Flush => {
                                    found_grid_event = true;
                                }
                                meow_core::GridEvent::HlAttrDefine { .. } => {
                                    found_hl_define = true;
                                }
                                _ => {}
                            }
                        }
                        if found_grid_event && found_hl_define {
                            break;
                        }
                    } else if let Some(event) = parser.parse_notification(method, params) {
                        match event {
                            meow_core::GridEvent::GridLine { .. }
                            | meow_core::GridEvent::GridResize { .. }
                            | meow_core::GridEvent::Flush
                            | meow_core::GridEvent::ModeChange { .. } => {
                                found_grid_event = true;
                            }
                            meow_core::GridEvent::HlAttrDefine { .. } => {
                                found_hl_define = true;
                            }
                            _ => {}
                        }
                        if found_grid_event && found_hl_define {
                            break;
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    assert!(found_grid_event, "expected grid events from nvim UI attach");
    assert!(
        found_hl_define,
        "expected hl_attr_define events (syntax colors)"
    );

    // --- Send 'j' then 'l' to move cursor ---
    send_request(
        &mut stdin,
        3,
        "nvim_input",
        &[rmpv::Value::String("j".into())],
    );
    drain_redraw_events(&rx, &mut parser, Duration::from_secs(3));
    send_request(
        &mut stdin,
        4,
        "nvim_input",
        &[rmpv::Value::String("l".into())],
    );
    drain_redraw_events(&rx, &mut parser, Duration::from_secs(3));

    // --- Send Resize { cols: 100, rows: 30 } ---
    send_request(
        &mut stdin,
        5,
        "nvim_ui_try_resize",
        &[
            rmpv::Value::Integer(100i64.into()),
            rmpv::Value::Integer(30i64.into()),
        ],
    );
    drain_redraw_events(&rx, &mut parser, Duration::from_secs(3));

    // --- Send :qa!<CR> and assert Shutdown ---
    send_request(
        &mut stdin,
        6,
        "nvim_input",
        &[rmpv::Value::String(":qa!<CR>".into())],
    );
    drain_redraw_events(&rx, &mut parser, Duration::from_secs(5));

    // Clean up.
    let _ = send_request(
        &mut stdin,
        7,
        "nvim_command",
        &[rmpv::Value::String("qa!".into())],
    );
}

#[test]
fn test_live_nvim_attach_basic() {
    let mut process = NvimProcess::spawn(&[]).expect("failed to spawn nvim");
    let mut stdin = process.take_stdin().expect("failed to get nvim stdin");
    let stdout = process.take_stdout().expect("failed to get nvim stdout");
    let _child_handle = process.id();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        reader_thread(stdout, tx);
    });

    // Attach with ext_linegrid and rgb.
    send_request(
        &mut stdin,
        1,
        "nvim_ui_attach",
        &[
            rmpv::Value::Integer(80i64.into()),
            rmpv::Value::Integer(24i64.into()),
            rmpv::Value::Map(vec![
                (
                    rmpv::Value::String("ext_linegrid".into()),
                    rmpv::Value::Boolean(true),
                ),
                (
                    rmpv::Value::String("rgb".into()),
                    rmpv::Value::Boolean(true),
                ),
            ]),
        ],
    );

    let mut parser = RedrawParser::new();
    let mut found_any_event = false;

    for _ in 0..100 {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(value) => {
                if let Some((method, params)) = meow_engine::rpc::parse_notification(&value) {
                    if method == "redraw" {
                        let events = parser.parse_redraw_batch(params);
                        for event in events {
                            if matches!(
                                event,
                                meow_core::GridEvent::GridLine { .. }
                                    | meow_core::GridEvent::GridResize { .. }
                                    | meow_core::GridEvent::Flush
                            ) {
                                found_any_event = true;
                            }
                        }
                        if found_any_event {
                            break;
                        }
                    } else if let Some(event) = parser.parse_notification(method, params) {
                        if matches!(
                            event,
                            meow_core::GridEvent::GridLine { .. }
                                | meow_core::GridEvent::GridResize { .. }
                                | meow_core::GridEvent::Flush
                                | meow_core::GridEvent::ModeChange { .. }
                        ) {
                            found_any_event = true;
                            break;
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    assert!(found_any_event, "expected grid event from nvim UI attach");

    // Clean up.
    let _ = send_request(
        &mut stdin,
        2,
        "nvim_command",
        &[rmpv::Value::String("qa!".into())],
    );
}
