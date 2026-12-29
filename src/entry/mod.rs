//! Provides types for working with Norton Guide entries, menus, links, and
//! cross-references.

pub mod common;
pub mod link;
pub mod long;
pub mod menu;
pub mod optionals;
pub mod parent;
pub mod seealso;
pub mod short;
pub mod types;

pub use common::Common;
pub use link::Link;
pub use long::Long;
pub use menu::Menu;
pub use parent::EntryParent;
pub use seealso::SeeAlso;
pub use short::Short;
pub use types::EntryType;

use crate::NortonGuideError;
use crate::parser;

/// The `Entry` enum represents a Norton Guide entry, which can be either a short or long entry.
#[derive(Debug, Clone)]
pub enum Entry {
    /// The entry is a short entry.
    Short(Short),
    /// The entry is a long entry.
    Long(Long),
}

/// Implementations for the `Entry` enum.
impl Entry {
    /// Returns a reference to the common header fields shared by short and
    /// long entries.
    ///
    /// # Returns
    ///
    /// * `&Common` - A reference to the entry's [`Common`] metadata.
    pub fn common(&self) -> &Common {
        match self {
            Self::Short(short) => &short.common,
            Self::Long(long) => &long.common,
        }
    }

    /// Returns the byte offset of the entry within the guide file.
    ///
    /// # Returns
    ///
    /// * `u64` - The byte offset of the entry.
    pub fn offset(&self) -> u64 {
        self.common().offset
    }

    /// Returns the [`EntryType`] of the entry.
    ///
    /// # Returns
    ///
    /// * `EntryType` - `EntryType::Short` or `EntryType::Long`.
    pub fn entry_type(&self) -> EntryType {
        self.common().entry_type
    }

    /// Returns `true` if this entry is a short entry.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` for [`Entry::Short`], `false` otherwise.
    pub fn is_short(&self) -> bool {
        matches!(self, Self::Short(_))
    }

    /// Returns `true` if this entry is a long entry.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` for [`Entry::Long`], `false` otherwise.
    pub fn is_long(&self) -> bool {
        matches!(self, Self::Long(_))
    }

    /// Returns the raw lines of text contained in the entry.
    ///
    /// # Returns
    ///
    /// * `&[String]` - A slice of the entry's text lines.
    pub fn lines(&self) -> &[String] {
        match self {
            Self::Short(short) => &short.lines,
            Self::Long(long) => &long.lines,
        }
    }

    /// Returns the optional byte offset of the previous entry in the guide.
    ///
    /// # Returns
    ///
    /// * `Option<u32>` - The previous entry's offset, or `None` if there is
    ///   no previous entry.
    pub fn previous(&self) -> Option<u32> {
        self.common().previous
    }

    /// Returns the optional byte offset of the next entry in the guide.
    ///
    /// # Returns
    ///
    /// * `Option<u32>` - The next entry's offset, or `None` if there is no
    ///   next entry.
    pub fn next(&self) -> Option<u32> {
        self.common().next
    }

    /// Returns a reference to the parent information for the entry.
    ///
    /// # Returns
    ///
    /// * `&EntryParent` - A reference to the entry's [`EntryParent`].
    pub fn parent(&self) -> &EntryParent {
        &self.common().parent
    }

    /// Returns a reference to the optional "see also" section of the entry.
    ///
    /// Short entries never have a "see also" section and always return `None`.
    ///
    /// # Returns
    ///
    /// * `Option<&SeeAlso>` - `Some(&SeeAlso)` for long entries that include
    ///   a "see also" section, or `None` otherwise.
    pub fn see_also(&self) -> Option<&SeeAlso> {
        match self {
            Self::Short(_) => None,
            Self::Long(long) => long.see_also.as_ref(),
        }
    }

