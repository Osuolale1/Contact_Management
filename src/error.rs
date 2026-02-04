use std::fmt;
use std::io;

#[derive(Debug)]
pub enum ContactError {
    NotFound(String),
    DuplicateName(String),
    InvalidEmail(String),
    InvalidPhone(String),
    CsvError(csv::Error),
    IoError(io::Error),
}

impl fmt::Display for ContactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContactError::NotFound(name) => write!(f, "Contact '{}' not found", name),
            ContactError::DuplicateName(name) => write!(f, "Contact '{}' already exists", name),
            ContactError::InvalidEmail(email) => write!(f, "Invalid email format: {}", email),
            ContactError::InvalidPhone(phone) => write!(f, "Invalid phone format: {}", phone),
            ContactError::CsvError(e) => write!(f, "CSV error: {}", e),
            ContactError::IoError(e) => write!(f, "IO error: {}", e),
        }
    }
}

impl std::error::Error for ContactError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ContactError::CsvError(e) => Some(e),
            ContactError::IoError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<csv::Error> for ContactError {
    fn from(err: csv::Error) -> Self {
        ContactError::CsvError(err)
    }
}

impl From<io::Error> for ContactError {
    fn from(err: io::Error) -> Self {
        ContactError::IoError(err)
    }
}

pub type Result<T> = std::result::Result<T, ContactError>;
