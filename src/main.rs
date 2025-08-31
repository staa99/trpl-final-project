mod common;
mod request;
mod response;
mod thread_pool;

use crate::common::*;
use crate::request::HttpRequest;
use crate::response::{HttpResponse, ResponseBody};
use crate::thread_pool::ThreadPool;
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path};
use std::thread;
use std::time::Duration;

fn main() {
    let thread_pool = ThreadPool::new();

    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("server listening on port: 7878");

    for stream in listener.incoming().take(20) {
        match stream {
            Ok(stream) => thread_pool.spawn(|| handle_connection(stream)),
            Err(err) => {
                eprintln!("Connection Error: {err}");
                continue;
            }
        };
    }
}

/// Handles an incoming TCP connection
fn handle_connection(mut stream: TcpStream) {
    let mut response = HttpResponse::new();

    if let Ok(parsed_request) = HttpRequest::parse_request(&mut stream) {
        response.version = parsed_request.version.clone();

        match handle_request(parsed_request, &mut response) {
            Ok(_) => {
                response.code = Some(HttpCode::OK);
                // request completed successfully
            }
            Err(code) => {
                response.code = Some(code);
            }
        }
    } else {
        eprintln!("Failed to parse request");
        response.code = Some(HttpCode::BadRequest);
    }

    response.write_response_with_error_log(&mut stream);
}

fn handle_request(request: HttpRequest, response: &mut HttpResponse) -> Result<(), HttpCode> {
    let path = get_file_path(&request)?;
    let path = format!("{CONTENT_ROOT}{path}");
    response.body = Some(ResponseBody::Path(path));

    Ok(())
}

fn get_file_path(request: &HttpRequest) -> Result<String, HttpCode> {
    let path = &request.path;
    if path == "/" {
        Ok(String::from("/index.html"))
    } else if path == "/sleep" {
        thread::sleep(Duration::from_secs(30));
        Ok(String::from("/sleep.html"))
    } else if accesses_parent(path) || path.starts_with(RESTRICTED_PATH) {
        Err(HttpCode::Forbidden)
    } else if !path.ends_with(".html") {
        Ok(format!("{path}.html"))
    } else {
        Ok(path.to_string())
    }
}

/// Returns true if the path ever accesses the parent.
/// We need this to ensure the path is constrained to the content root.
fn accesses_parent(path: &str) -> bool {
    let path = Path::new(path);
    let mut depth = 0;
    for component in path.components() {
        match component {
            Component::Normal(_) => {
                depth += 1;
            }
            Component::ParentDir => {
                depth -= 1;
            }
            _ => {}
        }

        if depth < 0 {
            return true;
        }
    }

    false
}
