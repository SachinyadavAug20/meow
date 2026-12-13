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
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR set");
    let cargo_toml = std::path::Path::new(&manifest_dir)
        .join("../../Cargo.toml")
        .canonicalize()
        .expect("Cargo.toml exists")
        .to_string_lossy()
        .to_string();

    let mut process = NvimProcess::spawn(&[cargo_toml.clone()]).expect("failed to spawn nvim");
    let mut stdin = process.take_stdin().expect("failed to get nvim stdin");
    let stdout = process.take_stdout().expect("failed to get nvim stdout");
    let _child_handle = process.id();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        reader_thread(stdout, tx);
    });

    // Send nvim_ui_attach request with ext_linegrid: true (and rgb: true).
    let request = rmpv::Value::Array(vec![
        rmpv::Value::Integer(0i64.into()),
        rmpv::Value::Integer(1i64.into()),
        rmpv::Value::String("nvim_ui_attach".into()),
        rmpv::Value::Array(vec![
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
        ]),
    ]);
    let mut buf = Vec::new();
    rmpv::encode::write_value(&mut buf, &request).unwrap();
    stdin.write_all(&buf).unwrap();
    stdin.flush().unwrap();

    let mut parser = RedrawParser::new();
    let mut found_workspace = false;

    // Read messages until we observe a grid line whose text contains "[workspace]",
    // proving Neovim opened Cargo.toml and streamed real buffer content over ext_linegrid.
    for _ in 0..400 {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(value) => {
                if let Some((method, params)) = meow_engine::rpc::parse_notification(&value) {
                    if method == "redraw" {
                        let events = parser.parse_redraw_batch(params);
                        for event in events {
                            if let meow_core::GridEvent::GridLine { cells, .. } = &event {
                                let line: String = cells.iter().map(|c| c.char).collect();
                                if line.contains("[workspace]") {
                                    found_workspace = true;
                                }
                            }
                        }
                    } else if let Some(event) = parser.parse_notification(method, params) {
                        if let meow_core::GridEvent::GridLine { cells, .. } = &event {
                            let line: String = cells.iter().map(|c| c.char).collect();
                            if line.contains("[workspace]") {
                                found_workspace = true;
                            }
                        }
                    }
                    if found_workspace {
                        break;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    assert!(
        found_workspace,
        "expected nvim to stream Cargo.toml content ([workspace]) over ext_linegrid"
    );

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
