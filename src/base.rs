use actix_web::{error, http::StatusCode};
use r2d2_sqlite::rusqlite;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(thiserror::Error, Debug)]
pub enum Error {
  #[error(transparent)]
  Pool(#[from] r2d2::Error),
  #[error(transparent)]
  Database(#[from] rusqlite::Error),
  #[error(transparent)]
  Unauthorized(#[from] jsonwebtoken::errors::Error),
  #[error("no records found")]
  NoRecords,
  #[error("resource not found")]
  Resource,
  #[error("the file '/{0}' is not found")]
  NotFound(String),
}

impl error::ResponseError for Error {
  fn status_code(&self) -> StatusCode {
    match *self {
      Error::NotFound(..) => StatusCode::NOT_FOUND,
      Error::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
      _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }
}
