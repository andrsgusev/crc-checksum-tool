//! Error type shared by the command line front end and the checksum core.

use std::fmt;
use std::io;

/// Everything that can go wrong while hashing a file.
#[derive(Debug)]
pub enum ChecksumError {
    /// Opening or reading the target file failed.
    Io { path: String, source: io::Error },
    /// The requested algorithm name is not supported.
    UnknownAlgorithm(String),
    /// A flag arrived without its value, or the file argument is absent.
    MissingArgument(&'static str),
    /// The command line contained an option the tool does not know.
    BadUsage(String),
}

impl ChecksumError {
    /// Build an IO variant that remembers which path failed.
    pub fn io(path: impl Into<String>, source: io::Error) -> Self {
        ChecksumError::Io { path: path.into(), source }
    }

    /// Exit code the shell should see for this failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            ChecksumError::Io { .. } => 2,
            ChecksumError::UnknownAlgorithm(_) => 3,
            ChecksumError::MissingArgument(_) => 4,
            ChecksumError::BadUsage(_) => 5,
        }
    }
}

impl fmt::Display for ChecksumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChecksumError::Io { path, source } => write!(f, "cannot read {path}: {source}"),
            ChecksumError::UnknownAlgorithm(name) => {
                write!(f, "unknown algorithm {name:?}, expected crc32 or adler32")
            }
            ChecksumError::MissingArgument(what) => write!(f, "missing {what}"),
            ChecksumError::BadUsage(arg) => write!(f, "unexpected argument {arg:?}"),
        }
    }
}

impl std::error::Error for ChecksumError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ChecksumError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
