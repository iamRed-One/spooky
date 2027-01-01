use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

use anyhow::Result;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};
use tinyasr::{Models, Options, Session};
use tinyasr_voice::{
    Transcript,
    audio::{Mic, Resampler},
    models,
};
use win_input::{Event, Foreground, InsertError, Listener, ShortcutKey};

use crate::App;

/// A lone Alt press is often the start of Alt+Tab; wait this long before showing anything.
const SHOW_AFTER: Duration = Duration::from_millis(150);

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum Pill {
    Idle,
    Listening,
    Finalising,
    Inserted,
    NoSpeech { message: String },
    Error { message: String },
}

impl Pill {
    fn error(message: impl Into<String>) -> Self {
        Self::Error { message: message.into() }
    }

    fn stays(&self) -> Duration {
        Duration::from_millis(match self {
            Self::Inserted => 800,
            Self::NoSpeech { .. } => 2_500,
            Self::Error { .. } => 6_000,
            _ => 0,
        })
    }

    fn show(&self, app: &AppHandle) {
        let _ = app.emit("pill", self);
    }
}

pub fn spawn(app: AppHandle) {
    thread::spawn(move || run(&app));
}

fn run(app: &AppHandle) {
    let mut keys: Option<(String, Listener, Receiver<Event>)> = None;
    let mut loaded: Option<(String, Models)> = None;
    let mut hide_at: Option<Instant> = None;
    loop {
        let settings = app.state::<App>().settings();
        if keys.as_ref().is_none_or(|(shortcut, ..)| *shortcut != settings.shortcut) {
            drop(keys.take());
            let listening = ShortcutKey::from_code(&settings.shortcut)
                .ok_or_else(|| std::io::Error::other("choose another key"))
                .and_then(win_input::listen);
            match listening {
                Ok((listener, events)) => keys = Some((settings.shortcut, listener, events)),
                Err(e) => app.state::<App>().set_problem(app, Some(format!("The shortcut isn't working: {e}"))),
            }
        }
        if let Some(lang) = settings.lang.filter(|l| loaded.as_ref().is_none_or(|(have, _)| have != l)) {
            loaded = None;
            match load(&lang) {
                Ok(Some(models)) => loaded = Some((lang, models)),
                Ok(None) => {}
                Err(e) => app.state::<App>().set_problem(app, Some(format!("The language didn't load: {e:#}"))),
            }
        }
        if hide_at.is_some_and(|at| at <= Instant::now()) {
            hide_at = None;
            Pill::Idle.show(app);
        }
        let Some((_, listener, events)) = &keys else {
            thread::sleep(Duration::from_secs(2));
            continue;
        };
        match events.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::Start | Event::StartHandsFree) => {
                let result = match &loaded {
                    Some((lang, models)) => dictate(app, models, lang, settings.mic.as_deref(), events)
                        .unwrap_or_else(|e| Pill::error(format!("{e:#}"))),
                    None => {
                        place_pill(app);
                        Pill::error("Add a language to start dictating")
                    }
                };
                // after a tap or cancel the listener has moved on, and may be waiting for the second tap
                if !matches!(result, Pill::Idle) {
                    listener.dictation_ended();
                }
                result.show(app);
                hide_at = Some(Instant::now() + result.stays());
            }
            Ok(Event::PasteLast) => {
                let last = app.state::<App>().store().history().first().map(|d| d.text.clone());
                let result = last.map_or_else(
                    || Pill::error("There is no dictation to paste"),
                    |text| deliver(&text, win_input::foreground().as_ref(), false),
                );
                place_pill(app);
                result.show(app);
                hide_at = Some(Instant::now() + result.stays());
            }
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => keys = None,
        }
    }
}

fn load(lang: &str) -> Result<Option<Models>> {
    let dir = models::default_dir()?;
    if !models::is_installed(lang, &dir) {
        return Ok(None);
    }
    models::load(lang, &dir, |_, _| {}).map(Some)
}

fn dictate(app: &AppHandle, models: &Models, lang: &str, mic: Option<&str>, events: &Receiver<Event>) -> Result<Pill> {
    let started = Instant::now();
    let target = win_input::foreground();
    let mic = Mic::open(mic).inspect_err(|e| {
        place_pill(app);
        app.state::<App>().set_problem(app, Some(e.to_string()));
    })?;
    app.state::<App>().set_problem(app, None);
    let mut resampler = Resampler::new(mic.sample_rate)?;
    let mut session = Session::new(models, lang, Options::default()).map_err(anyhow::Error::msg)?;
    let mut text = Transcript::default();
    let mut shown = false;
    let mut mic_lost = false;

    loop {
        match events.try_recv() {
            Ok(Event::Finish) => break,
            Ok(Event::Tap | Event::Cancel) => return Ok(Pill::Idle),
            _ => {}
        }
        if !shown && started.elapsed() >= SHOW_AFTER {
            shown = true;
            place_pill(app);
            Pill::Listening.show(app);
        }
        match mic.audio.recv_timeout(Duration::from_millis(20)) {
            Ok(Ok(chunk)) => {
                if shown {
                    let _ = app.emit_to("pill", "level", level(&chunk));
                }
                text.apply(session.push(&resampler.push(&chunk)));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => {
                mic_lost = true;
                break;
            }
        }
    }

    Pill::Finalising.show(app);
    for chunk in mic.stop() {
        text.apply(session.push(&resampler.push(&chunk)));
    }
    text.apply(session.finish());
    if events.try_iter().any(|e| e == Event::Cancel) {
        return Ok(Pill::Idle);
    }
    let text = text.committed().trim();
    if text.is_empty() {
        return Ok(if mic_lost {
            Pill::error("Microphone disconnected")
        } else {
            Pill::NoSpeech { message: "Didn't hear any words".into() }
        });
    }
    let result = deliver(text, target.as_ref(), mic_lost);
    app.state::<App>().add_dictation(app, text, target.and_then(|t| t.exe).unwrap_or_default());
    Ok(result)
}

fn deliver(text: &str, target: Option<&Foreground>, mic_lost: bool) -> Pill {
    let why = if mic_lost {
        "Microphone disconnected."
    } else {
        match target.map_or(Err(InsertError::FocusMoved), |t| win_input::insert(text, t.window)) {
            Ok(()) => return Pill::Inserted,
            Err(InsertError::FocusMoved) => "You switched windows.",
            Err(InsertError::Elevated) => "That app runs as administrator.",
            Err(InsertError::ModifierHeld | InsertError::Blocked) => "Couldn't type here.",
        }
    };
    match arboard::Clipboard::new().and_then(|mut c| c.set_text(text)) {
        Ok(()) => Pill::error(format!("{why} Text copied, press Ctrl+V.")),
        Err(_) => Pill::error(format!("{why} Couldn't copy the text either.")),
    }
}

fn level(chunk: &[f32]) -> f32 {
    let power = chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len().max(1) as f32;
    power.sqrt()
}

/// Top centre of the monitor the pointer is on.
fn place_pill(app: &AppHandle) {
    let place = || -> Option<()> {
        let pill = app.get_webview_window("pill")?;
        let cursor = app.cursor_position().ok()?;
        let monitor = app.monitor_from_point(cursor.x, cursor.y).ok()??;
        let area = monitor.work_area();
        let size = pill.outer_size().ok()?;
        let x = area.position.x + (area.size.width as i32 - size.width as i32) / 2;
        pill.set_position(PhysicalPosition::new(x, area.position.y)).ok()
    };
    place();
}
