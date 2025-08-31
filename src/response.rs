use crate::common::*;
use std::io::Write;
use std::net::TcpStream;
use std::{fs, io};

pub enum ResponseBody {
    Raw(String),
    Path(String),
}

pub struct HttpResponse {
    pub version: String,
    pub code: Option<HttpCode>,
    pub body: Option<ResponseBody>,
}

impl HttpResponse {
    pub fn init_default(version: &str, code: HttpCode) -> HttpResponse {
        let body = Self::get_default_body(&code);
        HttpResponse {
            version: version.to_string(),
            code: Some(code),
            body: Some(body),
        }
    }

    pub fn new() -> HttpResponse {
        HttpResponse {
            version: DEFAULT_HTTP_VERSION.to_string(),
            code: None,
            body: None,
        }
    }

    pub fn write_response_with_error_log(self: Self, mut stream: &mut TcpStream) {
        if let Err(e) = self.write_response_internal(&mut stream, 0) {
            eprintln!("Failed to write response: {e}")
        }
    }

    fn write_response_internal(
        mut self: Self,
        stream: &mut TcpStream,
        depth: u8,
    ) -> Result<(), io::Error> {
        match self {
            HttpResponse {
                version,
                code: Some(code),
                body: Some(ResponseBody::Raw(raw_content)),
                ..
            } => Self::write_raw_content(&version, &code, &raw_content, stream),

            HttpResponse {
                version,
                code: Some(code),
                body: Some(ResponseBody::Path(path)),
                ..
            } => match fs::read_to_string(path) {
                Ok(raw_content) => Self::write_raw_content(&version, &code, &raw_content, stream),

                Err(err) => {
                    let err = err.to_string();
                    if depth < 2 && err.contains("os error 2") {
                        HttpResponse::init_default(&version, HttpCode::NotFound)
                            .write_response_internal(stream, depth + 1)
                    } else {
                        let raw_content = format!("Error Occurred: {err}");
                        Self::write_raw_content(&version, &code, &raw_content, stream)
                    }
                }
            },
            _ => {
                let code = self.code.unwrap_or(HttpCode::BadRequest);
                self.body = Some(self.body.unwrap_or(Self::get_default_body(&code)));
                self.code = Some(code);

                if depth < 2 {
                    self.write_response_internal(stream, depth + 1)
                } else {
                    let raw_content = "Error Occurred: The request could not be handled correctly";
                    Self::write_raw_content(
                        &self.version,
                        &self.code.unwrap(),
                        &raw_content,
                        stream,
                    )
                }
            }
        }
    }

    fn write_raw_content(
        version: &str,
        code: &HttpCode,
        content: &str,
        stream: &mut TcpStream,
    ) -> Result<(), io::Error> {
        let message = code.get_status_message();
        let content_length = content.len();

        println!("Response: {message}");

        let mut response = format!("{version} {message}\r\n");
        response =
            format!("{response}Content-Length: {content_length}\r\nServer: MyRustStarter\r\n");
        response = format!("{response}\r\n{content}");
        stream.write_all(response.as_bytes())
    }

    fn get_default_body(http_code: &HttpCode) -> ResponseBody {
        match http_code {
            HttpCode::OK => ResponseBody::Raw("".to_string()),
            _ => {
                let code = http_code.get_status_code();
                ResponseBody::Path(format!("{CONTENT_ROOT}{ERRORS_FOLDER}/{code}.html"))
            }
        }
    }
}
