use rmpv::Value;
use std::io::{BufReader, Cursor, Read};
use std::process::ChildStdout;

pub fn encode_request(msgid: u64, method: &str, args: &[Value]) -> Vec<u8> {
    let request = Value::Array(vec![
        Value::Integer(1i64.into()),
        Value::Integer((msgid as i64).into()),
        Value::String(method.into()),
        Value::Array(args.to_vec()),
    ]);
    let mut buf = Vec::new();
    let _ = rmpv::encode::write_value(&mut buf, &request);
    buf
}

pub fn decode_message(buf: &[u8]) -> Option<(Value, usize)> {
    let mut cursor = Cursor::new(buf);
    let pos_before = cursor.position();
    let value = rmpv::decode::read_value(&mut cursor).ok()?;
    let pos_after = cursor.position();
    Some((value, (pos_after - pos_before) as usize))
}

pub fn parse_notification(value: &Value) -> Option<(&str, &[Value])> {
    let arr = value.as_array()?;
    if arr.len() < 3 {
        return None;
    }
    let msg_type = arr.first()?.as_u64()?;
    if msg_type != 0 {
        return None;
    }
    let method = arr.get(1)?.as_str()?;
    let params = arr.get(2)?.as_array()?;
    Some((method, params))
}

pub struct RedrawReader {
    reader: BufReader<ChildStdout>,
    buf: Vec<u8>,
}

impl RedrawReader {
    pub fn new(stdout: ChildStdout) -> Self {
        Self {
            reader: BufReader::new(stdout),
            buf: Vec::new(),
        }
    }

    /// Read the next msgpack message from stdout.
    /// Returns `None` on EOF.
    #[allow(clippy::while_let_loop)]
    pub fn read_message(&mut self) -> Option<Value> {
        loop {
            if self.buf.is_empty() {
                let mut tmp = [0u8; 4096];
                let n = match self.reader.read(&mut tmp) {
                    Ok(0) => return None,
                    Ok(n) => n,
                    Err(_) => return None,
                };
                self.buf.extend_from_slice(&tmp[..n]);
            }

            match decode_message(&self.buf) {
                Some((value, consumed)) => {
                    self.buf.drain(..consumed);
                    return Some(value);
                }
                None => {
                    let mut tmp = [0u8; 4096];
                    let n = match self.reader.read(&mut tmp) {
                        Ok(0) => return None,
                        Ok(n) => n,
                        Err(_) => return None,
                    };
                    self.buf.extend_from_slice(&tmp[..n]);
                }
            }
        }
    }
}
