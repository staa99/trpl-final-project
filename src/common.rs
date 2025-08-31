pub const CONTENT_ROOT: &str = "public";
pub const RESTRICTED_PATH: &str = "/__restricted";
pub const ERRORS_FOLDER: &str = "/__restricted/errors";
pub const DEFAULT_HTTP_VERSION: &str = "HTTP/1.1";

pub enum HttpCode {
    OK,
    BadRequest,
    Forbidden,
    NotFound,
    InternalServerError,
}

impl HttpCode {
    pub fn get_status_code(self: &Self) -> u16 {
        match self {
            HttpCode::OK => 200,
            HttpCode::BadRequest => 400,
            HttpCode::Forbidden => 403,
            HttpCode::NotFound => 404,
            HttpCode::InternalServerError => 500,
        }
    }

    pub fn get_status_description(self: &Self) -> String {
        match self {
            HttpCode::OK => "OK".to_string(),
            HttpCode::BadRequest => "Bad Request".to_string(),
            HttpCode::Forbidden => "Forbidden".to_string(),
            HttpCode::NotFound => "Not Found".to_string(),
            HttpCode::InternalServerError => "Internal Server Error".to_string(),
        }
    }

    pub fn get_status_message(self: &Self) -> String {
        let code = self.get_status_code();
        let description = self.get_status_description();

        format!("{code} {description}")
    }
}
