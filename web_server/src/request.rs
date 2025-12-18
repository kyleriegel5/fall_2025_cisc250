use std::str;

#[derive(Debug)]
pub enum RequestKind {
    Get,
    Head,
    Other,
}

#[derive(Debug)]
pub struct Request {
    pub kind: RequestKind,
    pub path: String,
    pub protocol: String,
}

impl Request {
    pub fn parse(buffer: &[u8]) -> Result<Self, String> {
        let text = str::from_utf8(buffer).map_err(|_| "Invalid UTF-8")?;
        let mut lines = text.lines();

        let first = lines.next().ok_or("Empty request")?;
        let mut parts = first.split_whitespace();

        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("").trim_start_matches('/').to_string();
        let protocol = parts.next().unwrap_or("").to_string();

        let kind = match method {
            "GET" => RequestKind::Get,
            "HEAD" => RequestKind::Head,
            _ => RequestKind::Other,
        };

        Ok(Self { kind, path, protocol })
    }
}
