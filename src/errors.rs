
use std::path::PathBuf;

use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;
pub type AppResultU = Result<(), AppError>;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("{0}")]
    Errno(#[from] errno::Errno),
    #[error("File path encoding error")]
    FilepathEncoding,
    #[error("Invalid argument")]
    InvalidArgument,
    #[error("Placeholder index is out of range: `%{0}`")]
    InvalidPosition(usize),
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Not enough arguments")]
    NotEnoughArguments,
    #[error("Invalid number: {0}")]
    NumberFormat(#[from] std::num::ParseIntError),
    #[error("Target not found: {0:?}")]
    TargetNotFound(PathBuf),
    #[error("Invalid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
}
