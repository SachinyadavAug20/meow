use crate::redraw::RedrawParser;
use crate::rpc::{RedrawReader, encode_request, parse_notification};
use meow_core::{CoreError, EditorAction, EditorEngine, GridEvent, RedrawBatch};
use rmpv::Value;
use std::future::Future;
use std::io::Write;
use std::pin::Pin;
use std::process::{ChildStdin, ChildStdout};
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

pub struct NvimEngine {
    stdin: Arc<StdMutex<ChildStdin>>,
    msgid: Arc<AtomicU64>,
    redraw_rx: mpsc::Receiver<RedrawBatch>,
}

pub struct NvimRedrawReader {
    reader: RedrawReader,
    parser: RedrawParser,
    tx: mpsc::Sender<RedrawBatch>,
}

impl NvimEngine {
    pub fn new(stdin: ChildStdin, redraw_rx: mpsc::Receiver<RedrawBatch>) -> Self {
        Self {
            stdin: Arc::new(StdMutex::new(stdin)),
            msgid: Arc::new(AtomicU64::new(0)),
            redraw_rx,
        }
    }

    /// Send `nvim_ui_attach` to initialize the UI.
    pub fn attach(&self, cols: u32, rows: u32) -> Result<(), CoreError> {
        let args = vec![
            Value::Integer((cols as i64).into()),
            Value::Integer((rows as i64).into()),
            Value::Map(vec![(
                Value::String("ext_linegrid".into()),
                Value::Boolean(true),
            )]),
        ];
        self.send_request("nvim_ui_attach", &args)
    }

    /// Send a key input to nvim.
    pub fn input(&self, key: &str) -> Result<(), CoreError> {
        let args = vec![Value::String(key.into())];
        self.send_request("nvim_input", &args)
    }

    /// Request a UI resize.
    pub fn resize(&self, cols: u32, rows: u32) -> Result<(), CoreError> {
        let args = vec![
            Value::Integer((cols as i64).into()),
            Value::Integer((rows as i64).into()),
        ];
        self.send_request("nvim_ui_try_resize", &args)
    }

    /// Send a quit command to nvim.
    pub fn quit(&self) -> Result<(), CoreError> {
        let args = vec![Value::String("qa!".into())];
        self.send_request("nvim_command", &args)
    }

    /// Open a file in nvim.
    pub fn open_file(&self, path: &str) -> Result<(), CoreError> {
        let args = vec![Value::String(format!("edit {path}").into())];
        self.send_request("nvim_command", &args)
    }

    fn send_request(&self, method: &str, args: &[Value]) -> Result<(), CoreError> {
        let id = self.msgid.fetch_add(1, Ordering::Relaxed);
        let payload = encode_request(id, method, args);
        let mut stdin = self.stdin.lock().unwrap();
        stdin.write_all(&payload).map_err(CoreError::Io)?;
        stdin.flush().map_err(CoreError::Io)?;
        Ok(())
    }

    /// Get the next redraw batch from the channel (non-blocking).
    pub fn try_next_batch_inner(&mut self) -> Option<RedrawBatch> {
        self.redraw_rx.try_recv().ok()
    }
}

impl NvimRedrawReader {
    pub fn new(stdout: ChildStdout, tx: mpsc::Sender<RedrawBatch>) -> Self {
        Self {
            reader: RedrawReader::new(stdout),
            parser: RedrawParser::new(),
            tx,
        }
    }

    /// Main loop: read messages from nvim stdout, parse redraw events, send batches on flush.
    pub fn run(mut self) {
        let mut pending_events: Vec<GridEvent> = Vec::new();

        while let Some(value) = self.reader.read_message() {
            match parse_notification(&value) {
                Some((method, params)) => {
                    if let Some(event) = self.parser.parse_notification(method, params) {
                        match event {
                            GridEvent::Flush => {
                                pending_events.push(event);
                                let batch = {
                                    self.parser.set_events(std::mem::take(&mut pending_events));
                                    self.parser.take_batch()
                                };
                                if self.tx.send(batch).is_err() {
                                    break;
                                }
                            }
                            other => pending_events.push(other),
                        }
                    }
                }
                None => continue,
            }
        }
    }
}
impl EditorEngine for NvimEngine {
    type Error = CoreError;

    fn send_action(
        &mut self,
        action: EditorAction,
    ) -> Pin<Box<dyn Future<Output = Result<(), CoreError>> + Send + '_>> {
        Box::pin(async move {
            match action {
                EditorAction::KeyInput(key) => self.input(&key)?,
                EditorAction::Resize { cols, rows } => self.resize(cols, rows)?,
                EditorAction::OpenFile(path) => {
                    let path_str = path.to_string_lossy().to_string();
                    self.open_file(&path_str)?
                }
                EditorAction::Quit => self.quit()?,
            }
            Ok(())
        })
    }

    fn next_redraw_batch(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<RedrawBatch>, CoreError>> + Send + '_>> {
        Box::pin(async move { Ok(self.try_next_batch_inner()) })
    }

    fn try_next_batch(&mut self) -> Option<RedrawBatch> {
        self.try_next_batch_inner()
    }

    fn attach(
        &mut self,
        cols: u32,
        rows: u32,
    ) -> Pin<Box<dyn Future<Output = Result<(), CoreError>> + Send + '_>> {
        Box::pin(async move { NvimEngine::attach(self, cols, rows) })
    }
}
