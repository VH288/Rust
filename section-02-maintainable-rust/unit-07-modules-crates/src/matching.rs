pub fn matching_lines<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    text.lines().filter(move |line| line.contains(needle))
}
