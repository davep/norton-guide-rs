//! Provides the error types for the Norton Guide library.

use thiserror::Error;

/// Error type for the Norton Guide library.
#[derive(Error, Debug)]
pub enum NortonGuideError {
    /// Error variant for an unexpected magic number in the Norton Guide file.
    #[error("unexpected magic number {found:?}")]
    BadMagicError { found: u16 },

    /// Error variant for an unexpected entry type in the Norton Guide file.
    #[error("unexpected entry type {found:?}")]
    UnexpectedEntryTypeError { found: u16 },

    /// Error variant for a mismatched entry type in the Norton Guide file,
    /// where a specific entry type was expected.
    #[error("unexpected entry type: expected {expected}, found {found}")]
    BadEntryTypeError { expected: u16, found: u16 },

    /// Error variant used when a short entry is expected but a long entry is found.
    #[error("entry is not a short entry")]
    NotShortError,

    /// Error variant used when a long entry is expected but a short entry is found.
    #[error("entry is not a long entry")]
    NotLongError,

    /// Error variant used when an offset is outside the bounds of the guide file.
    #[error("offset {offset} is out of bounds for file of length {file_len}")]
    OffsetOutOfBounds {
        /// The requested byte offset.
        offset: u64,
        /// The total length of the guide file in bytes.
        file_len: u64,
    },

    /// Error variant for IO errors.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

// errors.rs ends here