    /// Returns all lines of the entry with Norton Guide control codes
    /// stripped, joined by `\n`.
    ///
    /// # Returns
    ///
    /// * `String` - The plain-text representation of the entry.
    pub fn plain_text(&self) -> String {
        self.lines()
            .iter()
            .map(|line| parser::plain_text(line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Returns all raw lines of the entry (including Norton Guide control
    /// codes), joined by `\n`.
    ///
    /// # Returns
    ///
    /// * `String` - The raw source text of the entry.
    pub fn source_text(&self) -> String {
        self.lines().join("\n")
    }
}

impl TryFrom<Entry> for Short {
    type Error = NortonGuideError;

    /// Attempts to convert an `Entry` into a `Short` entry.
    ///
    /// # Arguments
    ///
    /// * `value` - The `Entry` to convert.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Self::Error>` - Returns an `Ok(Short)` if the
    ///   conversion is successful, or an `Err(NortonGuideError)` if the
    ///   entry is not a short entry.
    fn try_from(value: Entry) -> Result<Self, Self::Error> {
        match value {
            Entry::Short(short) => Ok(short),
            _ => Err(NortonGuideError::NotShortError),
        }
    }
}

impl TryFrom<Entry> for Long {
    type Error = NortonGuideError;

    /// Attempts to convert an `Entry` into a `Long` entry.
    ///
    /// # Arguments
    ///
    /// * `value` - The `Entry` to convert.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Self::Error>` - Returns an `Ok(Long)` if the
    ///   conversion is successful, or an `Err(NortonGuideError)` if the
    ///   entry is not a long entry.
    fn try_from(value: Entry) -> Result<Self, Self::Error> {
        match value {
            Entry::Long(long) => Ok(long),
            _ => Err(NortonGuideError::NotLongError),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_short_entry() -> Entry {
        Entry::Short(Short {
            common: Common {
                entry_type: EntryType::Short,
                line_count: 1,
                size: 10,
                has_see_also: false,
                parent: EntryParent {
                    line: Some(0),
                    offset: Some(100),
                    menu: Some(0),
                    prompt: Some(0),
                },
                previous: Some(50),
                next: Some(200),
                offset: 120,
            },
            lines: vec!["Short entry line".to_string()],
            offsets: vec![Some(300)],
        })
    }

    fn sample_long_entry(see_also: Option<SeeAlso>) -> Entry {
        Entry::Long(Long {
            common: Common {
                entry_type: EntryType::Long,
                line_count: 2,
                size: 20,
                has_see_also: see_also.is_some(),
                parent: EntryParent::default(),
                previous: None,
                next: Some(400),
                offset: 300,
            },
            lines: vec!["Line 1".to_string(), "Line 2".to_string()],
            see_also,
        })
    }

    #[test]
    fn test_entry_conversion() {
        let short_entry = sample_short_entry();
        let long_entry = sample_long_entry(None);

        assert!(Short::try_from(short_entry.clone()).is_ok());
        assert!(Long::try_from(long_entry.clone()).is_ok());
        assert!(Long::try_from(short_entry).is_err());
        assert!(Short::try_from(long_entry).is_err());
    }

    #[test]
    fn test_short_entry_accessors() {
        let entry = sample_short_entry();
        assert_eq!(entry.offset(), 120);
        assert_eq!(entry.entry_type(), EntryType::Short);
        assert!(entry.is_short());
        assert!(!entry.is_long());
        assert_eq!(entry.lines(), &["Short entry line"]);
        assert_eq!(entry.previous(), Some(50));
        assert_eq!(entry.next(), Some(200));
        assert!(entry.parent().exists());
        assert_eq!(entry.parent().offset, Some(100));
        assert_eq!(entry.see_also(), None);
        assert_eq!(entry.common().size, 10);
    }

    #[test]
    fn test_long_entry_accessors() {
        let see_also = SeeAlso::from_items(vec![Link::new("Related", Some(900))]);
        let entry = sample_long_entry(Some(see_also.clone()));
        assert_eq!(entry.offset(), 300);
        assert_eq!(entry.entry_type(), EntryType::Long);
        assert!(!entry.is_short());
        assert!(entry.is_long());
        assert_eq!(entry.lines(), &["Line 1", "Line 2"]);
        assert_eq!(entry.previous(), None);
        assert_eq!(entry.next(), Some(400));
        assert!(!entry.parent().exists());
        assert_eq!(entry.see_also(), Some(&see_also));
        assert_eq!(entry.common().size, 20);

        let without_see_also = sample_long_entry(None);
        assert_eq!(without_see_also.see_also(), None);
    }

    #[test]
    fn test_entry_plain_text_and_source_text() {
        let short = Entry::Short(Short {
            common: Common {
                entry_type: EntryType::Short,
                line_count: 2,
                size: 10,
                has_see_also: false,
                parent: EntryParent::default(),
                previous: None,
                next: None,
                offset: 0,
            },
            lines: vec!["^bHeading^b".to_string(), "^a1EValue^^1^n ^cC4".to_string()],
            offsets: vec![None, None],
        });
        assert_eq!(short.source_text(), "^bHeading^b\n^a1EValue^^1^n ^cC4");
        assert_eq!(short.plain_text(), "Heading\nValue^1 ─");

        let long = Entry::Long(Long {
            common: Common {
                entry_type: EntryType::Long,
                line_count: 2,
                size: 20,
                has_see_also: false,
                parent: EntryParent::default(),
                previous: None,
                next: None,
                offset: 0,
            },
            lines: vec![" ^bOL_95AppTitle()".to_string(), "^uSyntax^u".to_string()],
            see_also: None,
        });
        assert_eq!(long.source_text(), " ^bOL_95AppTitle()\n^uSyntax^u");
        assert_eq!(long.plain_text(), " OL_95AppTitle()\nSyntax");
    }
}

// mod.rs ends here
