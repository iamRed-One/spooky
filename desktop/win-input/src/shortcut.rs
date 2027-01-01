/// Both the shortest hold that counts as dictation and the longest gap in a double tap.
const TAP_MS: u32 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Start capturing.
    Start,
    /// Start capturing without the key held. Always follows a `Tap`.
    StartHandsFree,
    /// Stop capturing and insert the text, then call `Listener::dictation_ended`.
    Finish,
    /// The key was released too early: discard. `StartHandsFree` may follow within 300 ms.
    Tap,
    /// Discard, including text that is still being finalised.
    Cancel,
    /// Ctrl+Alt+V: insert the last dictation again.
    PasteLast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// `alone` is false if another modifier was already held.
    ShortcutDown {
        alone: bool,
    },
    ShortcutUp,
    EscDown,
    EscUp,
    OtherDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Swallow,
    /// Pass, but first stop the app from treating this release as a lone Alt tap.
    PassMasked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Tapped {
        at: u32,
    },
    Held {
        since: u32,
    },
    HandsFree,
    Finalising,
}

/// Times are milliseconds on any clock that wraps at `u32::MAX`, like the Windows tick count.
#[derive(Default)]
pub struct Shortcut {
    phase: Phase,
    down: bool,
    /// The current press began alone and no other key has joined it.
    lone: bool,
    esc_swallowed: bool,
}

impl Shortcut {
    pub fn input(&mut self, input: Input, now: u32) -> (Option<Event>, Verdict) {
        match input {
            Input::ShortcutDown { alone } => (self.press(alone, now), Verdict::Pass),
            Input::ShortcutUp => self.release(now),
            Input::EscDown => self.esc(),
            Input::EscUp if std::mem::take(&mut self.esc_swallowed) => (None, Verdict::Swallow),
            Input::EscUp => (None, Verdict::Pass),
            Input::OtherDown => (self.join(), Verdict::Pass),
        }
    }

    pub fn is_down(&self) -> bool {
        self.down
    }

    /// The app is done with the dictation, whether it worked or failed.
    pub fn dictation_ended(&mut self) {
        self.phase = Phase::Idle;
    }

    fn press(&mut self, alone: bool, now: u32) -> Option<Event> {
        if self.down {
            return None; // auto-repeat
        }
        self.down = true;
        self.lone = alone;
        let (phase, event) = match self.phase {
            Phase::Finalising => return None,
            Phase::HandsFree if alone => (Phase::Finalising, Event::Finish),
            Phase::HandsFree => return None,
            _ if !alone => {
                self.phase = Phase::Idle;
                return None;
            }
            Phase::Tapped { at } if now.wrapping_sub(at) <= TAP_MS => (Phase::HandsFree, Event::StartHandsFree),
            _ => (Phase::Held { since: now }, Event::Start),
        };
        self.phase = phase;
        Some(event)
    }

    fn release(&mut self, now: u32) -> (Option<Event>, Verdict) {
        if !std::mem::take(&mut self.down) {
            return (None, Verdict::Pass);
        }
        let event = match self.phase {
            Phase::Held { since } if now.wrapping_sub(since) >= TAP_MS => {
                self.phase = Phase::Finalising;
                Some(Event::Finish)
            }
            Phase::Held { .. } => {
                self.phase = Phase::Tapped { at: now };
                Some(Event::Tap)
            }
            _ => None,
        };
        (event, if self.lone { Verdict::PassMasked } else { Verdict::Pass })
    }

    fn esc(&mut self) -> (Option<Event>, Verdict) {
        if matches!(self.phase, Phase::Idle | Phase::Tapped { .. }) {
            return if self.esc_swallowed {
                (None, Verdict::Swallow) // auto-repeat
            } else {
                (self.join(), Verdict::Pass)
            };
        }
        self.phase = Phase::Idle;
        self.esc_swallowed = true;
        (Some(Event::Cancel), Verdict::Swallow)
    }

