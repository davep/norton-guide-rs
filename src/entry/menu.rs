//! Provides code for working with menu entries in a Norton Guide database.

use crate::NortonGuideError;
use crate::entry::EntryType;
use crate::entry::optionals::optional_offset;
use crate::reader::Reader;
use crate::rle::clean_rle;

/// The `Menu` struct represents a menu entry in a Norton Guide database
/// file. It contains information about the number of prompts, their
/// offsets, the title of the menu, and the prompts themselves.
#[derive(Debug, Clone)]
pub struct Menu {
    /// The number of prompts in the menu.
    count: u16,
    /// The optional target offsets of the prompts in the menu.
    offsets: Vec<Option<u32>>,
    /// The title of the menu.
    title: String,
    /// The prompts in the menu.
    prompts: Vec<String>,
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
        Ok(Self {
            count,
            offsets,
            title,
            prompts,
        })
    }

    /// Returns the number of prompts in the menu.
    ///
    /// # Returns
    ///
    /// * `u16` - The number of prompts in the menu.
    pub fn prompt_count(&self) -> u16 {
        self.count
    }

    /// Returns the title of the menu.
    ///
    /// # Returns
    ///
    /// * `&str` - The title of the menu.
    pub fn title(&self) -> &str {
        &self.title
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
        self.prompts.get(index).map(|s| s.as_str())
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
        self.offsets.get(index).copied().flatten()
    }
}

// menu.rs ends here
