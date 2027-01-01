//! Push-to-talk shortcut and text insertion for Windows. Empty on other systems, apart from the tests.

#[cfg(any(windows, test))]
mod shortcut;
#[cfg(any(windows, test))]
mod text;
#[cfg(windows)]
#[allow(unsafe_code)]
mod win;

#[cfg(windows)]
pub use win::{Foreground, Listener, ShortcutKey, Window, foreground, insert, listen};
#[cfg(any(windows, test))]
pub use {shortcut::Event, text::InsertError};
