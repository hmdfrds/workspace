//! Shows a newer text in an editor without disturbing whoever is typing in it (D11): only the words that differ are
//! replaced, and the cursor stays at the word it was at.
//!
//! Proof: the tests below, and `tests/window.rs`, where the AI changes a page while Firda types in it.

use std::ops::Range;

/// The one passage in which two texts differ.
#[derive(Debug, PartialEq, Eq)]
pub struct Edit<'a> {
    /// In the old text, in bytes.
    pub range: Range<usize>,
    pub text: &'a str,
}

impl<'a> Edit<'a> {
    pub fn between(old: &str, new: &'a str) -> Self {
        let same = |(a, b): &(char, char)| a == b;
        let length = |(letter, _): (char, char)| letter.len_utf8();
        let start: usize = old.chars().zip(new.chars()).take_while(same).map(length).sum();
        // Only over what is left, so that beginning and end never share a letter.
        let (old_rest, new_rest) = (&old[start..], &new[start..]);
        let end: usize = old_rest.chars().rev().zip(new_rest.chars().rev()).take_while(same).map(length).sum();
        Self { range: start..old.len() - end, text: &new_rest[..new_rest.len() - end] }
    }

    /// Where a place in the old text is in the new one. A place inside the passage goes to its end.
    pub fn moved(&self, place: usize) -> usize {
        if place <= self.range.start {
            place
        } else {
            self.range.start + self.text.len() + place.saturating_sub(self.range.end)
        }
    }

    /// The range as the editor counts it.
    pub fn utf16(&self, old: &str) -> Range<usize> {
        let count = |text: &str| text.encode_utf16().count();
        let start = count(&old[..self.range.start]);
        start..start + count(&old[self.range.clone()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_difference_is_replaced() {
        for (old, new) in [
            ("", "a"),
            ("a", ""),
            ("one two", "one and two"),
            ("aaa", "aaaa"),
            ("aaaa", "aa"),
            ("é😀b", "é😀😀b"),
            ("öa", "üa"),
            ("same", "same"),
        ] {
            let edit = Edit::between(old, new);
            let mut result = old.to_owned();
            result.replace_range(edit.range.clone(), edit.text);
            assert_eq!(result, new, "{old:?} to {new:?}");
            let units: Vec<u16> = old.encode_utf16().collect();
            let place = edit.utf16(old);
            assert_eq!(String::from_utf16(&units[place]).unwrap(), old[edit.range.clone()]);
        }
        assert_eq!(Edit::between("one two", "one and two"), Edit { range: 4..4, text: "and " });
    }

    #[test]
    fn the_cursor_stays_at_its_word() {
        let (old, new) = ("Intro\n\nMy line", "A longer intro\n\nMy line");
        let edit = Edit::between(old, new);
        let cursor = old.find("line").unwrap();
        assert_eq!(edit.moved(cursor), new.find("line").unwrap());
        assert_eq!(edit.moved(old.len()), new.len());
        let below = Edit::between("My line\n", "My line\nand more\n");
        assert_eq!(below.moved(3), 3, "a change below does not move it");
    }
}
