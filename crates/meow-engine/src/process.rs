use async_channel::Sender as AsyncSender;
use meow_core::{EditorAction, GridEvent, RedrawBatch};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

pub struct NvimProcess {
    pub child: Option<Child>,
    pub stdin: Option<ChildStdin>,
    pub stdout: Option<ChildStdout>,
}

impl NvimProcess {
    pub fn spawn(file_args: &[String]) -> Result<Self, std::io::Error> {
        let mut cmd = Command::new("nvim");
        cmd.arg("--embed");
        for arg in file_args {
            cmd.arg(arg);
        }
        cmd.stdin(Stdio::piped());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::inherit());

        let mut child = cmd.spawn()?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();

        Ok(Self {
            child: Some(child),
            stdin,
            stdout,
        })
    }

    pub fn stdin(&self) -> Option<&ChildStdin> {
        self.stdin.as_ref()
    }

    pub fn take_stdin(&mut self) -> Option<ChildStdin> {
        self.stdin.take()
    }

    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.stdout.take()
    }

    pub fn id(&self) -> Option<u32> {
        self.child.as_ref().map(|c| c.id())
    }
}

impl Drop for NvimProcess {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub struct Engine {
    child: Option<Child>,
    _writer: Option<std::thread::JoinHandle<()>>,
    _reader: Option<std::thread::JoinHandle<()>>,
}

impl Engine {
    pub fn start(
        stdin: ChildStdin,
        stdout: ChildStdout,
        child: Child,
        action_rx: std::sync::mpsc::Receiver<meow_core::EditorAction>,
        batch_tx: AsyncSender<RedrawBatch>,
    ) -> Result<Self, std::io::Error> {
        let writer = std::thread::spawn(move || {
            writer_loop(stdin, action_rx);
        });
        let reader = std::thread::spawn(move || {
            reader_loop(stdout, batch_tx);
        });
        Ok(Self {
            child: Some(child),
            _writer: Some(writer),
            _reader: Some(reader),
        })
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[allow(unused_assignments)]
fn writer_loop(mut stdin: ChildStdin, action_rx: std::sync::mpsc::Receiver<EditorAction>) {
    let mut msgid: u64 = 0;
    for action in action_rx {
        match action {
            EditorAction::Attach { cols, rows } => {
                let args = vec![
                    rmpv::Value::Integer((cols as i64).into()),
                    rmpv::Value::Integer((rows as i64).into()),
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
                ];
                let _ = crate::rpc::write_request(&mut stdin, msgid, "nvim_ui_attach", &args);
                msgid += 1;
            }
            EditorAction::Mouse {
                button,
                action,
                modifier,
                grid,
                row,
                col,
            } => {
                let args = vec![
                    rmpv::Value::String(button.into()),
                    rmpv::Value::String(action.into()),
                    rmpv::Value::String(modifier.into()),
                    rmpv::Value::Integer((grid as i64).into()),
                    rmpv::Value::Integer((row as i64).into()),
                    rmpv::Value::Integer((col as i64).into()),
                ];
                let _ = crate::rpc::write_request(&mut stdin, msgid, "nvim_input_mouse", &args);
                msgid += 1;
            }
            EditorAction::KeyInput(key) => {
                let args = vec![rmpv::Value::String(key.into())];
                let _ = crate::rpc::write_request(&mut stdin, msgid, "nvim_input", &args);
                msgid += 1;
            }
            EditorAction::Resize { cols, rows } => {
                let args = vec![
                    rmpv::Value::Integer((cols as i64).into()),
                    rmpv::Value::Integer((rows as i64).into()),
                ];
                let _ = crate::rpc::write_request(&mut stdin, msgid, "nvim_ui_try_resize", &args);
                msgid += 1;
            }
            EditorAction::OpenFile(path) => {
                let args = vec![rmpv::Value::String(
                    format!("edit {}", path.display()).into(),
                )];
                let _ = crate::rpc::write_request(&mut stdin, msgid, "nvim_command", &args);
                msgid += 1;
            }
            EditorAction::Quit => {
                let args = vec![rmpv::Value::String("qa!".into())];
                let _ = crate::rpc::write_request(&mut stdin, msgid, "nvim_command", &args);
                msgid += 1;
                break;
            }
        }
    }
}

fn reader_loop(stdout: ChildStdout, batch_tx: AsyncSender<meow_core::RedrawBatch>) {
    let mut reader = crate::rpc::RedrawReader::new(stdout);
    let mut parser = crate::redraw::RedrawParser::new();
    let mut pending: Vec<GridEvent> = Vec::new();

    while let Some(value) = reader.read_message() {
        match crate::rpc::parse_notification(&value) {
            Some((method, params)) => {
                if method == "redraw" {
                    let events = parser.parse_redraw_batch(params);
                    for event in events {
                        if matches!(event, GridEvent::Flush) {
                            pending.push(event);
                            let batch = RedrawBatch {
                                events: std::mem::take(&mut pending),
                            };
                            if batch_tx.try_send(batch).is_err() {
                                return;
                            }
                        } else {
                            pending.push(event);
                        }
                    }
                } else if let Some(event) = parser.parse_notification(method, params) {
                    pending.push(event);
                }
            }
            None => continue,
        }
    }

    let _ = batch_tx.try_send(RedrawBatch {
        events: vec![GridEvent::Shutdown],
    });
}
