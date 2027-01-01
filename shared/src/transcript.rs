use tinyasr::{Event, Word};

/// Text of a live session: final words, then words that may still change.
#[derive(Default)]
pub struct Transcript {
    committed: String,
    partial: String,
}

impl Transcript {
    pub fn apply(&mut self, events: impl IntoIterator<Item = Event>) {
        for event in events {
            match event {
                Event::Commit(words) => {
                    append(&mut self.committed, &words);
                    self.partial.clear();
                }
                Event::Replace(words) => {
                    self.committed.clear();
                    append(&mut self.committed, &words);
                    self.partial.clear();
                }
                Event::Partial { open, tail } => {
                    self.partial.clear();
                    append(&mut self.partial, &open);
                    append(&mut self.partial, &tail);
                }
                Event::Eou { .. } => {}
            }
        }
    }

    pub fn committed(&self) -> &str {
        &self.committed
    }

    pub fn partial(&self) -> &str {
        &self.partial
    }
}

fn append(text: &mut String, words: &[Word]) {
    for word in words {
        if !word.join && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(texts: &[&str], join: bool) -> Vec<Word> {
        texts.iter().map(|t| Word { text: t.to_string(), start: 0.0, end: 0.0, join }).collect()
    }

    #[test]
    fn commit_clears_partial_and_replace_rewrites_everything() {
        let mut t = Transcript::default();
        t.apply([Event::Partial { open: words(&["Hello"], false), tail: words(&["wor"], false) }]);
        assert_eq!((t.committed(), t.partial()), ("", "Hello wor"));

        t.apply([Event::Commit(words(&["Hello", "world."], false))]);
        assert_eq!((t.committed(), t.partial()), ("Hello world.", ""));

        t.apply([Event::Commit(words(&["Bye."], false))]);
        assert_eq!(t.committed(), "Hello world. Bye.");

        t.apply([Event::Replace(words(&["Fixed."], false))]);
        assert_eq!(t.committed(), "Fixed.");
    }

    #[test]
    fn joined_words_have_no_space() {
        let mut t = Transcript::default();
        t.apply([Event::Commit(words(&["a", "b"], true))]);
        assert_eq!(t.committed(), "ab");
    }
}
