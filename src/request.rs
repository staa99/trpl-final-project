use crate::common::HttpCode;
use std::io::{BufRead, BufReader, Lines};
use std::net::{SocketAddr, TcpStream};

pub struct HttpRequest<'a> {
    pub method: String,
    pub path: String,
    pub version: String,
    pub body: Option<String>,
    peer_addr: Option<SocketAddr>,
    input_stream: Lines<BufReader<&'a mut TcpStream>>,
}

impl<'a> HttpRequest<'a> {
    pub fn parse_request(stream: &'a mut TcpStream) -> Result<Self, HttpCode> {
        let Ok(peer_addr) = stream.peer_addr() else {
            eprintln!("Failed to get TCP peer address");
            return Err(HttpCode::BadRequest);
        };

        let buf_reader = BufReader::new(stream);
        let mut request_lines = buf_reader.lines();

        let Some(Ok(path_line)) = request_lines.next() else {
            eprintln!("Failed to read request headers");
            return Err(HttpCode::BadRequest);
        };

        println!("Incoming Request: {path_line} {peer_addr}");

        let parts: Vec<&str> = path_line.split(' ').collect();

        let length = parts.len();
        if length < 3 {
            Err(HttpCode::BadRequest)
        } else {
            Ok(Self {
                method: parts[0].to_string(),
                version: parts[length - 1].to_string(),
                path: parts[1..length - 1].join(" ").to_string(),
                peer_addr: Some(peer_addr),
                body: None,
                input_stream: request_lines,
            })
        }
    }
}
