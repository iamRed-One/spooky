use crate::shortcut::{Event, Input, Shortcut, Verdict};
use crate::text::{InsertError, Stroke, batches, is_above, send_all};
use std::io;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HANDLE, LPARAM, LRESULT, WPARAM};
use windows::Win32::Security::{
    GetSidSubAuthority, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenIntegrityLevel,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Owned, PWSTR};

/// Marks our own keystrokes in `dwExtraInfo` so that the hook ignores them.
const TAG: usize = 0x5441_5649;
const RELEASE_CHECK_MS: u32 = 250;
const MODIFIER_WAIT: Duration = Duration::from_secs(2);
const MODIFIERS: [VIRTUAL_KEY; 8] =
    [VK_LSHIFT, VK_RSHIFT, VK_LCONTROL, VK_RCONTROL, VK_LMENU, VK_RMENU, VK_LWIN, VK_RWIN];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutKey(VIRTUAL_KEY);

impl ShortcutKey {
    /// Takes a web `KeyboardEvent.code`. None for keys that people need for typing.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(Self(match code {
            "AltLeft" => VK_LMENU,
            "AltRight" => VK_RMENU,
            "ControlLeft" => VK_LCONTROL,
            "ControlRight" => VK_RCONTROL,
            "CapsLock" => VK_CAPITAL,
            "ScrollLock" => VK_SCROLL,
            "Pause" => VK_PAUSE,
            "Insert" => VK_INSERT,
            "ContextMenu" => VK_APPS,
            _ => {
                let n: u16 = code.strip_prefix('F')?.parse().ok()?;
                (1..=24).contains(&n).then(|| VIRTUAL_KEY(VK_F1.0 + n - 1))?
            }
        }))
    }
}

struct State {
    shortcut: Shortcut,
    key: VIRTUAL_KEY,
    events: Sender<Event>,
    timer: usize,
    /// The shortcut key is down and hidden from apps, so Windows does not count it as held.
    hidden: bool,
    pasting: bool,
}

// Windows gives a hook procedure no user data, so its state has to be global
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Removes the keyboard hook when dropped.
pub struct Listener {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

/// Watches the shortcut key until the `Listener` is dropped. Only one can exist at a time.
pub fn listen(key: ShortcutKey) -> io::Result<(Listener, Receiver<Event>)> {
    let (events, receiver) = channel();
    let (ready, started) = channel();
    let new = State { shortcut: Shortcut::default(), key: key.0, events, timer: 0, hidden: false, pasting: false };
    let thread = thread::Builder::new().name("keyboard hook".into()).spawn(move || run_hook(new, &ready))?;
    let thread_id = started.recv().map_err(io::Error::other)??;
    Ok((Listener { thread_id, thread: Some(thread) }, receiver))
}

impl Listener {
    /// Call once after each `Finish` is handled, or when a dictation fails early. Until then Esc is
    /// swallowed and new presses are ignored. Not needed after `Tap` or `Cancel`.
    pub fn dictation_ended(&self) {
        if let Some(state) = state().as_mut() {
            state.shortcut.dictation_ended();
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        // SAFETY: no pointers are passed
        let posted = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let (Ok(()), Some(thread)) = (posted, self.thread.take()) {
            let _ = thread.join();
        }
    }
}

fn run_hook(new: State, ready: &Sender<io::Result<u32>>) {
    {
        let mut state = state();
        if state.is_some() {
            let _ = ready.send(Err(io::ErrorKind::AlreadyExists.into()));
            return;
        }
        *state = Some(new);
    }
    let mut message = MSG::default();
    // SAFETY: `message` outlives the calls, and `hook_proc` has the signature Windows expects
    unsafe {
        // Creates the message queue, so that a WM_QUIT posted right after `ready` is not lost
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
        // Every keystroke on the PC waits for this thread, also while recognition uses all cores
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let hook = GetModuleHandleW(None)
            .and_then(|module| SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), Some(module.into()), 0));
        match hook {
            Ok(hook) => {
                let _ = ready.send(Ok(GetCurrentThreadId()));
                while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                    if message.message == WM_TIMER {
                        check_release();
                    }
                }
                let _ = UnhookWindowsHookEx(hook);
            }
            Err(error) => {
                let _ = ready.send(Err(error.into()));
            }
        }
    }
    *state() = None;
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, Windows passes a KBDLLHOOKSTRUCT that is valid during the call
        let key = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if key.dwExtraInfo != TAG && on_key(key) == Verdict::Swallow {
            return LRESULT(1);
        }
    }
    // SAFETY: forwards the arguments unchanged
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn on_key(key: &KBDLLHOOKSTRUCT) -> Verdict {
    let mut guard = state();
    let Some(state) = guard.as_mut() else { return Verdict::Pass };
    let vk = VIRTUAL_KEY(key.vkCode as u16);
    let down = !key.flags.contains(LLKHF_UP);
    if vk == VK_V && !down {
        state.pasting = false;
    } else if vk == VK_V && (state.pasting || paste_chord_held()) {
        if !std::mem::replace(&mut state.pasting, true) {
            let _ = state.events.send(Event::PasteLast);
        }
        drop(guard);
        mask_alt();
        return Verdict::Swallow;
    }
    let input = match (vk, down) {
        (vk, true) if vk == state.key => Input::ShortcutDown { alone: !modifier_held(Some(vk)) },
        (vk, false) if vk == state.key => Input::ShortcutUp,
        (VK_ESCAPE, true) => Input::EscDown,
        (VK_ESCAPE, false) => Input::EscUp,
        (_, true) => Input::OtherDown,
        (_, false) => return Verdict::Pass,
    };
    let mut verdict = state.input(input, key.time);
    // Caps Lock, F9 and the like would also do their own job in the app
    if vk == state.key && !MODIFIERS.contains(&vk) {
        state.hidden |= input == Input::ShortcutDown { alone: true };
        if state.hidden {
            verdict = Verdict::Swallow;
        }
        state.hidden &= down;
    }
    // SendInput re-enters the hook on this thread, which would deadlock on the lock
    drop(guard);
    if verdict == Verdict::PassMasked && [VK_LMENU, VK_RMENU].contains(&vk) {
        mask_alt();
    }
    verdict
}

