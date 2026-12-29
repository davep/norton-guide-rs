//! Provides code for working with a Norton Guide's short entries.

use crate::NortonGuideError;
use crate::entry::common::MAX_LINE_LENGTH;
use crate::entry::optionals::optional_offset;
use crate::entry::{Common, EntryType};
use crate::reader::Reader;
use crate::rle::expand_rle;

/// The `Short` struct represents a short entry in a Norton Guide database file.
#[derive(Debug, Clone)]
pub struct Short {
    /// The common entry structure for a Norton Guide short entry.
    pub common: Common,
    /// The optional target offsets for each line in the short entry.
    pub offsets: Vec<Option<u32>>,
    /// The lines of text in the short entry.
    pub lines: Vec<String>,
}

/// Implementations for the `Short` struct.
impl Short {
    /// Creates and populates a new `Short` instance.
    ///
    /// # Arguments
    ///
    /// * `common` - The common entry structure for the short entry.
    /// * `reader` - A mutable reference to a `Reader` that reads from the
    ///   Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, NortonGuideError>` - Returns an `Ok(Short)` if
    ///   successful, or an `Err(NortonGuideError)` if reading fails or if
    ///   `common.entry_type` is not `EntryType::Short`.
    pub fn new(common: Common, reader: &mut Reader) -> Result<Self, NortonGuideError> {
        if common.entry_type != EntryType::Short {
            return Err(NortonGuideError::BadEntryTypeError {
                expected: EntryType::Short as u16,
                found: common.entry_type as u16,
            });
        }
        let mut offsets = Vec::with_capacity(common.line_count as usize);
        for _ in 0..common.line_count {
            reader.skip(2)?; // Skip a word -- I don't know what this is.
            offsets.push(optional_offset(reader.read_encrypted_long()?));
        }
        let mut lines = Vec::with_capacity(common.line_count as usize);
        for _ in 0..common.line_count {
            lines.push(reader.read_encrypted_stringz(MAX_LINE_LENGTH, expand_rle)?);
        }
        Ok(Self {
            common,
            offsets,
            lines,
        })
    }

    /// Returns an iterator pairing each line of text in the short entry with
    /// its optional target entry offset.
    ///
    /// # Returns
    ///
    /// * `impl Iterator<Item = (&str, Option<u32>)>` - An iterator yielding
    ///   `(line, offset)` pairs for each line in the short entry.
    pub fn links(&self) -> impl Iterator<Item = (&str, Option<u32>)> {
        self.lines
            .iter()
            .map(String::as_str)
            .zip(self.offsets.iter().copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::parent::EntryParent;

    #[test]
    fn test_short_links() {
        let short = Short {
            common: Common {
                offset: 525,
                entry_type: EntryType::Short,
                size: 20,
                line_count: 2,
                has_see_also: false,
                parent: EntryParent::default(),
                previous: None,
                next: None,
            },
            offsets: vec![Some(1024), None],
            lines: vec!["First".to_string(), "Second".to_string()],
        };

        let links: Vec<_> = short.links().collect();
        assert_eq!(links, vec![("First", Some(1024)), ("Second", None)]);
    }
}

// short.rs ends here
