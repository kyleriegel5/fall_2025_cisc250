mod request;
mod response;

use crate::request::Request;
use crate::request::RequestKind::*;
use crate::response::{Response, User};
use crate::response::ResponseCode::{self, *};
use std::fs;
use std::io::{BufReader, prelude::*};
use std::net::TcpStream;

pub fn handle_connection(stream: TcpStream) -> Result<(), ResponseCode> {
    // Open a reader on our TcpStream
    let buf_reader: BufReader<&TcpStream> = BufReader::new(&stream);
    // Parse the buffer into a request object
    let request: Request = Request::new(buf_reader);

    // Return BadRequest if not the protocol we understand
    if request.protocol.as_ref().is_none_or(|p| p != "HTTP/1.1") {
        write_to_clients(stream, Response::new(BadRequest, None))?;
        return Err(BadRequest);
    }

    // Check kind and run the appropriate handler
    match request.kind {
        Get | Head => handle_get_or_head(stream, request),
        _ => {
            write_to_clients(stream, Response::new(TeaPot, None))?;
            Err(TeaPot)
        }
    }
}

fn handle_get_or_head(stream: TcpStream, request: Request) -> Result<(), ResponseCode> {

    if request.path == "api/user" {
        use crate::response::Response;

        let user = User {
            id: 1,
            name: "Kyle".to_string(),
        };

        let response: Response = Response::json(&user);
        return write_to_clients(stream, response);
    }

    let exists: Result<bool, std::io::Error> = fs::exists(&request.path);
    if exists.is_err() || !exists.unwrap() {
        write_to_clients(stream, Response::new(NotFound, None))?;
        return Err(NotFound);
    }

    let response: Response = match request.kind {
        Head => Response::new(RequestOk, None),
        _ => Response::new(RequestOk, Some(&request.path)),
    };
    write_to_clients(stream, response)
}

// Writes to our clients
fn write_to_clients(mut stream: TcpStream, response: Response) -> Result<(), ResponseCode> {
    match stream.write_all(response.to_string().as_bytes()) {
        Ok(_) => Ok(()),
        Err(_) => Err(ResponseCode::InternalServerError(String::from(
            "Failed to write Stream",
        ))),
    }
}
