//! Messages on the wire: `Content-Length: n`, an empty line, and n bytes.

use crate::json::Json;

/// The longest message.
pub const LONGEST: usize = 1 << 20;
/// The longest header.
const HEADER: usize = 256;
const FIRST: &[u8] = b"Content-Length:";

/// Puts messages together from what comes in.
#[derive(Default)]
pub struct Messages {
    bytes: Vec<u8>,
}

impl Messages {
    pub fn push(&mut self, bytes: &[u8]) {
        self.bytes.extend(bytes);
    }

    /// The next message that is complete. After an error nothing more can be
    /// read.
    pub fn take(&mut self) -> Result<Option<Json>, String> {
        // A page in a browser can connect too. It does not begin like this.
        let start = self.bytes.len().min(FIRST.len());
        if self.bytes[..start] != FIRST[..start] {
            return Err("no debugger is speaking".into());
        }
        let end = self.bytes.windows(4).position(|four| four == b"\r\n\r\n");
        let Some(end) = end.filter(|&end| end <= HEADER) else {
            if self.bytes.len() > HEADER {
                return Err("a header is too long".into());
            }
            return Ok(None);
        };
        let header = String::from_utf8_lossy(&self.bytes[FIRST.len()..end]).into_owned();
        let length = header.lines().next().unwrap_or_default().trim();
        let length: usize = length
            .parse()
            .map_err(|_| format!("a bad length: {length}"))?;
        if length > LONGEST {
            return Err(format!("a message of {length} bytes"));
        }
        let body = end + 4;
        if self.bytes.len() < body + length {
            return Ok(None);
        }
        let message = Json::parse(&self.bytes[body..body + length])?;
        self.bytes.drain(..body + length);
        Ok(Some(message))
    }
}

/// The bytes of a message.
pub fn frame(message: &Json) -> Vec<u8> {
    let body = message.to_string();
    format!("Content-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}
