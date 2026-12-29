//! This module defines the `NortonGuide` struct, which represents a Norton
//! Guide database file.

use std::path::{Path, PathBuf};

use crate::entry::types::EntryType;
use crate::entry::{Common, Entry, Long, Menu, Short};
use crate::errors::NortonGuideError;
use crate::header::Header;
use crate::iter::EntryIterator;
use crate::magic::GuideMaker;
use crate::reader::Reader;

/// The `NortonGuide` struct represents a Norton Guide database file.
#[derive(Debug)]
pub struct NortonGuide {
    /// The header of the Norton Guide database file.
    header: Header,
    /// The list of menus in the Norton Guide database file.
    menus: Vec<Menu>,
    /// The path to the Norton Guide database file.
    path: PathBuf,
    /// The file reader for the Norton Guide database file.
    reader: Reader,
    /// The byte offset of the first entry in the Norton Guide database file.
    first_entry_offset: u64,
    /// The total length of the Norton Guide database file in bytes.
    file_len: u64,
}

/// Implementations for the `NortonGuide` struct.
impl NortonGuide {
    /// Opens a Norton Guide database file at the specified path, reads and
    /// validates its header, and loads its menus.
    ///
    /// # Arguments
    ///
    /// * `path` - A path to the Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, NortonGuideError>` - Returns an `Ok(NortonGuide)` if
    ///   successful, or an `Err(NortonGuideError)` if opening the file fails,
    ///   the magic number is invalid, or reading the header or menus fails.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, NortonGuideError> {
        let path = path.as_ref().to_path_buf();
        let mut reader = Reader::new(&path)?;
        let header = Header::new(&mut reader)?;
        if !header.is_valid() {
            return Err(NortonGuideError::BadMagicError {
                found: header.magic(),
            });
        }
        let mut menus = Vec::with_capacity(header.menu_count() as usize);
        for _ in 0..header.menu_count() {
            menus.push(Menu::new(&mut reader)?);
        }
        let first_entry_offset = reader.position()?;
        let file_len = reader.len()?;
        Ok(Self {
            header,
            menus,
            path,
            reader,
            first_entry_offset,
            file_len,
        })
    }

    /// Checks whether the file at `path` is a valid Norton Guide database by
    /// reading and validating only its header.
    ///
    /// # Arguments
    ///
    /// * `path` - A path to the candidate file.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the file exists, can be read, and has a valid
    ///   Norton Guide magic number; `false` otherwise.
    pub fn is_guide(path: impl AsRef<Path>) -> bool {
        Header::open(path).is_ok()
    }

    /// Returns a reference to the parsed [`Header`] of the Norton Guide file.
    ///
    /// # Returns
    ///
    /// * `&Header` - A reference to the guide's header metadata.
    pub fn header(&self) -> &Header {
        &self.header
    }

    /// Returns the path of the Norton Guide file.
    ///
    /// # Returns
    /// * `&Path` - A reference to the path of the Norton Guide file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the magic number of the Norton Guide file as a `GuideMaker`.
    pub fn magic(&self) -> GuideMaker {
        self.header.guide_maker()
    }

    /// Returns whether the Norton Guide file is valid based on its magic number.
    pub fn is_valid(&self) -> bool {
        self.header.is_valid()
    }

    /// Returns the magic number as a string.
    ///
    /// # Returns
    /// * `String` - The magic number converted to a string.
    pub fn magic_string(&self) -> String {
        self.header.magic_string()
    }

    /// Returns the name of the software that created the Norton Guide file.
    ///
    /// # Returns
    /// * `&'static str` - The name of the software that created the Norton Guide file.
    pub fn made_with(&self) -> &'static str {
        self.header.made_with()
    }

    /// Returns the number of menus in the Norton Guide database file.
    ///
    /// # Returns
    /// * `u16` - The number of menus read from the file.
    pub fn menu_count(&self) -> u16 {
        self.header.menu_count()
    }

    /// Returns all menus in the Norton Guide database file as a slice.
    ///
    /// # Returns
    ///
    /// * `&[Menu]` - A slice containing every [`Menu`] in the guide.
    pub fn menus(&self) -> &[Menu] {
        &self.menus
    }

    /// Returns a reference to the `Menu` at the specified index.
    pub fn menu(&self, index: usize) -> Option<&Menu> {
        self.menus.get(index)
    }

    /// Returns the title of the Norton Guide database file.
    ///
    /// # Returns
    /// * `&str` - A reference to the title string read from the file.
    pub fn title(&self) -> &str {
        self.header.title()
    }

    /// Returns the credits associated with the Norton Guide database file.
    ///
    /// # Returns
    /// * `&[String; 5]` - A reference to the array of credit strings read from the file.
    pub fn credits(&self) -> &[String; 5] {
        self.header.credits()
    }

    /// Returns the byte offset of the first entry in the guide (immediately
    /// following the header and menus).
    ///
    /// # Returns
    ///
    /// * `u64` - The byte offset of the first entry.
    pub fn first_entry_offset(&self) -> u64 {
        self.first_entry_offset
    }

    /// Returns the total length of the Norton Guide database file in bytes.
    ///
    /// # Returns
    ///
    /// * `u64` - The total length of the file in bytes.
    pub fn file_len(&self) -> u64 {
        self.file_len
    }

    /// Returns a mutable reference to the `Reader` instance for the Norton
    /// Guide database file.
    ///
    /// # Returns
    /// * `&mut Reader` - A mutable reference to the `Reader` instance.
    pub fn reader(&mut self) -> &mut Reader {
        &mut self.reader
    }

    /// Seeks the internal cursor to the specified byte `offset`, validating
    /// that it lies within the bounds of the guide file.
    ///
    /// # Arguments
    ///
    /// * `offset` - The byte offset to seek to.
    ///
    /// # Returns
    ///
    /// * `Result<&mut Self, NortonGuideError>` - Returns `Ok(&mut Self)` if
    ///   seeking succeeds, or `Err(NortonGuideError::OffsetOutOfBounds)` if
    ///   `offset` exceeds `file_len`.
    pub fn goto(&mut self, offset: u64) -> Result<&mut Self, NortonGuideError> {
        if offset > self.file_len {
            return Err(NortonGuideError::OffsetOutOfBounds {
                offset,
                file_len: self.file_len,
            });
        }
        self.reader.goto(offset)?;
        Ok(self)
    }

    /// Seeks the internal cursor back to the first entry in the guide.
    ///
    /// # Returns
    ///
    /// * `Result<&mut Self, NortonGuideError>` - Returns `Ok(&mut Self)` if
    ///   seeking succeeds, or an `Err(NortonGuideError)` if seeking fails.
    pub fn goto_first(&mut self) -> Result<&mut Self, NortonGuideError> {
        self.goto(self.first_entry_offset)
    }

    /// Loads the entry at the current cursor position in the Norton Guide
    /// database file, restoring the cursor position afterwards.
    ///
    /// # Returns
    /// * `Result<Entry, NortonGuideError>` - Returns an `Ok(Entry)`
    ///   if successful, or an `Err(NortonGuideError)` if the cursor is out of
    ///   bounds, reading the entry fails, or the entry type is unexpected.
    pub fn load(&mut self) -> Result<Entry, NortonGuideError> {
        let position = self.reader.position()?;
        if position
            .checked_add(2)
            .is_none_or(|end| end > self.file_len)
        {
            return Err(NortonGuideError::OffsetOutOfBounds {
                offset: position,
                file_len: self.file_len,
            });
        }
        let common = Common::new(self.reader())?;
        let result = match common.entry_type {
            EntryType::Short => Ok(Entry::Short(Short::new(common, self.reader())?)),
            EntryType::Long => Ok(Entry::Long(Long::new(common, self.reader())?)),
            _ => Err(NortonGuideError::UnexpectedEntryTypeError {
                found: common.entry_type as u16,
            }),
        };
        self.reader.goto(position)?;
        result
    }

    /// Loads the entry at the specified byte `offset`, leaving the internal
    /// cursor positioned at `offset`.
    ///
    /// # Arguments
    ///
    /// * `offset` - The byte offset of the entry to load.
    ///
    /// # Returns
    ///
    /// * `Result<Entry, NortonGuideError>` - Returns an `Ok(Entry)` if
    ///   successful, or an `Err(NortonGuideError)` if `offset` is out of
    ///   bounds or reading the entry fails.
    pub fn load_at(&mut self, offset: u64) -> Result<Entry, NortonGuideError> {
        self.goto(offset)?.load()
    }

    /// Loads the first entry in the guide, leaving the internal cursor
    /// positioned at `first_entry_offset`.
    ///
    /// # Returns
    ///
    /// * `Result<Entry, NortonGuideError>` - Returns an `Ok(Entry)` if
    ///   successful, or an `Err(NortonGuideError)` if reading the entry fails.
    pub fn load_first(&mut self) -> Result<Entry, NortonGuideError> {
        self.load_at(self.first_entry_offset)
    }

    /// Skips the next entry in the Norton Guide database file.
    ///
    /// # Returns
    /// * `Result<&mut Self, NortonGuideError>` - Returns an `Ok(&mut Self)`
    ///   if successful, or an `Err(NortonGuideError)` if reading the entry
    ///   type fails or if the entry type is unexpected.
    pub fn skip(&mut self) -> Result<&mut Self, NortonGuideError> {
        let entry_type = self.reader.read_encrypted_word()?;
        if EntryType::try_from(entry_type).is_err() {
            return Err(NortonGuideError::UnexpectedEntryTypeError { found: entry_type });
        }
        let entry_size = self.reader.read_encrypted_word()? as i64;
        self.reader.skip(entry_size + 22)?;
        Ok(self)
    }

    /// Returns an iterator over all `Short` and `Long` entries in the guide,
    /// starting from `first_entry_offset`.
    ///
    /// # Returns
    ///
    /// * `Result<EntryIterator<'_>, NortonGuideError>` - Returns an
    ///   `Ok(EntryIterator)` positioned at the first entry if seeking
    ///   succeeds, or an `Err(NortonGuideError)` if seeking fails.
    pub fn entries(&mut self) -> Result<EntryIterator<'_>, NortonGuideError> {
        self.goto_first()?;
        let cursor = self.first_entry_offset;
        Ok(EntryIterator::new(self, cursor))
    }
}

// guide.rs ends here
