//! End to end on real speech: JFK's inaugural address (public domain).

use std::path::Path;

use tinyasr::{DEFAULT_BEAM, Event, Options, Session, Transcription};
use tinyasr_voice::{Transcript, audio, models};

const SAID: &str =
    "and so my fellow americans ask not what your country can do for you ask what you can do for your country";

fn plain(text: &str) -> String {
    let text: String = text.to_lowercase().chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
#[ignore = "downloads a 33 MB model"]
fn recognizes_speech_live_and_from_a_file() {
    let wav = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/jfk.wav");
    let audio = audio::read_wav(&wav).unwrap();
    let models = models::load("en", &models::default_dir().unwrap(), |_, _| {}).unwrap();

    let mut job = Transcription::new(&models, "en", DEFAULT_BEAM).unwrap();
    job.push(&audio);
    job.finish();
    let mut from_file = Transcript::default();
    from_file.apply(job.map(Event::Commit));
    assert_eq!(plain(from_file.committed()), SAID);

    let mut session =
        Session::new(&models, "en", Options { clock: Some(Box::new(|| 0.0)), ..Options::default() }).unwrap();
    let mut live = Transcript::default();
    let mut saw_partial = false;
    for chunk in audio.chunks(1_600) {
        live.apply(session.push(chunk));
        saw_partial |= !live.partial().is_empty();
    }
    live.apply(session.finish());
    assert!(saw_partial, "no text appeared while speaking");
    assert_eq!(plain(live.committed()), SAID);
}
