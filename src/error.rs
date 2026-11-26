use std::io::Error;
use chrono::ParseError;
use clap::error::ErrorKind;

#[derive(Debug)]
pub struct PlcsvError {
    pub kind: ErrorKind,
    pub message: String,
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