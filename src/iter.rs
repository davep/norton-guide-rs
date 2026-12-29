//! Provides an EOF-safe sequential iterator over entries in a Norton Guide
//! database file.

use std::io::ErrorKind;
use std::iter::FusedIterator;

use crate::NortonGuide;
use crate::NortonGuideError;
use crate::entry::{Entry, EntryType};

/// An iterator over all `Short` and `Long` entries in a [`NortonGuide`],
/// starting from its first entry and terminating cleanly at EOF or trailing
/// padding bytes.
#[derive(Debug)]
pub struct EntryIterator<'a> {
    /// The guide being iterated over.
    guide: &'a mut NortonGuide,
    /// The byte offset of the next entry to inspect.
    cursor: u64,
    /// Whether iteration has finished (due to EOF, padding, non-progress, or error).
    done: bool,
}

/// Implementations for the `EntryIterator` struct.
impl<'a> EntryIterator<'a> {
    /// Creates a new `EntryIterator` positioned at `cursor`.
    ///
    /// # Arguments
    ///
    /// * `guide` - A mutable reference to the [`NortonGuide`] to iterate over.
    /// * `cursor` - The starting byte offset in the guide file.
    ///
    /// # Returns
    ///
    /// * `Self` - A new `EntryIterator` instance.
    pub(crate) fn new(guide: &'a mut NortonGuide, cursor: u64) -> Self {
        Self {
            guide,
            cursor,
            done: false,
        }
    }

    /// Skips past the entry at `self.cursor` and verifies strict forward
    /// cursor progress.
    ///
    /// # Returns
    ///
    /// * `Result<bool, NortonGuideError>` - Returns `Ok(true)` if the cursor
    ///   advanced strictly forward, `Ok(false)` if it did not advance (guarding
    ///   against corrupt zero-progress entries), or an `Err(NortonGuideError)`
    ///   if seeking or skipping fails.
    fn advance(&mut self) -> Result<bool, NortonGuideError> {
        let start = self.cursor;
        self.guide.goto(start)?;
        self.guide.skip()?;
        let next_pos = self.guide.reader().position()?;
        if next_pos > start {
            self.cursor = next_pos;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

/// Implement the `Iterator` trait for `EntryIterator`, yielding each `Short`
/// and `Long` entry in sequence.
impl Iterator for EntryIterator<'_> {
    type Item = Result<Entry, NortonGuideError>;

    /// Returns the next `Short` or `Long` entry in the guide, or `None` once
    /// the end of the guide's entries is reached.
    ///
    /// Any unexpected `Menu` blocks encountered while walking the guide are
    /// skipped automatically. Trailing padding bytes or EOF stop iteration
    /// cleanly with `None`, while genuine mid-entry I/O or parse errors are
    /// yielded as `Some(Err(...))`.
    fn next(&mut self) -> Option<Self::Item> {
        while !self.done {
            let file_len = self.guide.file_len();
            if self.cursor.checked_add(2).is_none_or(|end| end > file_len) {
                self.done = true;
                return None;
            }

            if let Err(err) = self.guide.goto(self.cursor) {
                self.done = true;
                return Some(Err(err));
            }

            let raw_type = match self.guide.reader().read_encrypted_word() {
                Ok(word) => word,
                Err(err) if err.kind() == ErrorKind::UnexpectedEof => {
                    self.done = true;
                    return None;
                }
                Err(err) => {
                    self.done = true;
                    return Some(Err(err.into()));
                }
            };

            if let Err(err) = self.guide.goto(self.cursor) {
                self.done = true;
                return Some(Err(err));
            }

            match EntryType::try_from(raw_type) {
                // Unrecognized entry type (such as trailing padding bytes at EOF):
                // terminate cleanly.
                Err(_) => {
                    self.done = true;
                    return None;
                }
                Ok(EntryType::Menu) => match self.advance() {
                    Ok(true) => continue,
                    Ok(false) => {
                        self.done = true;
                        return None;
                    }
                    Err(err) => {
                        self.done = true;
                        return Some(Err(err));
                    }
                },
                Ok(EntryType::Short | EntryType::Long) => {
                    let entry = match self.guide.load() {
                        Ok(entry) => entry,
                        Err(err) => {
                            self.done = true;
                            return Some(Err(err));
                        }
                    };
                    match self.advance() {
                        Ok(true) => {}
                        Ok(false) => {
                            self.done = true;
                        }
                        Err(err) => {
                            self.done = true;
                            return Some(Err(err));
                        }
                    }
                    return Some(Ok(entry));
                }
            }
        }

        None
    }
}

/// Implement `FusedIterator` for `EntryIterator`, guaranteeing that once
/// `next()` returns `None` all subsequent calls continue to return `None`.
impl FusedIterator for EntryIterator<'_> {}

// iter.rs ends here
