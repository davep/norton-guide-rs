//! Provides code for working with menu entries in a Norton Guide database.

use crate::NortonGuideError;
use crate::entry::EntryType;
use crate::entry::link::Link;
use crate::entry::optionals::optional_offset;
use crate::reader::Reader;
use crate::rle::clean_rle;

/// The `Menu` struct represents a menu entry in a Norton Guide database
/// file. It contains the title of the menu and its paired prompt/offset
/// items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// The title of the menu.
    title: String,
    /// The prompt items in the menu.
    items: Vec<Link>,
}

/// The maximum length of a prompt in menus, in bytes.
pub const MAX_PROMPT_LENGTH: usize = 128;

/// Implementations for the `Menu` struct.
impl Menu {
    /// Creates and populates a new `Menu` instance.
    ///
    /// # Arguments
    ///
    /// * `guide` - A mutable reference to a `Reader` that reads from the
    ///   Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, NortonGuideError>` - Returns an `Ok(Menu)` if
    ///   successful, or an `Err(NortonGuideError)` if reading fails or if
    ///   the entry type is not `EntryType::Menu`.
    pub fn new(guide: &mut Reader) -> Result<Self, NortonGuideError> {
        let entry_type = guide.read_encrypted_word()?;
        if entry_type != (EntryType::Menu as u16) {
            return Err(NortonGuideError::BadEntryTypeError {
                expected: EntryType::Menu as u16,
                found: entry_type,
            });
        };
        // Skip the byte size of the menu.
        guide.skip(2)?;
        // I can't for the life of me remember why I subtracted 1 from the
        // count, but it seems to be necessary for the menu to work
        // properly.
        let count = guide.read_encrypted_word()?.saturating_sub(1);
        // Skip 20 bytes; I'm not sure what's held in here.
        guide.skip(20)?;
        let mut offsets = Vec::with_capacity(count as usize);
        for _ in 0..count {
            offsets.push(optional_offset(guide.read_encrypted_long()?));
        }
        // Skip a number of values I don't know the purpose of, but I've
        // never needed. It seems to be two sets of long integer arrays.
        guide.skip((i64::from(count) + 1) * 8)?;
        let title = guide.read_encrypted_stringz(MAX_PROMPT_LENGTH, clean_rle)?;
        let mut prompts = Vec::with_capacity(count as usize);
        for _ in 0..count {
            prompts.push(guide.read_encrypted_stringz(MAX_PROMPT_LENGTH, clean_rle)?);
        }
        guide.skip(1)?; // Skip the final reserved byte.
        let items = prompts
            .into_iter()
            .zip(offsets)
            .map(|(text, offset)| Link::new(text, offset))
            .collect();
        Ok(Self { title, items })
    }

    /// Returns the title of the menu.
    ///
    /// # Returns
    ///
    /// * `&str` - The title of the menu.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the menu's prompt items as a slice of [`Link`] values.
    ///
    /// # Returns
    ///
    /// * `&[Link]` - A slice containing each prompt paired with its optional
    ///   target offset.
    pub fn items(&self) -> &[Link] {
        &self.items
    }

    /// Returns the number of prompt items in the menu.
    ///
    /// # Returns
    ///
    /// * `usize` - The number of items in the menu.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether the menu contains no prompt items.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the menu has no items, `false` otherwise.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the number of prompts in the menu.
    ///
    /// # Returns
    ///
    /// * `u16` - The number of prompts in the menu.
    pub fn prompt_count(&self) -> u16 {
        self.items.len() as u16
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

    /// Returns the target offset of the prompt at the specified index, if it
    /// exists and is not a sentinel value.
    ///
    /// # Arguments
    ///
    /// * `index` - The zero-based index of the prompt whose offset to retrieve.
    ///
    /// # Returns
    ///
    /// * `Option<u32>` - Returns `Some(u32)` if the prompt exists and has a
    ///   valid target offset, otherwise `None`.
    pub fn offset(&self, index: usize) -> Option<u32> {
        self.items.get(index).and_then(|item| item.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_menu_empty() {
        let menu = Menu {
            title: "Empty".to_string(),
            items: Vec::new(),
        };
        assert_eq!(menu.title(), "Empty");
        assert!(menu.is_empty());
        assert_eq!(menu.len(), 0);
        assert_eq!(menu.prompt_count(), 0);
        assert!(menu.items().is_empty());
        assert_eq!(menu.prompt(0), None);
        assert_eq!(menu.offset(0), None);
    }

    #[test]
    fn test_menu_items() {
        let menu = Menu {
            title: "Guide".to_string(),
            items: vec![Link::new("Intro", Some(525)), Link::new("Separator", None)],
        };
        assert_eq!(menu.title(), "Guide");
        assert!(!menu.is_empty());
        assert_eq!(menu.len(), 2);
        assert_eq!(menu.prompt_count(), 2);
        assert_eq!(
            menu.items(),
            &[Link::new("Intro", Some(525)), Link::new("Separator", None)]
        );
        assert_eq!(menu.prompt(0), Some("Intro"));
        assert_eq!(menu.offset(0), Some(525));
        assert_eq!(menu.prompt(1), Some("Separator"));
        assert_eq!(menu.offset(1), None);
        assert_eq!(menu.prompt(2), None);
        assert_eq!(menu.offset(2), None);
    }
}

// menu.rs ends here