/// Apps open their menu when Alt goes up with no key since it went down, so tap an unassigned key first.
fn mask_alt() {
    send(&tap(VIRTUAL_KEY(0xE8), 0, KEYBD_EVENT_FLAGS(0)));
}

/// Ctrl+Left Alt and nothing else: right Alt with Ctrl is AltGr, which types characters.
fn paste_chord_held() -> bool {
    [VK_CONTROL, VK_LMENU].into_iter().all(is_key_down)
        && ![VK_RMENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(is_key_down)
}

impl State {
    fn input(&mut self, input: Input, now: u32) -> Verdict {
        let (event, verdict) = self.shortcut.input(input, now);
        if let Some(event) = event {
            let _ = self.events.send(event);
        }
        // SAFETY: a thread timer with no callback; only the hook thread gets here
        unsafe {
            if self.shortcut.is_down() {
                self.timer = SetTimer(None, self.timer, RELEASE_CHECK_MS, None);
            } else {
                let _ = KillTimer(None, self.timer);
            }
        }
        verdict
    }
}

/// The hook misses a release on the lock screen, at a UAC prompt or in an elevated window.
fn check_release() {
    if let Some(state) = state().as_mut()
        && !state.hidden
        && !is_key_down(state.key)
    {
        // SAFETY: takes no arguments
        state.input(Input::ShortcutUp, unsafe { GetTickCount() });
    }
}

fn is_key_down(key: VIRTUAL_KEY) -> bool {
    // SAFETY: no pointers are passed
    unsafe { GetAsyncKeyState(key.0.into()) < 0 }
}

fn modifier_held(except: Option<VIRTUAL_KEY>) -> bool {
    MODIFIERS.into_iter().any(|key| Some(key) != except && is_key_down(key))
}

fn tap(key: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> [INPUT; 2] {
    [flags, flags | KEYEVENTF_KEYUP].map(|flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: TAG } },
    })
}