    fn join(&mut self) -> Option<Event> {
        let joined = self.down && std::mem::take(&mut self.lone);
        match self.phase {
            Phase::Tapped { .. } => self.phase = Phase::Idle,
            // Hands-free only counts while its opening press is still held; later typing is fine
            Phase::Held { .. } | Phase::HandsFree if joined => {
                self.phase = Phase::Idle;
                return Some(Event::Cancel);
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Event::*, Input::*, Verdict::*, *};

    const DOWN: Input = ShortcutDown { alone: true };
    const CHORD: Input = ShortcutDown { alone: false };

    /// Feeds `(input, time)` pairs and checks each `(event, verdict)`.
    fn check(shortcut: &mut Shortcut, steps: &[(Input, u32, Option<Event>, Verdict)]) {
        for (i, &(input, now, event, verdict)) in steps.iter().enumerate() {
            assert_eq!(shortcut.input(input, now), (event, verdict), "step {i}: {input:?} at {now}");
        }
    }

    fn hands_free() -> Shortcut {
        let mut s = Shortcut::default();
        check(
            &mut s,
            &[
                (DOWN, 0, Some(Start), Pass),
                (ShortcutUp, 100, Some(Tap), PassMasked),
                (DOWN, 400, Some(StartHandsFree), Pass),
                (ShortcutUp, 900, None, PassMasked),
            ],
        );
        s
    }

    #[test]
    fn hold_finishes_from_300_ms() {
        for (released, event) in [(299, Tap), (300, Finish), (60_000, Finish)] {
            let mut s = Shortcut::default();
            check(&mut s, &[(DOWN, 0, Some(Start), Pass), (ShortcutUp, released, Some(event), PassMasked)]);
        }
    }

    #[test]
    fn auto_repeat_is_ignored() {
        let mut s = Shortcut::default();
        check(
            &mut s,
            &[
                (DOWN, 0, Some(Start), Pass),
                (DOWN, 500, None, Pass),
                (CHORD, 530, None, Pass),
                (ShortcutUp, 560, Some(Finish), PassMasked),
            ],
        );
    }

    #[test]
    fn clock_may_wrap() {
        let mut s = Shortcut::default();
        check(&mut s, &[(DOWN, u32::MAX - 100, Some(Start), Pass), (ShortcutUp, 199, Some(Finish), PassMasked)]);
    }

    #[test]
    fn slow_or_interrupted_second_tap_is_a_new_hold() {
        let tap = [(DOWN, 0, Some(Start), Pass), (ShortcutUp, 100, Some(Tap), PassMasked)];
        let mut s = Shortcut::default();
        check(&mut s, &tap);
        check(&mut s, &[(DOWN, 401, Some(Start), Pass)]);
        for key in [OtherDown, EscDown] {
            let mut s = Shortcut::default();
            check(&mut s, &tap);
            check(&mut s, &[(key, 150, None, Pass), (DOWN, 200, Some(Start), Pass)]);
        }
    }

    #[test]
    fn hands_free_ignores_typing_and_chords_until_the_next_press() {
        check(
            &mut hands_free(),
            &[
                (OtherDown, 1000, None, Pass),
                (CHORD, 1100, None, Pass),
                (OtherDown, 1200, None, Pass),
                (ShortcutUp, 1300, None, Pass),
                (DOWN, 2000, Some(Finish), Pass),
                (OtherDown, 2050, None, Pass),
                (ShortcutUp, 2100, None, Pass),
            ],
        );
    }

    #[test]
    fn another_key_cancels_and_the_release_is_left_alone() {
        let mut s = Shortcut::default();
        check(
            &mut s,
            &[
                (DOWN, 0, Some(Start), Pass),
                (OtherDown, 50, Some(Cancel), Pass),
                (OtherDown, 90, None, Pass),
                (ShortcutUp, 500, None, Pass),
                (DOWN, 600, Some(Start), Pass),
            ],
        );
        let mut s = Shortcut::default();
        check(
            &mut s,
            &[
                (DOWN, 0, Some(Start), Pass),
                (ShortcutUp, 100, Some(Tap), PassMasked),
                (DOWN, 200, Some(StartHandsFree), Pass),
                (OtherDown, 250, Some(Cancel), Pass),
                (ShortcutUp, 300, None, Pass),
            ],
        );
    }

    #[test]
    fn a_press_with_a_modifier_held_does_nothing() {
        let mut s = Shortcut::default();
        check(&mut s, &[(CHORD, 0, None, Pass), (OtherDown, 50, None, Pass), (ShortcutUp, 500, None, Pass)]);
        check(&mut s, &[(DOWN, 600, Some(Start), Pass)]);
    }

    #[test]
    fn esc_is_swallowed_with_its_repeats_and_release() {
        let esc = [
            (EscDown, 1000, Some(Cancel), Swallow),
            (EscDown, 1500, None, Swallow),
            (EscUp, 1600, None, Swallow),
            (EscDown, 1700, None, Pass),
            (EscUp, 1800, None, Pass),
        ];
        check(&mut hands_free(), &esc);

        let mut finalising = Shortcut::default();
        check(&mut finalising, &[(DOWN, 0, Some(Start), Pass), (ShortcutUp, 900, Some(Finish), PassMasked)]);
        check(&mut finalising, &esc);

        // Alt+Esc: the app never sees Esc, so Alt still looks like a lone tap and needs the mask
        let mut held = Shortcut::default();
        check(&mut held, &[(DOWN, 0, Some(Start), Pass)]);
        check(&mut held, &esc[..3]);
        check(&mut held, &[(DOWN, 1650, None, Pass), (ShortcutUp, 1700, None, PassMasked)]);
    }

    #[test]
    fn a_missed_esc_release_costs_at_most_one_press() {
        let mut s = hands_free();
        check(
            &mut s,
            &[
                (EscDown, 1000, Some(Cancel), Swallow),
                (EscDown, 9000, None, Swallow),
                (EscUp, 9100, None, Swallow),
                (EscDown, 9200, None, Pass),
            ],
        );
    }

    #[test]
    fn a_press_while_finalising_is_ignored_even_if_it_outlasts_it() {
        let mut s = Shortcut::default();
        check(
            &mut s,
            &[
                (DOWN, 0, Some(Start), Pass),
                (ShortcutUp, 900, Some(Finish), PassMasked),
                (DOWN, 1000, None, Pass),
                (OtherDown, 1010, None, Pass),
            ],
        );
        s.dictation_ended();
        check(&mut s, &[(DOWN, 1500, None, Pass), (ShortcutUp, 1600, None, Pass), (DOWN, 1700, Some(Start), Pass)]);
    }

    #[test]
    fn a_failed_dictation_does_not_restart_while_the_key_is_held() {
        let mut s = Shortcut::default();
        check(&mut s, &[(DOWN, 0, Some(Start), Pass)]);
        s.dictation_ended();
        check(&mut s, &[(DOWN, 500, None, Pass), (EscDown, 600, None, Pass), (ShortcutUp, 700, None, Pass)]);
        check(&mut s, &[(DOWN, 800, Some(Start), Pass)]);
    }

    /// Every sequence of 7 inputs, including ones with missed releases, at a tap-like and a hold-like pace.
    #[test]
    fn no_sequence_breaks_event_order_or_gets_stuck() {
        let inputs = [DOWN, CHORD, ShortcutUp, EscDown, EscUp, OtherDown];
        for step in [100, 400] {
            for sequence in 0..6_usize.pow(7) {
                let mut s = Shortcut::default();
                let (mut capturing, mut finalising, mut now) = (false, false, 0);
                for i in 0..7 {
                    let input = inputs[sequence / 6_usize.pow(i) % 6];
                    now += step;
                    let active = capturing || finalising;
                    let (event, verdict) = s.input(input, now);
                    match event {
                        Some(Start | StartHandsFree) => assert!(!active),
                        Some(Finish | Tap) => assert!(capturing),
                        Some(Cancel) => assert!(active),
                        None | Some(PasteLast) => assert!(!(active && input == EscDown)),
                    }
                    assert!(verdict != Swallow || matches!(input, EscDown | EscUp));
                    if let Some(event) = event {
                        capturing = matches!(event, Start | StartHandsFree);
                        finalising = event == Finish;
                    }
                }
                // The Windows layer reports a missed release, and the app reports the end of a dictation
                s.input(ShortcutUp, now + 250);
                assert!(!s.is_down());
                s.dictation_ended();
                assert_eq!(s.input(DOWN, now + 1000), (Some(Start), Pass), "{step} ms, sequence {sequence}");
            }
        }
    }
}
