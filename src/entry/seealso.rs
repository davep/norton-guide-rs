//! Provides code for working with a Norton Guide's "see also" entries.

use crate::NortonGuideError;
use crate::entry::link::Link;
use crate::entry::menu::MAX_PROMPT_LENGTH;
use crate::entry::optionals::optional_offset;
use crate::reader::Reader;
use crate::rle::clean_rle;

/// The maximum number of "see also" entries permitted by the Expert Help
/// Compiler specification.
pub const MAX_SEE_ALSO: u16 = 20;

/// The `SeeAlso` struct represents a "see also" section in a Norton Guide
/// database file. It contains paired prompt/offset items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeeAlso {
    /// The "see also" items paired with their optional target offsets.
    items: Vec<Link>,
}

/// Implementations for the `SeeAlso` struct.
impl SeeAlso {
    /// Creates and populates a new `SeeAlso` instance.
    ///
    /// # Arguments
    ///
    /// * `reader` - A mutable reference to a `Reader` that reads from the
    ///   Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, NortonGuideError>` - Returns an `Ok(SeeAlso)` if
    ///   successful, or an `Err(NortonGuideError)` if reading fails.
    pub fn new(reader: &mut Reader) -> Result<Self, NortonGuideError> {
        let count = reader.read_encrypted_word()?.min(MAX_SEE_ALSO);
        let mut offsets = Vec::with_capacity(count as usize);
        for _ in 0..count {
            offsets.push(optional_offset(reader.read_encrypted_long()?));
        }
        let mut prompts = Vec::with_capacity(count as usize);
        for _ in 0..count {
            prompts.push(reader.read_encrypted_stringz(MAX_PROMPT_LENGTH, clean_rle)?);
        }
        let items = prompts
            .into_iter()
            .zip(offsets)
            .map(|(text, offset)| Link::new(text, offset))
            .collect();
        Ok(Self { items })
    }

    /// Creates a `SeeAlso` instance directly from pre-built link items.
    #[cfg(test)]
    pub(crate) fn from_items(items: Vec<Link>) -> Self {
        Self { items }
    }

    /// Returns the "see also" items as a slice of [`Link`] values.
    ///
    /// # Returns
    ///
    /// * `&[Link]` - A slice containing each prompt paired with its optional
    ///   target offset.
    pub fn items(&self) -> &[Link] {
        &self.items
    }

    /// Returns the number of "see also" items.
    ///
    /// # Returns
    ///
    /// * `usize` - The number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether there are no "see also" items.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if there are no items, `false` otherwise.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the prompt at the specified index, if it exists.
    ///
    /// # Arguments
    ///
    /// * `index` - The zero-based index of the prompt to retrieve.
    ///
    /// # Returns
    ///
    /// * `Option<&str>` - Returns `Some(&str)` if a prompt exists at `index`,
    ///   otherwise `None`.
    pub fn prompt(&self, index: usize) -> Option<&str> {
        self.items.get(index).map(|item| item.text.as_str())
    }

    /// Returns the target offset of the item at the specified index, if it
    /// exists and is not a sentinel value.
    ///
    /// # Arguments
    ///
    /// * `index` - The zero-based index of the item whose offset to retrieve.
    ///
    /// # Returns
    ///
    /// * `Option<u32>` - Returns `Some(u32)` if the item exists and has a
    ///   valid target offset, otherwise `None`.
    pub fn offset(&self, index: usize) -> Option<u32> {
        self.items.get(index).and_then(|item| item.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_see_also_empty() {
        let see_also = SeeAlso { items: Vec::new() };
        assert!(see_also.is_empty());
        assert_eq!(see_also.len(), 0);
        assert!(see_also.items().is_empty());
        assert_eq!(see_also.prompt(0), None);
        assert_eq!(see_also.offset(0), None);
    }

    #[test]
    fn test_see_also_items() {
        let see_also = SeeAlso {
            items: vec![
                Link::new("OL_Yield()", Some(1024)),
                Link::new("Missing", None),
            ],
        };
        assert!(!see_also.is_empty());
        assert_eq!(see_also.len(), 2);
        assert_eq!(
            see_also.items(),
            &[
                Link::new("OL_Yield()", Some(1024)),
                Link::new("Missing", None),
            ]
        );
        assert_eq!(see_also.prompt(0), Some("OL_Yield()"));
        assert_eq!(see_also.offset(0), Some(1024));
        assert_eq!(see_also.prompt(1), Some("Missing"));
        assert_eq!(see_also.offset(1), None);
        assert_eq!(see_also.prompt(2), None);
        assert_eq!(see_also.offset(2), None);
    }
}

// seealso.rs ends here
