//! Provides the `Link` struct for pairing prompt or line text with an
//! optional target entry offset in a Norton Guide database.

/// A text prompt or line paired with its optional target entry offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The display text of the prompt or line.
    pub text: String,
    /// The optional target entry offset in the Norton Guide database file.
    pub offset: Option<u32>,
}

/// Implementations for the `Link` struct.
impl Link {
    /// Creates a new `Link` instance from the given text and optional offset.
    ///
    /// # Arguments
    ///
    /// * `text` - The display text for the link.
    /// * `offset` - The optional target entry offset.
    ///
    /// # Returns
    ///
    /// * `Self` - A new `Link` instance.
    pub fn new(text: impl Into<String>, offset: Option<u32>) -> Self {
        Self {
            text: text.into(),
            offset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::with_offset("Functions", Some(525))]
    #[case::without_offset("No Target", None)]
    fn test_link_new(#[case] text: &str, #[case] offset: Option<u32>) {
        let link = Link::new(text, offset);
        assert_eq!(link.text, text);
        assert_eq!(link.offset, offset);
    }
}

// link.rs ends here
