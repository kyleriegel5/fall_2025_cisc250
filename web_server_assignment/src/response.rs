use std::fmt::{self, Display, Formatter};
use std::fs;
use serde::Serialize;
use serde_json;

#[derive(Serialize)]
pub struct User {
    pub id: u32,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq)]
pub enum ResponseCode {
    RequestOk,
    BadRequest,
    NotFound,
    NotImplemented,
    TeaPot,
    InternalServerError(String),
}

use ResponseCode::*;

impl Display for ResponseCode {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let line: &str = match self {
            RequestOk => "200 Ok",
            BadRequest => "400 Bad Request",
            NotFound => "404 Not Found",
            NotImplemented => "501 Not Implemented",
            TeaPot => "418 I'm a teapot",
            InternalServerError(_) => "500 Internal Server Error",
        };
        let protocol: &str = "HTTP/1.1";

        write!(f, "{protocol} {line}")
    }
}

pub struct Response {
    pub response_code: ResponseCode,
    pub content: String,
}

impl Display for Response {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}\r\n\r\n{}\r\n\r\n", self.response_code, self.content)
    }
}

impl Response {
    pub fn new(response_code: ResponseCode, path: Option<&String>) -> Self {
        let content: String = get_content(path);

        let content: String = match response_code {
            RequestOk => content,
            NotFound => get_content(Some(&String::from("404.html"))),
            BadRequest => get_content(Some(&String::from("400.html"))),
            NotImplemented => get_content(Some(&String::from("501.html"))),
            TeaPot => get_content(Some(&String::from("418.html"))),
            InternalServerError(_) => InternalServerError(String::new()).to_string(),
        };

        Self {
            response_code,
            content,
        }
    }

    pub fn json<T: Serialize>(value: &T) -> Self {
        let body: String = serde_json::to_string(value)
            .unwrap_or("{\"error\": \"serialization failed\"}".to_string());

        Response {
            response_code: ResponseCode::RequestOk,
            content: format!(
                "Content-Type: application/json\r\n\r\n{body}"
            ),
        }
    }
}

fn get_content(path: Option<&String>) -> String {
    match path {
        Some(p) => fs::read_to_string(p)
            .ok()
            .unwrap_or(String::from("Not found")),
        None => String::from(""),
    }
}