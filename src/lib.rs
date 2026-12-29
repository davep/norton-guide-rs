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
