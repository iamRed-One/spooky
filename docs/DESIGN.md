# Design

The name Spooky, the ghost bird (`desktop/src-tauri/icon.svg`), the mist blue-grey accent (`#9FB0C3`; the owner rejected orange), and the overlays (`desktop/src/overlay`) are our own: do not copy in code or drawings from other dictation apps. The sounds are recordings from Hex (MIT); `licences.mjs` puts their notice in the installer, and it has to stay there. An earlier, different proposal, with its research sources, is in this file's git history.

## Rules

1. The other app is the interface. Ours appears while you speak and leaves when the text lands.
2. The overlay moves with real microphone input, never a fake animation.
3. Never lose words: if text can't be typed, copy it, and keep it in history unless history is off.
4. Say what is wrong and what to do next, in plain words.
5. Audio is never saved or uploaded.

## Desktop

| Part | What |
|---|---|
| Overlay | Wisp (the ghost bird), Crystal ball, Galley or Fireflies, chosen in settings. At the top centre of the screen the pointer is on, always dark, click-through, never takes focus. Problems replace it with a short message |
| Window | Sidebar (General, History) beside a raised panel. Closing it hides it to the tray |
| Setup | Language, microphone, try it, ready. The model downloads in a pill at the top meanwhile |
| Sounds | Start, stop, cancel, error. Six sets, volume 50% by default |
| Colours | `desktop/src/tokens.css`, light and dark, following Windows |

| Input | Result |
|---|---|
| Hold the shortcut (Left Alt by default) | Dictate until release |
| Tap it twice | Hands-free until the next press |
| Another key while holding | Cancel, and pass the keys to the app |
| Esc | Cancel |
| Ctrl+Left Alt+V | Insert the last dictation again |
