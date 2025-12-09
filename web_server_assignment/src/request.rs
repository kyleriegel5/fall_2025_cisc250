use std::fmt::{self, Display, Formatter};

use std::{
    io::{BufReader, prelude::*},
    net::TcpStream,
};

#[derive(Debug, PartialEq, Eq)]
pub enum RequestKind {
    Options,
    Get,
    Head,
    Post,
    Put,
    Delete,
    Trace,
    Connect,
    Unknown,
}

use RequestKind::*;

impl Display for RequestKind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let line: &str = match self {
            Options => "OPTIONS",
            Get => "GET",
            Head => "HEAD",
            Post => "POST",
            Put => "PUT",
            Delete => "DELETE",
            Trace => "TRACE",
            Connect => "CONNECT",
            Unknown => "UNKNOWN",
        };
        write!(f, "{line}")
    }
}

#[allow(dead_code)]
pub struct RequestOption {
    name: String,
    value: String,
}

#[allow(dead_code)]
pub struct Request {
    pub kind: RequestKind,
    pub path: String,
    pub protocol: Option<String>,
    pub options: Vec<RequestOption>,
}

impl Request {
    pub fn new(buffer_reader: BufReader<&TcpStream>) -> Self {
        let request: Vec<_> = buffer_reader
            .lines()
            .map_while(Result::ok)
            .take_while(|s| !s.is_empty())
            .collect();

        // split our header into different parts
        let parts: Vec<&str> = request
            .first()
            .map(|p| p.split_whitespace().collect::<Vec<&str>>())
            .unwrap_or_default();

        // Match the operation given in the header
        let kind: RequestKind = match *parts.first().unwrap_or(&"") {
            "OPTIONS" => Options,
            "GET" => Get,
            "HEAD" => Head,
            "POST" => Post,
            "PUT" => Put,
            "DELETE" => Delete,
            "TRACE" => Trace,
            "CONNECT" => Connect,
            _ => Unknown,
        };

        let mut path: String = match kind {
            Get | Head => parts.get(1).unwrap_or(&"").replacen("/", "", 1),
            _ => String::from(""),
        };

        // if our path is empty, set it to index.html
        // This could be improved by not having a hard coded
        // file name here
        if path.is_empty() {
            path = "index.html".to_string();
        }

        let protocol: Option<String> = parts.get(2).map(|p| p.to_string());

        let options: Vec<RequestOption> = request
            .iter()
            .map(|i| i.split_once(": "))
            .filter(|i| i.is_some())
            .map(|v| RequestOption {
                name: v.unwrap().0.to_string(),
                value: v.unwrap().1.to_string(),
            })
            .collect();

        Self {
            kind,
            path,
            protocol,
            options,
        }
    }
}
