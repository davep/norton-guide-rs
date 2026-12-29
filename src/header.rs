//! Code for reading the header of a Norton Guide database file.
//!
//! This module defines the `Header` struct, which represents the header
//! data of a Norton Guide database file. It provides methods to read and
//! access the header information from a binary file without loading menus
//! or keeping the file handle open.

use std::io;
use std::path::Path;

use crate::errors::NortonGuideError;
use crate::magic::GuideMaker;
use crate::reader::Reader;

/// The header data of a Norton Guide database file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// The magic number that identifies the file as a Norton Guide database.
    magic: u16,
    /// The number of menus in the Norton Guide database file.
    menu_count: u16,
    /// The title of the Norton Guide database file.
    title: String,
    /// The credits associated with the Norton Guide database file.
    credits: [String; 5],
}

/// The length of the title field in the header, in bytes.
const TITLE_LENGTH: usize = 40;
/// The length of the credit field in the header, in bytes.
const CREDIT_LENGTH: usize = 66;
/// The number of credit fields in the header.
const CREDITS_COUNT: usize = 5;

/// Implementations for the `Header` struct.
impl Header {
    /// Creates a new guide `Header` instance by reading from an open [`Reader`].
    ///
    /// # Arguments
    ///
    /// * `reader` - A mutable reference to a `Reader` that reads from the
    ///   Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `io::Result<Self>` - Returns an `Ok(Header)` if successful, or
    ///   an `Err(io::Error)` if reading fails.
    pub fn new(reader: &mut Reader) -> io::Result<Self> {
        let magic = reader.read_word()?;
        // Skip unknown 4 bytes.
        reader.skip(4)?;
        let menu_count = reader.read_word()?;
        let title = reader.read_string(TITLE_LENGTH)?;
        let mut credits: [String; CREDITS_COUNT] = Default::default();
        for credit in &mut credits {
            *credit = reader.read_string(CREDIT_LENGTH)?;
        }
        Ok(Self {
            magic,
            menu_count,
            title,
            credits,
        })
    }

    /// Opens the file at `path`, reads and validates its 378-byte Norton Guide
    /// header, and immediately closes the file handle without loading menus.
    ///
    /// # Arguments
    ///
    /// * `path` - A path to the Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, NortonGuideError>` - Returns an `Ok(Header)` if the
    ///   file is a valid Norton Guide, `Err(NortonGuideError::BadMagicError)`
    ///   if the magic number is unrecognized, or `Err(NortonGuideError::Io)`
    ///   if opening or reading the file fails.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, NortonGuideError> {
        let mut reader = Reader::new(path.as_ref())?;
        let header = Self::new(&mut reader)?;
        if !header.is_valid() {
            return Err(NortonGuideError::BadMagicError {
                found: header.magic,
            });
        }
        Ok(header)
    }

    /// Returns the raw 16-bit magic number of the Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `u16` - The magic number read from the file.
    pub fn magic(&self) -> u16 {
        self.magic
    }

    /// Returns the [`GuideMaker`] corresponding to the header's magic number.
    ///
    /// # Returns
    ///
    /// * `GuideMaker` - The tool that created the guide, or
    ///   [`GuideMaker::Unknown`] if unrecognized.
    pub fn guide_maker(&self) -> GuideMaker {
        GuideMaker::from_magic(self.magic)
    }

    /// Returns whether the header contains a recognized Norton Guide magic
    /// number.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the magic number is valid, `false` otherwise.
    pub fn is_valid(&self) -> bool {
        self.guide_maker().is_valid()
    }

    /// Returns the magic number as a two-character string (`"NG"`, `"EH"`, or
    /// `"??"`).
    ///
    /// # Returns
    ///
    /// * `String` - The magic number converted to a string.
    pub fn magic_string(&self) -> String {
        self.guide_maker().to_magic_string()
    }

    /// Returns the name of the software that created the Norton Guide file.
    ///
    /// # Returns
    ///
    /// * `&'static str` - The name of the authoring tool.
    pub fn made_with(&self) -> &'static str {
        self.guide_maker().made_with()
    }

    /// Returns the number of menus in the Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `u16` - The number of menus read from the file.
    pub fn menu_count(&self) -> u16 {
        self.menu_count
    }

    /// Returns the title of the Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `&str` - A reference to the title string read from the file.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the credits associated with the Norton Guide database file.
    ///
    /// # Returns
    ///
    /// * `&[String; 5]` - A reference to the array of credit strings read from
    ///   the file.
    pub fn credits(&self) -> &[String; 5] {
        &self.credits
    }

    /// Returns the five credit lines joined by newline (`\n`) characters.
    ///
    /// # Returns
    ///
    /// * `String` - All credit lines concatenated with `\n`.
    pub fn credits_text(&self) -> String {
        self.credits.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn sample_header(magic: u16) -> Header {
        Header {
            magic,
            menu_count: 2,
            title: "Sample Guide".to_string(),
            credits: [
                "Line 1".to_string(),
                "Line 2".to_string(),
                "".to_string(),
                "Line 4".to_string(),
                "Line 5".to_string(),
            ],
        }
    }

    #[rstest]
    #[case::norton_guide(
        u16::from_le_bytes(*b"NG"),
        GuideMaker::NortonGuide,
        true,
        "NG",
        "Norton Guide"
    )]
    #[case::expert_help(
        u16::from_le_bytes(*b"EH"),
        GuideMaker::ExpertHelp,
        true,
        "EH",
        "Expert Help"
    )]
    #[case::unknown(0x1234, GuideMaker::Unknown, false, "??", "Unknown")]
    fn test_header_magic_helpers(
        #[case] magic: u16,
        #[case] expected_maker: GuideMaker,
        #[case] expected_valid: bool,
        #[case] expected_magic_string: &str,
        #[case] expected_made_with: &str,
    ) {
        let header = sample_header(magic);
        assert_eq!(header.magic(), magic);
        assert_eq!(header.guide_maker(), expected_maker);
        assert_eq!(header.is_valid(), expected_valid);
        assert_eq!(header.magic_string(), expected_magic_string);
        assert_eq!(header.made_with(), expected_made_with);
    }

    #[test]
    fn test_header_metadata_accessors() {
        let header = sample_header(u16::from_le_bytes(*b"NG"));
        assert_eq!(header.menu_count(), 2);
        assert_eq!(header.title(), "Sample Guide");
        assert_eq!(
            header.credits(),
            &["Line 1", "Line 2", "", "Line 4", "Line 5"]
        );
        assert_eq!(header.credits_text(), "Line 1\nLine 2\n\nLine 4\nLine 5");
    }
}

// header.rs ends here
