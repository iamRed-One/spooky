#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dictation;
mod store;

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use anyhow::{Context, Result};
use serde::Serialize;
use tauri::{
    AppHandle, DeviceEventFilter, Emitter, Manager, State, WebviewWindowBuilder, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tinyasr_voice::{
    audio::{self, Mic},
    models,
};

use win_input::ShortcutKey;

use store::{Dictation, Settings, Store, Theme, now_ms};

/// Passed when Windows starts the app at login.
const HIDDEN: &str = "--hidden";

struct App {
    store: Mutex<Store>,
    problem: Mutex<Option<String>>,
}

impl App {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn problem(&self) -> MutexGuard<'_, Option<String>> {
        self.problem.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn settings(&self) -> Settings {
        self.store().settings().clone()
    }

    fn set_problem(&self, app: &AppHandle, problem: Option<String>) {
        let changed = std::mem::replace(&mut *self.problem(), problem.clone()) != problem;
        if changed {
            notify(app);
        }
    }

    fn add_dictation(&self, app: &AppHandle, text: &str, exe: String) {
        let name = exe.trim_end_matches(".exe");
        let saved = self.store().add(text, name, now_ms());
        match saved {
            Ok(()) => notify(app),
            Err(e) => self.set_problem(app, Some(format!("Dictations aren't being saved: {e:#}"))),
        }
    }
}

fn notify(app: &AppHandle) {
    let _ = app.emit("changed", ());
}

#[derive(Serialize)]
struct Language {
    code: &'static str,
    bytes: usize,
    installed: bool,
}

#[derive(Serialize)]
struct Snapshot {
    settings: Settings,
    languages: Vec<Language>,
    history: Vec<Dictation>,
    problem: Option<String>,
    launch_at_login: bool,
}

#[derive(Clone, Serialize)]
struct Download {
    lang: String,
    done: usize,
    total: usize,
    error: Option<String>,
}

type Reply<T> = Result<T, String>;

fn text(e: impl Into<anyhow::Error>) -> String {
    format!("{:#}", e.into())
}

#[tauri::command]
fn snapshot(handle: AppHandle, app: State<App>) -> Reply<Snapshot> {
    let dir = models::default_dir().map_err(text)?;
    let languages = models::languages()
        .into_iter()
        .map(|code| Language { code, bytes: models::download_size(code), installed: models::is_installed(code, &dir) })
        .collect();
    let problem = app.problem().clone();
    let launch_at_login = handle.autolaunch().is_enabled().unwrap_or(false);
    let store = app.store();
    let (settings, history) = (store.settings().clone(), store.history().to_vec());
    Ok(Snapshot { settings, languages, history, problem, launch_at_login })
}

#[tauri::command]
fn settings(app: State<App>) -> Settings {
    app.settings()
}

#[tauri::command]
async fn microphones() -> Reply<Vec<String>> {
    tauri::async_runtime::spawn_blocking(audio::microphones).await.map_err(text)
}

/// Opens the microphone and waits for sound data, so that Windows shows any prompt it has now.
#[tauri::command]
async fn check_mic(handle: AppHandle) -> Reply<()> {
    let name = handle.state::<App>().settings().mic;
    let checked = tauri::async_runtime::spawn_blocking(move || {
        let mic = Mic::open(name.as_deref())?;
        mic.audio.recv_timeout(Duration::from_secs(3)).context("The microphone isn't sending any sound.")?
    })
    .await
    .map_err(text)?;
    let problem = checked.err().map(text);
    handle.state::<App>().set_problem(&handle, problem.clone());
    problem.map_or(Ok(()), Err)
}

#[tauri::command]
fn launch_at_login(handle: AppHandle, on: bool) -> Reply<()> {
    let login = handle.autolaunch();
    if on { login.enable() } else { login.disable() }.map_err(text)?;
    notify(&handle);
    Ok(())
}

#[tauri::command]
fn quit(handle: AppHandle) {
    handle.exit(0);
}

#[tauri::command]
fn save_settings(handle: AppHandle, app: State<App>, settings: Settings) -> Reply<()> {
    if settings.lang.as_deref().is_some_and(|l| !models::languages().contains(&l)) {
        return Err("unknown language".into());
    }
    if ShortcutKey::from_code(&settings.shortcut).is_none() {
        return Err("that key can't be the shortcut".into());
    }
    set_title_bar(&handle, settings.theme);
    app.store().set_settings(settings).map_err(text)?;
    notify(&handle);
    Ok(())
}

#[tauri::command]
async fn download(handle: AppHandle, lang: String) -> Reply<()> {
    let progress = handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut percent = 0;
        models::download(&lang, &models::default_dir()?, |done, total| {
            if done * 100 / total != percent {
                percent = done * 100 / total;
                let _ = progress.emit_to("main", "download", Download { lang: lang.clone(), done, total, error: None });
            }
        })
    })
    .await
    .map_err(text)?
    .map_err(text)?;
    notify(&handle);
    Ok(())
}

#[tauri::command]
fn delete_dictation(handle: AppHandle, app: State<App>, id: u64) -> Reply<()> {
    app.store().delete(id).map_err(text)?;
    notify(&handle);
    Ok(())
}

#[tauri::command]
fn delete_all(handle: AppHandle, app: State<App>) -> Reply<()> {
    app.store().delete_all().map_err(text)?;
    notify(&handle);
    Ok(())
}

#[tauri::command]
fn copy(text: String) -> Reply<()> {
    arboard::Clipboard::new().and_then(|mut c| c.set_text(text)).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_mic_settings() -> Reply<()> {
    std::process::Command::new("explorer.exe").arg("ms-settings:privacy-microphone").spawn().map_err(text)?;
    Ok(())
}

fn set_title_bar(app: &AppHandle, theme: Theme) {
    let theme = match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(theme);
    }
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() -> Result<()> {
    tauri::Builder::default()
        // Otherwise Windows skips our keyboard hook while our own window is focused, as in the setup's practice step
        .device_event_filter(DeviceEventFilter::Always)
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .invoke_handler(tauri::generate_handler![
            snapshot,
            settings,
            microphones,
            check_mic,
            launch_at_login,
            quit,
            save_settings,
            download,
            delete_dictation,
            delete_all,
            copy,
            open_mic_settings
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.label() == "main" {
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            let store = Store::open(app.path().app_local_data_dir()?)?;
            app.manage(App { store: Mutex::new(store), problem: Mutex::new(None) });
            // Not created from the config: the pages would load and call commands before the state above exists.
            for window in &app.config().app.windows {
                WebviewWindowBuilder::from_config(app.handle(), window)?.build()?;
            }
            set_title_bar(app.handle(), app.state::<App>().settings().theme);
            // The pill window is always present but empty and click-through: showing a window can take focus.
            if let Some(pill) = app.get_webview_window("pill") {
                pill.set_ignore_cursor_events(true)?;
            }
            let open = MenuItem::with_id(app, "open", "Open Spooky", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let mut tray = TrayIconBuilder::new()
                .tooltip("Spooky")
                .menu(&Menu::with_items(app, &[&open, &quit])?)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            dictation::spawn(app.handle().clone());
            if !std::env::args().any(|a| a == HIDDEN) {
                show_main(app.handle());
            }
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