fn send(inputs: &[INPUT]) -> usize {
    // SAFETY: the slice is valid and the size is that of its items
    unsafe { SendInput(inputs, size_of::<INPUT>() as i32) as usize }
}

/// A top-level window. The process ID guards against Windows reusing the handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    handle: isize,
    process: u32,
}

#[derive(Clone, Debug)]
pub struct Foreground {
    pub window: Window,
    /// Such as `notepad.exe`. Store apps report `ApplicationFrameHost.exe`.
    pub exe: Option<String>,
}

pub fn foreground() -> Option<Foreground> {
    let window = foreground_window()?;
    Some(Foreground { window, exe: exe_name(window.process) })
}

fn foreground_window() -> Option<Window> {
    let mut process = 0;
    // SAFETY: `process` outlives the call; a null or stale window handle only makes it return 0
    unsafe {
        let window = GetForegroundWindow();
        (GetWindowThreadProcessId(window, Some(&mut process)) != 0)
            .then_some(Window { handle: window.0 as isize, process })
    }
}

fn open_process(id: u32) -> Option<Owned<HANDLE>> {
    // SAFETY: the new handle has no other owner
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok().map(|handle| Owned::new(handle)) }
}

fn exe_name(process: u32) -> Option<String> {
    let process = open_process(process)?;
    let mut path = [0; 1024];
    let mut len = path.len() as u32;
    // SAFETY: `len` is the size of `path`, and both outlive the call
    unsafe { QueryFullProcessImageNameW(*process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len).ok()? };
    let path = String::from_utf16_lossy(path.get(..len as usize)?);
    Some(Path::new(&path).file_name()?.to_string_lossy().into_owned())
}

fn integrity_level(process: u32) -> Option<u32> {
    let process = open_process(process)?;
    let mut token = HANDLE::default();
    let mut label = [0_u64; 16]; // u64 for alignment; the label and its one-part SID need 28 bytes
    let mut len = 0;
    // SAFETY: the buffer is aligned and its true size is passed; on success it holds a label with a valid SID
    unsafe {
        OpenProcessToken(*process, TOKEN_QUERY, &mut token).ok()?;
        let token = Owned::new(token);
        let size = size_of_val(&label) as u32;
        GetTokenInformation(*token, TokenIntegrityLevel, Some(label.as_mut_ptr().cast()), size, &mut len).ok()?;
        let label = &*label.as_ptr().cast::<TOKEN_MANDATORY_LABEL>();
        Some(*GetSidSubAuthority(label.Label.Sid, 0))
    }
}

/// Types `text` if `target` is still focused. Blocks while the user holds a modifier key, for up to 2 s.
pub fn insert(text: &str, target: Window) -> Result<(), InsertError> {
    let check_focus = || if foreground_window() == Some(target) { Ok(()) } else { Err(InsertError::FocusMoved) };
    check_focus()?;
    if is_above(integrity_level(target.process), integrity_level(std::process::id())) {
        return Err(InsertError::Elevated);
    }
    for batch in batches(text) {
        let started = Instant::now();
        while modifier_held(None) {
            if started.elapsed() > MODIFIER_WAIT {
                return Err(InsertError::ModifierHeld);
            }
            thread::sleep(Duration::from_millis(10));
        }
        let inputs: Vec<INPUT> = batch
            .into_iter()
            .flat_map(|stroke| match stroke {
                Stroke::Enter => tap(VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)),
                Stroke::Utf16(unit) => tap(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE),
            })
            .collect();
        send_all(&inputs, |rest| {
            // Also before resuming a partial send, so that the rest never lands in another window
            if check_focus().is_ok() { send(rest) } else { 0 }
        })
        .map_err(|error| check_focus().err().unwrap_or(error))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_keys_cannot_be_the_shortcut() {
        assert_eq!(ShortcutKey::from_code("F9"), Some(ShortcutKey(VK_F9)));
        assert_eq!(ShortcutKey::from_code("F24"), Some(ShortcutKey(VK_F24)));
        for code in ["F0", "F25", "F", "KeyF", "Escape", "Space", "ShiftLeft", "MetaLeft", ""] {
            assert_eq!(ShortcutKey::from_code(code), None, "{code}");
        }
    }
}
