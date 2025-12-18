use std::fmt::{self, Display, Formatter};
use tokio::fs;

#[derive(Clone)]
pub enum ResponseCode {
    RequestOk,
    BadRequest,
    NotFound,
    NotImplemented,
    InternalServerError(String),
}

use ResponseCode::*;

impl Display for ResponseCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let code = match self {
            RequestOk => "200 OK",
            BadRequest => "400 Bad Request",
            NotFound => "404 Not Found",
            NotImplemented => "501 Not Implemented",
            InternalServerError(_) => "500 Internal Server Error",
        };

        write!(f, "HTTP/1.1 {}", code)
    }
}

pub struct Response {
    code: ResponseCode,
    body: String,
}

impl Response {
    pub fn new(code: ResponseCode, path: Option<&String>) -> Self {
        let body = match path {
            Some(p) => std::fs::read_to_string(p).unwrap_or_default(),
            None => String::new(),
        };

        Self { code, body }
    }
}

impl Display for Response {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}\r\n\r\n{}", self.code, self.body)
    }
}
