//! The messages of one chat as the screen shows them (R7). Plain data, so that every order of events can be tested.
//!
//! A message arrives in three ways, in any order: as a whole ([`Conversation::put`]), as pieces of text while it is
//! written ([`Conversation::write`]), and as Firda's own words before opencode has them ([`Conversation::say`]).
//!
//! | Own message | Meaning | Next |
//! |---|---|---|
//! | `OnItsWay` | shown at once, not in opencode's chat yet | `Arrived` when the chat has it, `Refused` when sending failed |
//! | `Refused` | not sent, and why | `OnItsWay` when it is sent again |
//! | `Arrived` | in the chat, like every message of the AI | stays |
//!
//! Proof: the tests below.

use workspace_api::chat::{Message, Part, Speaker};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Delivery {
    Arrived,
    OnItsWay,
    Refused(String),
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub message: Message,
    pub delivery: Delivery,
    /// Text that was written after `message` was read.
    pub tail: String,
}

/// Which row is different now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    New(usize),
    Changed(usize),
}

/// The oldest first. Ids sort by time, so they give the place.
#[derive(Default)]
pub struct Conversation {
    entries: Vec<Entry>,
}

fn texts(message: &Message) -> impl Iterator<Item = &String> {
    message.parts.iter().filter_map(|part| match part {
        Part::Text(text) => Some(text),
        Part::Thinking(_) | Part::Step(_) => None,
    })
}

impl Conversation {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn place(&self, id: &str) -> Option<usize> {
        self.find(id).ok()
    }

    fn find(&self, id: &str) -> Result<usize, usize> {
        self.entries.binary_search_by(|entry| entry.message.id.as_str().cmp(id))
    }

    /// The whole message as opencode has it now.
    pub fn put(&mut self, message: Message) -> Difference {
        match self.find(&message.id) {
            Ok(place) => {
                let entry = &mut self.entries[place];
                entry.tail = if message.open { rest(&entry.tail, &entry.message, &message) } else { String::new() };
                entry.message = message;
                entry.delivery = Delivery::Arrived;
                Difference::Changed(place)
            }
            Err(place) => {
                let entry = Entry { message, delivery: Delivery::Arrived, tail: String::new() };
                self.entries.insert(place, entry);
                Difference::New(place)
            }
        }
    }

    /// More text of the message that is being written. It can arrive before the message itself.
    pub fn write(&mut self, id: &str, text: &str, now: i64) -> Difference {
        match self.find(id) {
            Ok(place) => {
                self.entries[place].tail.push_str(text);
                Difference::Changed(place)
            }
            Err(place) => {
                let message = Message {
                    id: id.to_owned(),
                    time: now,
                    from: Speaker::Ai,
                    parts: Vec::new(),
                    open: true,
                    error: None,
                };
                self.entries.insert(place, Entry { message, delivery: Delivery::Arrived, tail: text.to_owned() });
                Difference::New(place)
            }
        }
    }

    pub fn say(&mut self, id: String, text: String, now: i64) -> Difference {
        let message =
            Message { id, time: now, from: Speaker::Owner, parts: vec![Part::Text(text)], open: false, error: None };
        let difference = self.put(message);
        let (Difference::New(place) | Difference::Changed(place)) = difference;
        self.entries[place].delivery = Delivery::OnItsWay;
        difference
    }

    /// Sending it failed. One that is in the chat all the same has arrived: only the answer to the request was lost.
    pub fn refuse(&mut self, id: &str, why: String) -> Option<Difference> {
        let place = self.place(id).filter(|place| self.entries[*place].delivery != Delivery::Arrived)?;
        self.entries[place].delivery = Delivery::Refused(why);
        Some(Difference::Changed(place))
    }

    /// Puts older messages in front. Returns how many were new.
    pub fn older(&mut self, messages: Vec<Message>) -> usize {
        let before = self.entries.len();
        for message in messages {
            if self.find(&message.id).is_err() {
                self.put(message);
            }
        }
        self.entries.len() - before
    }

