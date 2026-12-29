//! Provides code for working with optional values in a guide.

/// Turn an index into an optional index.
///
/// # Arguments
///
/// * `value` - The index value to convert.
///
/// # Returns
///
/// * `Option<u16>` - Returns `Some(value)` if the value is not `0xFFFF`,
///   otherwise returns `None`.
#[inline]
pub fn optional_index(value: u16) -> Option<u16> {
    (value != 0xFFFF).then_some(value)
}

/// Turn an offset into an optional offset.
///
/// # Arguments
///
/// * `value` - The offset value to convert.
///
/// # Returns
///
/// * `Option<u32>` - Returns `Some(value)` if the value is not `0` or
///   `0xFFFFFFFF`, otherwise returns `None`.
#[inline]
pub fn optional_offset(value: u32) -> Option<u32> {
    match value {
        0 | 0xFFFFFFFF => None,
        _ => Some(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::zero(0, Some(0))]
    #[case::regular(42, Some(42))]
    #[case::max_valid(0xFFFE, Some(0xFFFE))]
    #[case::sentinel(0xFFFF, None)]
    fn test_optional_index(#[case] value: u16, #[case] expected: Option<u16>) {
        assert_eq!(optional_index(value), expected);
    }

    #[rstest]
    #[case::zero_sentinel(0, None)]
    #[case::max_sentinel(0xFFFFFFFF, None)]
    #[case::min_valid(1, Some(1))]
    #[case::regular(525, Some(525))]
    #[case::max_valid(0xFFFFFFFE, Some(0xFFFFFFFE))]
    fn test_optional_offset(#[case] value: u32, #[case] expected: Option<u32>) {
        assert_eq!(optional_offset(value), expected);
    }
}

// optionals.rs ends here
