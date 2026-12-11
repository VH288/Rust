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
/// use rust_unit_08_explicit::count_matches;
///
/// let text = "red apple\ngreen pear\nred plum";
/// let actual = count_matches(text, "red");
/// assert_eq!(actual, Ok(2));
/// ```
pub fn count_matches(text: &str, needle: &str) -> Result<usize, EmptyPattern> {
    if needle.is_empty() {
        return Err(EmptyPattern);
    }

    let mut matching_line_count = 0;
    // Yang dihitung adalah baris, bukan jumlah kemunculan pola di dalamnya.
    for line in text.lines() {
        if line.contains(needle) {
            matching_line_count += 1;
        }
    }

    Ok(matching_line_count)
}

#[cfg(test)]
mod tests {
    use super::count_matches;

    #[test]
    fn empty_text_has_no_matches() {
        let actual = count_matches("", "Rust");
        assert_eq!(actual, Ok(0));
    }
}
