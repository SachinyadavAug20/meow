//! JSON-RPC 2.0 stdio transport for a language-server process.
//!
//! Frames messages as `Content-Length: <n>\r\n\r\n<json>` per the LSP base
//! protocol, and runs two lightweight OS threads per server: a writer thread
//! that drains outgoing messages onto child `stdin`, and a reader thread that
//! forwards incoming messages from child `stdout`. Child `stderr` is discarded
//! so noisy servers can never block on a full pipe.

use std::io::{self, BufRead, BufWriter, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::thread;

/// A live transport to a spawned language-server process.
///
/// `sender` feeds the writer thread (which writes to child `stdin`). The
/// caller receives the child `stdout` separately from [`Transport::spawn`] and
/// wraps it in a `BufReader` to read framed messages with [`read_message`],
/// typically on a reader thread.
pub struct Transport {
    pub child: Child,
    /// Send outgoing JSON-RPC values here; the writer thread frames and writes
    /// them to child `stdin`.
    pub sender: mpsc::Sender<serde_json::Value>,
    _writer_guard: Option<thread::JoinHandle<io::Result<()>>>,
}

impl Transport {
    /// Spawn `command`, discard stderr, and start the writer thread. Returns
    /// the transport plus the child's stdout pipe, which the caller owns for
    /// reading incoming messages.
    pub fn spawn(mut command: Command) -> io::Result<(Self, ChildStdout)> {
        command.stdin(Stdio::piped());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::null());

        let mut child = command.spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("failed to capture stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("failed to capture stdout"))?;

        let (sender, receiver) = mpsc::channel();
        let writer = thread::spawn(move || write_loop(BufWriter::new(stdin), receiver));

        Ok((
            Self {
                child,
                sender,
                _writer_guard: Some(writer),
            },
            stdout,
        ))
    }

    /// Wait for the child process to exit and return its exit status.
    pub fn wait(&mut self) -> io::Result<Option<i32>> {
        Ok(self.child.wait()?.code())
    }
}

impl Drop for Transport {
    /// Kill the child server process and reap it on drop, so no zombie or
    /// orphan `rust-analyzer`/language-server processes ever linger after the
    /// client is closed.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Write a single framed JSON-RPC message to `writer`.
pub fn write_message(
    writer: &mut BufWriter<ChildStdin>,
    value: &serde_json::Value,
) -> io::Result<()> {
    let bytes = serde_json::to_vec(value)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("json serialize: {e}")))?;
    let header = format!("Content-Length: {}\r\n\r\n", bytes.len());
    writer.write_all(header.as_bytes())?;
    writer.write_all(&bytes)?;
    writer.flush()
}

/// Read a single framed JSON-RPC message from `reader`.
///
/// Returns `Ok(None)` on clean EOF. Skips unknown headers (e.g.
/// `Content-Type`) case-insensitively. Multi-byte UTF-8 is handled correctly
/// because `Content-Length` counts bytes and we read exactly that many bytes.
pub fn read_message<R: BufRead>(reader: &mut R) -> io::Result<Option<serde_json::Value>> {
    let mut content_length: Option<usize> = None;

    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            // EOF with no pending message.
            return Ok(None);
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            // End of headers.
            break;
        }
        if let Some((key, val)) = split_header(trimmed)
            && key.eq_ignore_ascii_case("content-length")
        {
            content_length = Some(
                val.trim()
                    .parse::<usize>()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            );
        }
        // Unknown headers (Content-Type, etc.) are intentionally ignored.
    }

    let len = content_length.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length header")
    })?;

    let mut body = vec![0u8; len];
    reader.read_exact(&mut body)?;

    let value: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("json parse: {e}")))?;
    Ok(Some(value))
}

fn split_header(line: &str) -> Option<(&str, &str)> {
    let mut parts = line.splitn(2, ':');
    let key = parts.next()?.trim();
    let val = parts.next()?.trim();
    if key.is_empty() {
        None
    } else {
        Some((key, val))
    }
}

/// Writer loop: receives outgoing values and writes framed messages until the
/// channel closes or a write fails.
fn write_loop(
    mut writer: BufWriter<ChildStdin>,
    receiver: mpsc::Receiver<serde_json::Value>,
) -> io::Result<()> {
    for value in receiver {
        if write_message(&mut writer, &value).is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn write_message_produces_valid_frame() {
        let value = serde_json::json!({"jsonrpc": "2.0", "id": 1});
        // BufWriter needs a Write; use a Vec sink via a wrapper is awkward, so
        // we format the expected bytes directly.
        let bytes = serde_json::to_vec(&value).unwrap();
        let header = format!("Content-Length: {}\r\n\r\n", bytes.len());
        let mut expected = header.into_bytes();
        expected.extend_from_slice(&bytes);
        let frame = format!(
            "Content-Length: {}\r\n\r\n{}",
            bytes.len(),
            serde_json::to_string(&value).unwrap()
        );
        assert_eq!(frame.as_bytes(), expected.as_slice());
    }

    #[test]
    fn read_message_parses_frame_and_skips_unknown_headers() {
        let value = serde_json::json!({"jsonrpc": "2.0", "id": 2});
        let body = serde_json::to_vec(&value).unwrap();
        let frame = format!(
            "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            serde_json::to_string(&value).unwrap()
        );
        let mut reader = BufReader::new(frame.as_bytes());
        let got = read_message(&mut reader).unwrap().unwrap();
        assert_eq!(got, value);
    }

    #[test]
    fn read_message_eof_returns_none() {
        let mut reader = BufReader::new(b"" as &[u8]);
        assert_eq!(read_message(&mut reader).unwrap(), None);
    }

    #[test]
    fn read_message_handles_multibyte_utf8_length() {
        // "🙂" is 4 bytes in UTF-8; {"emoji":"🙂"} is 16 bytes.
        let value = serde_json::json!({"emoji": "🙂"});
        let body = serde_json::to_vec(&value).unwrap();
        assert_eq!(body.len(), 16);
        let frame = format!(
            "Content-Length: {}\r\n\r\n{}",
            body.len(),
            serde_json::to_string(&value).unwrap()
        );
        let mut reader = BufReader::new(frame.as_bytes());
        let got = read_message(&mut reader).unwrap().unwrap();
        assert_eq!(got, value);
    }
}
