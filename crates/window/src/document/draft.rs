//! What is typed, what is saved, and what others wrote meanwhile (C4): the rules of saving without a button.
//!
//! | State | Meaning |
//! |---|---|
//! | clean | the editor shows the saved version `base` |
//! | typed | the editor is ahead of `base` |
//! | saving | a save is under way, and typing may go on |
//!
//! `base` is the version the text in the editor was made from. The store needs it to merge (three-way merge in
//! `crates/store/src/write.rs`), so it may only move on when the editor contains that newer version completely.
//!
//! Proof: the tests below, one of which plays two writers with random timing against the rules of the store.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// 0 when the document does not exist yet.
    base: u32,
    /// The text of `base`.
    saved: String,
    /// The text that is being saved.
    sent: Option<String>,
}

impl Draft {
    pub fn new(base: u32, saved: &str) -> Self {
        Self { base, saved: saved.to_owned(), sent: None }
    }

    pub fn is_saving(&self) -> bool {
        self.sent.is_some()
    }

    /// Whether the editor has something the store has not.
    pub fn is_ahead(&self, editor: &str) -> bool {
        self.sent.is_some() || editor != self.saved
    }

    /// Starts a save. `None` when there is nothing to save, or one is under way: its answer leads to the next.
    pub fn start_saving(&mut self, editor: &str) -> Option<(u32, String)> {
        if self.sent.is_some() || editor == self.saved {
            return None;
        }
        self.sent = Some(editor.to_owned());
        Some((self.base, editor.to_owned()))
    }

    /// The save arrived and the document is now `text` in version `rev`. Returns what the editor has to show instead.
    pub fn finish_saving(&mut self, rev: u32, text: &str, editor: &str) -> Option<String> {
        let sent = self.sent.take()?;
        if text == sent {
            (self.base, self.saved) = (rev, sent);
            return None;
        }
        // The store merged somebody else's change into it. While the editor has moved on already, `base` stays: the
        // next save is merged against the same version again, and what both sides have already is no conflict.
        if editor == sent {
            (self.base, self.saved) = (rev, text.to_owned());
            return Some(text.to_owned());
        }
        None
    }

    /// The save was refused. The text stays in the editor and can be saved again.
    pub fn fail_saving(&mut self) {
        self.sent = None;
    }

    /// The document was read and is `text` in version `rev`. Returns what the editor has to show instead.
    pub fn read(&mut self, rev: u32, text: &str, editor: &str) -> Option<String> {
        if rev <= self.base || self.is_ahead(editor) {
            // The next save brings both together.
            return None;
        }
        (self.base, self.saved) = (rev, text.to_owned());
        (editor != text).then(|| text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_during_a_save_is_saved_next() {
        let mut draft = Draft::new(1, "a");
        assert_eq!(draft.start_saving("a"), None);
        assert_eq!(draft.start_saving("ab"), Some((1, "ab".to_owned())));
        assert_eq!(draft.start_saving("abc"), None, "one at a time");
        assert_eq!(draft.finish_saving(2, "ab", "abc"), None);
        assert!(draft.is_ahead("abc"));
        assert_eq!(draft.start_saving("abc"), Some((2, "abc".to_owned())));
    }

    #[test]
    fn a_failed_save_loses_nothing() {
        let mut draft = Draft::new(1, "a");
        draft.start_saving("ab");
        draft.fail_saving();
        assert_eq!(draft.start_saving("ab"), Some((1, "ab".to_owned())));
    }

    #[test]
    fn news_shows_only_in_an_editor_without_changes() {
        let mut draft = Draft::new(1, "a");
        assert_eq!(draft.read(2, "b", "a"), Some("b".to_owned()));
        assert_eq!(draft.read(3, "c", "b, and more"), None);
        assert_eq!(draft.read(1, "a", "b"), None, "an old answer that comes late");
        let save = draft.start_saving("b, and more");
        assert_eq!(save, Some((2, "b, and more".to_owned())), "from version 2, so that the store can merge");
    }

    /// The store, as far as this module sees it: one line per writer, and a save replaces only the lines that differ
    /// from its base.
    struct Store {
        versions: Vec<[String; 2]>,
    }

    impl Store {
        fn write(&mut self, base: u32, text: &str) -> (u32, String) {
            let mine: Vec<&str> = text.split('\n').collect();
            let mut next = self.versions[self.versions.len() - 1].clone();
            for line in 0..2 {
                if mine[line] != self.versions[base as usize - 1][line] {
                    next[line] = mine[line].to_owned();
                }
            }
            let text = next.join("\n");
            self.versions.push(next);
            (u32::try_from(self.versions.len()).unwrap(), text)
        }
    }

    /// Firda types in the first line and an AI rewrites the second, with every order of save, answer and news.
    #[test]
    fn nothing_is_lost_when_two_write_at_once() {
        for seed in 1..2000_u64 {
            let mut random = seed;
            let mut store = Store { versions: vec![["f0".to_owned(), "a0".to_owned()]] };
            let mut editor = "f0\na0".to_owned();
            let mut draft = Draft::new(1, &editor);
            let mut answer: Option<(u32, String)> = None;
            let (mut typed, mut written) = (0, 0);
            let mut step = |random: u64, last: bool| {
                match random % if last { 3 } else { 5 } {
                    0 => {
                        if answer.is_none()
                            && let Some((base, text)) = draft.start_saving(&editor)
                        {
                            answer = Some(store.write(base, &text));
                        }
                    }
                    1 => {
                        if let Some((rev, text)) = answer.take()
                            && let Some(new) = draft.finish_saving(rev, &text, &editor)
                        {
                            editor = new;
                        }
                    }
                    2 => {
                        let rev = u32::try_from(store.versions.len()).unwrap();
                        if let Some(new) = draft.read(rev, &store.versions[rev as usize - 1].join("\n"), &editor) {
                            editor = new;
                        }
                    }
                    3 => {
                        typed += 1;
                        let (_, second) = editor.split_once('\n').unwrap();
                        editor = format!("f{typed}\n{second}");
                    }
                    _ => {
                        written += 1;
                        let rev = u32::try_from(store.versions.len()).unwrap();
                        let first = store.versions[rev as usize - 1][0].clone();
                        store.write(rev, &format!("{first}\na{written}"));
                    }
                }
                (editor.clone(), store.versions[store.versions.len() - 1].join("\n"), format!("f{typed}\na{written}"))
            };
            for _ in 0..30 {
                random = random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                step(random >> 33, false);
            }
            let mut end = Default::default();
            for number in 0..12 {
                end = step(number, true);
            }
            let (editor, stored, wanted) = end;
            assert_eq!((&editor, &stored), (&wanted, &wanted), "seed {seed}");
        }
    }
}
