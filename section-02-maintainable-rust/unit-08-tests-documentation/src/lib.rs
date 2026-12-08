/// The search pattern was empty.
#[derive(Debug, PartialEq, Eq)]
pub struct EmptyPattern;

/// Counts lines containing `needle` as a case-sensitive substring.
///
/// A line contributes at most one match, even if it contains `needle` more
/// than once. Empty text contains zero matching lines.
///
/// # Errors
///
/// Returns [`EmptyPattern`] if `needle` is empty, even when `text` is also empty.
///
/// # Examples
///
/// ```
/// use rust_unit_08::count_matches;
///
/// let text = "red apple\ngreen pear\nred plum";
/// assert_eq!(count_matches(text, "red"), Ok(2));
/// ```
pub fn count_matches(text: &str, needle: &str) -> Result<usize, EmptyPattern> {
    if needle.is_empty() {
        return Err(EmptyPattern);
    }

    Ok(text.lines().filter(|line| line.contains(needle)).count())
}

#[cfg(test)]
mod tests {
    use super::count_matches;

    #[test]
    fn empty_text_has_no_matches() {
        assert_eq!(count_matches("", "Rust"), Ok(0));
    }
}
