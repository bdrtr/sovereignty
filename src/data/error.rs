use std::fmt;
use std::path::PathBuf;

/// Why `data/` could not be loaded. `Display` is written for the person editing the file.
#[derive(Debug)]
pub enum DataError {
    /// The file could not be read (missing, no permission…).
    Read {
        file: PathBuf,
        source: std::io::Error,
    },
    /// RON syntax, or a field the schema does not have.
    Parse {
        file: PathBuf,
        line: usize,
        column: usize,
        message: String,
    },
    /// Every file parses, but they disagree with each other or a value is out of range.
    Invalid { file: PathBuf, message: String },
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataError::Read { file, source } => {
                write!(f, "{}: cannot read: {source}", file.display())
            }
            DataError::Parse {
                file,
                line,
                column,
                message,
            } => write!(f, "{}:{line}:{column}: {message}", file.display()),
            DataError::Invalid { file, message } => write!(f, "{}: {message}", file.display()),
        }
    }
}

impl std::error::Error for DataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DataError::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}
