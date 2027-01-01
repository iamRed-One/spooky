use std::fmt;

/// Part of the text may already have been typed when the error happened midway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertError {
    FocusMoved,
    /// The target runs with higher privileges, so Windows would silently drop the text.
    Elevated,
    /// The user kept holding Ctrl, Alt, Shift or Win, which would turn the text into shortcuts.
    ModifierHeld,
    Blocked,
}

impl fmt::Display for InsertError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::FocusMoved => "a different window is focused",
            Self::Elevated => "the target app runs as administrator",
            Self::ModifierHeld => "a modifier key is held down",
            Self::Blocked => "Windows blocked the input",
        })
    }
}

impl std::error::Error for InsertError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Enter,
    Utf16(u16),
}

/// Splits text into batches that never separate a surrogate pair or a CRLF.
pub fn batches(text: &str) -> Vec<Vec<Stroke>> {
    let chars: Vec<char> = text.replace("\r\n", "\n").chars().collect();
    chars.chunks(50).map(|batch| batch.iter().flat_map(|&c| strokes(c)).collect()).collect()
}

fn strokes(c: char) -> Vec<Stroke> {
    match c {
        '\n' | '\r' => vec![Stroke::Enter],
        _ => c.encode_utf16(&mut [0; 2]).iter().map(|&unit| Stroke::Utf16(unit)).collect(),
    }
}

/// Levels are `None` when unreadable, which for the target usually means it is above us.
pub fn is_above(target: Option<u32>, ours: Option<u32>) -> bool {
    target.is_none() || target > ours
}

/// Calls `send` with the remaining items until all are accepted; it returns how many it took.
pub fn send_all<T>(mut items: &[T], mut send: impl FnMut(&[T]) -> usize) -> Result<(), InsertError> {
    while !items.is_empty() {
        match send(items) {
            0 => return Err(InsertError::Blocked),
            sent => items = items.get(sent..).unwrap_or_default(),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Stroke::*, *};

    #[test]
    fn text_becomes_utf16_and_enter_strokes() {
        assert_eq!(batches("é😀\r\n\n\r"), [[Utf16(0xE9), Utf16(0xD83D), Utf16(0xDE00), Enter, Enter, Enter]]);
        assert!(batches("").is_empty());
    }

    #[test]
    fn batches_keep_surrogate_pairs_and_order() {
        let text = format!("a{}", "😀\r\nb".repeat(100));
        let batches = batches(&text);
        assert!(batches.len() > 1);
        for batch in &batches {
            assert!(!matches!(batch.first(), Some(Utf16(0xDC00..=0xDFFF))));
            assert!(!matches!(batch.last(), Some(Utf16(0xD800..=0xDBFF))));
        }
        let units: Vec<u16> =
            batches.concat().iter().map(|s| if let Utf16(unit) = s { *unit } else { u16::from(b'\n') }).collect();
        assert_eq!(String::from_utf16(&units).unwrap(), text.replace("\r\n", "\n"));
    }

    #[test]
    fn partial_sends_resume_where_they_stopped() {
        let mut got = vec![];
        let result = send_all(&[1, 2, 3, 4, 5], |rest| {
            let n = rest.len().min(2);
            got.extend_from_slice(&rest[..n]);
            n
        });
        assert_eq!((result, got), (Ok(()), vec![1, 2, 3, 4, 5]));

        let mut answers = [2, 0].into_iter();
        assert_eq!(send_all(&[1, 2, 3], |_| answers.next().unwrap()), Err(InsertError::Blocked));
    }

    #[test]
    fn only_higher_or_unreadable_targets_are_above() {
        const MEDIUM: Option<u32> = Some(0x2000);
        const HIGH: Option<u32> = Some(0x3000);
        assert!(is_above(HIGH, MEDIUM));
        assert!(is_above(None, MEDIUM));
        assert!(!is_above(MEDIUM, MEDIUM));
        assert!(!is_above(MEDIUM, HIGH));
    }
}
