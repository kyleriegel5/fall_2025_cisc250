mod config;
mod request;
mod response;

pub use config::ServerConfig;

use crate::request::{Request, RequestKind::*};
use crate::response::{Response, ResponseCode::*};

use std::sync::Arc;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn handle_connection(
    mut stream: TcpStream,
    config: Arc<ServerConfig>,
) -> Result<(), ResponseCode> {

    let mut buffer = vec![0; 1024];
    stream.read(&mut buffer).await.map_err(|_| InternalServerError("read".into()))?;

    let request = Request::parse(&buffer)?;

    if request.protocol != "HTTP/1.1" {
        write_to_client(&mut stream, Response::new(BadRequest, None)).await?;
        return Err(BadRequest);
    }

    match request.kind {
        Get | Head => handle_get_or_head(&mut stream, request, &config).await,
        _ => {
            write_to_client(&mut stream, Response::new(NotImplemented, None)).await?;
            Err(NotImplemented)
        }
    }
}

async fn handle_get_or_head(
    stream: &mut TcpStream,
    request: Request,
    config: &ServerConfig,
) -> Result<(), ResponseCode> {

    let full_path = format!("{}/{}", config.public_dir, request.path);

    if fs::metadata(&full_path).await.is_err() {
        write_to_client(stream, Response::new(NotFound, None)).await?;
        return Err(NotFound);
    }

    let response = match request.kind {
        Head => Response::new(RequestOk, None),
        Get => Response::new(RequestOk, Some(&full_path)),
        _ => Response::new(NotImplemented, None),
    };

    write_to_client(stream, response).await
}

async fn write_to_client(
    stream: &mut TcpStream,
    response: Response,
) -> Result<(), ResponseCode> {
    stream
        .write_all(response.to_string().as_bytes())
        .await
        .map_err(|_| InternalServerError("write".into()))
}
