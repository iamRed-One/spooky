use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SoundSet {
    Signature,
    Click,
    Soft,
    Wood,
    Analog,
    /// Also stands in for sets that no longer exist.
    #[default]
    #[serde(other)]
    Classic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Overlay {
    #[default]
    Wisp,
    Orb,
    Galley,
    Fireflies,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub overlay: Overlay,
    pub lang: Option<String>,
    /// A web `KeyboardEvent.code`.
    pub shortcut: String,
    /// None is the default microphone.
    pub mic: Option<String>,
    /// 0 keeps nothing, None keeps forever.
    pub keep_days: Option<u32>,
    pub sound: SoundSet,
    /// Percent; 0 is silent.
    pub volume: u8,
    pub set_up: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            overlay: Overlay::default(),
            lang: None,
            shortcut: "AltLeft".into(),
            mic: None,
            keep_days: Some(7),
            sound: SoundSet::default(),
            volume: 50,
            set_up: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dictation {
    pub id: u64,
    pub at: u64,
    pub app: String,
    pub text: String,
}

/// Settings and history, written to disk on every change. History is newest first.
pub struct Store {
    dir: PathBuf,
    settings: Settings,
    history: Vec<Dictation>,
}

impl Store {
    pub fn open(dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
        let settings = read(&dir.join("settings.json"))?;
        let history = read(&dir.join("history.json"))?;
        let mut store = Self { dir, settings, history };
        store.prune(now_ms())?;
        Ok(store)
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn history(&self) -> &[Dictation] {
        &self.history
    }

    pub fn set_settings(&mut self, settings: Settings) -> Result<()> {
        write(&self.dir.join("settings.json"), &settings)?;
        self.settings = settings;
        self.prune(now_ms())
    }

    pub fn add(&mut self, text: &str, app: &str, at: u64) -> Result<()> {
        if self.settings.keep_days == Some(0) {
            return Ok(());
        }
        let id = self.history.first().map_or(1, |d| d.id + 1);
        self.history.insert(0, Dictation { id, at, app: app.into(), text: text.into() });
        self.prune(at)?;
        self.save_history()
    }

    pub fn delete(&mut self, id: u64) -> Result<()> {
        self.history.retain(|d| d.id != id);
        self.save_history()
    }

    pub fn delete_all(&mut self) -> Result<()> {
        self.history.clear();
        self.save_history()
    }

    fn prune(&mut self, now: u64) -> Result<()> {
        let Some(days) = self.settings.keep_days else { return Ok(()) };
        let before = self.history.len();
        self.history.retain(|d| days > 0 && now.saturating_sub(d.at) < u64::from(days) * DAY_MS);
        if self.history.len() == before { Ok(()) } else { self.save_history() }
    }

    fn save_history(&self) -> Result<()> {
        write(&self.dir.join("history.json"), &self.history)
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn read<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    if !path.exists() {
        return Ok(T::default());
    }
    let bytes = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    if let Ok(value) = serde_json::from_slice(&bytes) {
        return Ok(value);
    }
    // keep a damaged file for recovery instead of overwriting it
    fs::rename(path, path.with_extension("damaged.json"))?;
    Ok(T::default())
}

fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let part = path.with_extension("part");
    fs::write(&part, serde_json::to_vec(value)?)
        .and_then(|()| fs::rename(&part, path))
        .with_context(|| format!("cannot save {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_temp_dir(name: &str, test: impl FnOnce(PathBuf)) {
        let dir = std::env::temp_dir().join(format!("tinyasr-voice-{name}-{}", std::process::id()));
        test(dir.clone());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn survives_restart_and_forgets_after_the_chosen_time() {
        in_temp_dir("retention", |dir| {
            let now = now_ms();
            let mut s = Store::open(dir.clone()).unwrap();
            s.set_settings(Settings { keep_days: None, lang: Some("en".into()), ..Settings::default() }).unwrap();
            s.add("old", "a.exe", now - 8 * DAY_MS).unwrap();
            s.add("new", "b.exe", now).unwrap();

            let mut s = Store::open(dir.clone()).unwrap();
            assert_eq!(s.history().iter().map(|d| d.text.as_str()).collect::<Vec<_>>(), ["new", "old"]);
            assert_eq!(s.settings().lang.as_deref(), Some("en"));
            s.set_settings(Settings { keep_days: Some(7), ..s.settings().clone() }).unwrap();

            let mut s = Store::open(dir).unwrap();
            assert_eq!(s.history().len(), 1);
            s.set_settings(Settings { keep_days: Some(0), ..s.settings().clone() }).unwrap();
            s.add("secret", "c.exe", now).unwrap();
            assert!(s.history().is_empty());
        });
    }

    #[test]
    fn opens_settings_with_a_sound_that_no_longer_exists() {
        let settings: Settings = serde_json::from_str(r#"{"sound":"hoot","volume":20}"#).unwrap();
        assert_eq!((settings.sound, settings.volume), (SoundSet::Classic, 20));
        assert_eq!(serde_json::to_string(&SoundSet::Click).unwrap(), "\"click\"");
    }

    #[test]
    fn deletes_one_and_all() {
        in_temp_dir("delete", |dir| {
            let mut s = Store::open(dir.clone()).unwrap();
            for text in ["a", "b", "c"] {
                s.add(text, "", now_ms()).unwrap();
            }
            let b = s.history()[1].id;
            s.delete(b).unwrap();
            assert_eq!(Store::open(dir.clone()).unwrap().history().len(), 2);
            s.delete_all().unwrap();
            assert!(Store::open(dir).unwrap().history().is_empty());
        });
    }

    #[test]
    fn keeps_a_damaged_file_for_recovery() {
        in_temp_dir("damaged", |dir| {
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("history.json"), "[{\"id\":1,").unwrap();
            assert!(Store::open(dir.clone()).unwrap().history().is_empty());
            assert_eq!(fs::read_to_string(dir.join("history.damaged.json")).unwrap(), "[{\"id\":1,");
        });
    }
}
