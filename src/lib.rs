//! A Rust library for reading MS-DOS Norton Guide and Expert Help database
//! files.
//!
//! Norton Guide was a popular hypertext help and documentation system under
//! MS-DOS in the late 1980s and 1990s. Guide databases contain a fixed-size
//! header, menu definitions, short (index/table-of-contents) entries, and long
//! (full-text) entries with optional "see also" cross-references, stored using
//! XOR obfuscation, run-length encoded spaces, CP437 DOS text, and inline
//! formatting control codes.
//!
//! # Key Types & Modules
//!
//! - [`Header`] and [`NortonGuide::is_guide`] — Lightweight 378-byte header
//!   inspection ([`Header::open`]) and file detection without loading menus or
//!   keeping a file handle open.
//! - [`NortonGuide`] — Open a guide, inspect its [`entry::Menu`]s
//!   ([`NortonGuide::menus`]), jump directly to entries by byte offset
//!   ([`NortonGuide::load_first`], [`NortonGuide::load_at`],
//!   [`NortonGuide::goto`]), or walk every entry in order via
//!   [`NortonGuide::entries`] ([`iter::EntryIterator`]).
//! - [`entry`] — Structured representations for [`entry::Entry`]
//!   ([`entry::Short`] and [`entry::Long`]), [`entry::Menu`],
//!   [`entry::SeeAlso`], and paired [`entry::Link`] items.
//! - [`parser`] — Parse inline Norton Guide formatting control codes
//!   (`^aXX`, `^b`, `^cXX`, `^n`, `^r`, `^u`, `^^`) into [`parser::ParseEvent`]
//!   streams with structured [`parser::ColourAttribute`] values, or strip them
//!   to plain UTF-8 text via [`parser::plain_text`].
//! - [`NortonGuideError`] — Error type returned across all fallible operations.
//!
//! # Examples
//!
//! ## Inspecting a guide header
//!
//! ```no_run
//! use norton_guide::{Header, NortonGuideError};
//!
//! fn main() -> Result<(), NortonGuideError> {
//!     let header = Header::open("example.ng")?;
//!     println!("Title: {}", header.title());
//!     println!("Created with: {}", header.made_with());
//!     println!("{}", header.credits_text());
//!     Ok(())
//! }
//! ```
//!
//! ## Reading menus and iterating entries
//!
//! ```no_run
//! use norton_guide::{NortonGuide, NortonGuideError};
//!
//! fn main() -> Result<(), NortonGuideError> {
//!     let mut guide = NortonGuide::open("example.ng")?;
//!
//!     for menu in guide.menus() {
//!         println!("Menu: {}", menu.title());
//!         for item in menu.items() {
//!             println!("  {} -> {:?}", item.text, item.offset);
//!         }
//!     }
//!
//!     for entry in guide.entries()? {
//!         let entry = entry?;
//!         println!("Entry @ {} ({} lines)", entry.offset(), entry.lines().len());
//!         println!("{}", entry.plain_text());
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Parsing inline control codes and stripping to plain text
//!
//! ```
//! use norton_guide::parser::{ColourAttribute, ParseEvent, Parser, plain_text};
//!
//! let raw = "^a1E^bHello^b^n ^cC4 ^^";
//! assert_eq!(plain_text(raw), "Hello ─ ^");
//!
//! let events: Vec<_> = Parser::new(raw).collect();
//! assert_eq!(events[0], ParseEvent::Colour(ColourAttribute(0x1E)));
//! if let ParseEvent::Colour(attr) = events[0] {
//!     assert_eq!(attr.foreground(), 0x0E);
//!     assert_eq!(attr.background(), 0x01);
//! }
//! ```

pub mod dosify;
pub mod entry;
pub mod errors;
pub mod guide;
pub mod header;
pub mod iter;
pub mod magic;
pub mod parser;
pub mod reader;
pub mod rle;

pub use errors::NortonGuideError;
pub use guide::NortonGuide;
pub use header::Header;

// lib.rs ends here
