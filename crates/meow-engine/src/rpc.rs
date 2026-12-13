use rmpv::Value;
use std::io::{BufReader, Cursor, Read, Write};
use std::process::ChildStdout;

pub fn encode_request(msgid: u64, method: &str, args: &[Value]) -> Vec<u8> {
    let request = Value::Array(vec![
        Value::Integer(0i64.into()),
        Value::Integer((msgid as i64).into()),
        Value::String(method.into()),
        Value::Array(args.to_vec()),
    ]);
    let mut buf = Vec::new();
    let _ = rmpv::encode::write_value(&mut buf, &request);
    buf
}

pub fn write_request<W: Write>(
    writer: &mut W,
    msgid: u64,
    method: &str,
    args: &[Value],
) -> std::io::Result<()> {
    let payload = encode_request(msgid, method, args);
    writer.write_all(&payload)?;
    writer.flush()?;
    Ok(())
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
    match msg_type {
        0 => {
            // Request (not a notification) — ignore
            None
        }
        1 => {
            // Response — log error if non-nil
            if let Some(error) = arr.get(2)
                && !error.is_nil()
            {
                eprintln!("rpc response error: {error:?}");
            }
            None
        }
        2 => {
            // Notification
            let method = arr.get(1)?.as_str()?;
            let params = arr.get(2)?.as_array()?;
            Some((method, params))
        }
        _ => None,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_request_msg_type_is_zero() {
        let buf = encode_request(1, "nvim_input", &[]);
        let (value, _consumed) = decode_message(&buf).unwrap();
        let arr = value.as_array().unwrap();
        assert_eq!(arr[0].as_u64().unwrap(), 0);
    }

    #[test]
    fn test_parse_notification_msg_type_is_two() {
        let value = Value::Array(vec![
            Value::Integer(2i64.into()),
            Value::String("redraw".into()),
            Value::Array(vec![]),
        ]);
        let (method, params) = parse_notification(&value).unwrap();
        assert_eq!(method, "redraw");
        assert!(params.is_empty());
    }

    #[test]
    fn test_parse_notification_ignores_response() {
        let value = Value::Array(vec![
            Value::Integer(1i64.into()),
            Value::Integer(1i64.into()),
            Value::Integer(0i64.into()),
        ]);
        assert!(parse_notification(&value).is_none());
    }

    #[test]
    fn test_parse_notification_ignores_request() {
        let value = Value::Array(vec![
            Value::Integer(0i64.into()),
            Value::Integer(1i64.into()),
            Value::String("nvim_input".into()),
            Value::Array(vec![]),
        ]);
        assert!(parse_notification(&value).is_none());
    }
}
