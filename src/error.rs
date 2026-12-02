use std::io::Error;
use chrono::ParseError;
use clap::error::ErrorKind;
use crate::error::TaskParseError::DateParsingError;

#[derive(Debug)]
pub struct PlcsvError {
    pub kind: ErrorKind,
    pub message: String,
}

/// Error raised when a task cannot be parsed because it's missing both its ID and Name. Otherwise, it is partially parsed with a warning.
pub enum TaskParseError {
    /// Includes the task ID and chrono parse error.
    DateParsingError(String, String),
    UndefinedTaskError,
    /// String => task id, defined for null tasks
    NullTaskError(String),
}

impl From<(String, ParseError)> for TaskParseError {
    fn from(err: (String, ParseError)) -> TaskParseError {
        let (id, err) = err;
        DateParsingError(id, err.to_string())
    }
}

impl PlcsvError {
    pub fn new(kind: ErrorKind, message: &str) -> Self {
        PlcsvError { kind, message: String::from(message) }
    }
}

impl From<ParseError> for PlcsvError {
    fn from(value: ParseError) -> Self {
        Self::new(ErrorKind::InvalidValue, &value.to_string())
    }
}

impl From<csv::Error> for PlcsvError {
    fn from(value: csv::Error) -> Self {
        Self::new(ErrorKind::Io, &value.to_string())
    }
}

impl From<Error> for PlcsvError{
    fn from(value: Error) -> Self {
        Self::new(ErrorKind::Io, &value.to_string())
    }
}