    /// Starts again with what the backend has. Own messages that have not arrived are kept: nobody else has them.
    pub fn replace(&mut self, messages: Vec<Message>) {
        let own = std::mem::take(&mut self.entries).into_iter().filter(|entry| entry.delivery != Delivery::Arrived);
        let own: Vec<_> = own.collect();
        for message in messages {
            self.put(message);
        }
        for entry in own {
            if let Err(place) = self.find(&entry.message.id) {
                self.entries.insert(place, entry);
            }
        }
    }
}

/// What of `tail` is not in the newer form of the message. opencode adds a passage to the message when the passage is
/// finished, so a newer form can hold all of the tail, its beginning or nothing of it.
fn rest(tail: &str, before: &Message, now: &Message) -> String {
    let mut rest = tail.trim_start();
    for text in texts(now).skip(texts(before).count()) {
        let text = text.trim();
        if let Some(after) = rest.strip_prefix(text) {
            rest = after.trim_start();
        } else if text.starts_with(rest.trim_end()) {
            return String::new();
        }
    }
    rest.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, texts: &[&str], open: bool) -> Message {
        let parts = texts.iter().map(|text| Part::Text((*text).to_owned())).collect();
        Message { id: id.to_owned(), time: 0, from: Speaker::Ai, parts, open, error: None }
    }

    fn ids(conversation: &Conversation) -> String {
        conversation.entries().iter().map(|entry| entry.message.id.as_str()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn messages_stand_in_order_whatever_order_they_come_in() {
        let mut chat = Conversation::default();
        assert_eq!(chat.put(message("m2", &["b"], false)), Difference::New(0));
        assert_eq!(chat.put(message("m4", &["d"], false)), Difference::New(1));
        assert_eq!(chat.put(message("m3", &["c"], false)), Difference::New(1));
        assert_eq!(chat.put(message("m3", &["c!"], false)), Difference::Changed(1));
        assert_eq!(
            chat.older(vec![message("m0", &[], false), message("m1", &[], false), message("m2", &[], false)]),
            2
        );
        assert_eq!(ids(&chat), "m0 m1 m2 m3 m4");
    }

    #[test]
    fn text_is_never_shown_twice_or_lost_while_it_is_written() {
        let mut chat = Conversation::default();
        assert_eq!(chat.write("m1", "Hel", 5), Difference::New(0));
        assert_eq!(chat.write("m1", "lo.", 5), Difference::Changed(0));
        let tail = |chat: &Conversation| chat.entries()[0].tail.clone();
        chat.put(message("m1", &[], true));
        assert_eq!(tail(&chat), "Hello.", "the message was read before its first passage was finished");
        chat.write("m1", " Next", 5);
        chat.put(message("m1", &["Hello."], true));
        assert_eq!(tail(&chat), "Next", "the first passage is in the message now, the second is still being written");
        chat.put(message("m1", &["Hello.", "Next one"], true));
        assert_eq!(tail(&chat), "", "the message knows more than the pieces");
        chat.write("m1", "Hello.", 5);
        chat.put(message("m1", &["Hello.", "Next one"], true));
        assert_eq!(tail(&chat), "Hello.", "the same words again are a new passage");
        chat.put(message("m1", &["Hello.", "Next one", "Hello."], false));
        assert_eq!(tail(&chat), "");
    }

    #[test]
    fn an_own_message_is_kept_until_the_chat_has_it() {
        let mut chat = Conversation::default();
        chat.say("m5".to_owned(), "Go on".to_owned(), 5);
        chat.replace(vec![message("m1", &["a"], false)]);
        assert_eq!(ids(&chat), "m1 m5");
        chat.refuse("m5", "opencode is not connected.".to_owned());
        assert!(matches!(chat.entries()[1].delivery, Delivery::Refused(_)));
        chat.replace(vec![message("m1", &["a"], false), message("m5", &["Go on"], false)]);
        assert_eq!(chat.entries()[1].delivery, Delivery::Arrived);
        assert_eq!(chat.refuse("m5", "The connection was lost.".to_owned()), None, "it did arrive");
        chat.replace(Vec::new());
        assert!(chat.entries().is_empty(), "messages that were taken back are gone");
    }
}
