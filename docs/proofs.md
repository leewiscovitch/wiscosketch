# What the spike proved

The design of Sketches leaned on seven things that were not yet seen working. The spike (`spike/`) was built to try
each, on Windows 11 (WebView2) and on Ubuntu (WebKitGTK), with a pen, before the real app was written. Each section
says what was done, what was seen, and what it changes. Nothing here names the place it was tried.

The versions: Tauri 2.13.1 (`tauri-build` 2.8.1, the CLI 2.13.1), `tauri-plugin-notification` 2.8.1,
`tauri-plugin-updater` 2.14.1, `tauri-plugin-shell` 2.6.0; `tauri-action` action-v1.0.1; pnpm 10.34.10. Builds: `spike-1` (0.1.0), `spike-2`
(0.1.1), `spike-3` (0.1.2, the app's own toast); each took about 6 minutes per system on Actions.

Tried 2026-12-19, about 05:10 to 05:50 UTC, by the owner with a pen; paused there. **Windows**: Windows 11, WebView2,
the NSIS installer. **Linux**: Ubuntu 26.04 with GNOME on Wayland, the deb. The pen used on both was the Linux
machine's own, which is not a full-featured pen (no eraser end to try).

## 1. The pen in the window

- **Windows:** pressure follows the pen ("looks good"), palm rejection "pretty great", no lag that could be told,
  in the app's window on excalidraw.com, as in Edge.
- **Linux:** **no pressure** in the app's window (WebKitGTK); palm rejection a little worse than on Windows; no lag
  named. Not yet tried: the same page in Firefox on that machine, which says whether it is WebKitGTK or the pen's
  setup. If Firefox (or Chromium) gives pressure, Linux takes the design's fallback: the page in a Chromium app window
  and a small notifier.
- **The eraser end:** not tried (the pen had none). Still open with a full pen.

## 2. Two commands for one origin, given at run time

**Holds on both.** "Go" adds a capability at run time (`CapabilityBuilder`, `remote` = that origin, the window
`main`, `allow-notify`, `allow-front`). From that origin `notify` and `front` work; `plugin:shell|open` (allowed to
the app's own page) is refused, "Command plugin:shell|open not allowed by ACL". From a second origin (the stand-in on
the next port, reached by a link, never given to "Go") both `notify` and `front` are refused, "Command notify not
allowed by ACL". The app's own commands need `tauri_build::AppManifest::commands` in `build.rs` to have permissions.

Found on the way: the page's `window.__TAURI__.event.listen` is not allowed by such a capability either, so the
window event `sketches-open` does not reach a page allowed only the two commands. The spike calls the page's own
function with `WebviewWindow::eval` instead; the app either does the same or adds `core:event:allow-listen` for that
origin (a third permission, to be weighed).

## 3. To the front

- **Windows:** from hidden in the tray, while another program had the keyboard: `front` brought the window up and
  took the keyboard; so did `front` with on-top-for-a-moment. The plain one is enough; the fallback stays a fallback.
- **Linux (GNOME, Wayland):** both brought the window up. Not yet asked: whether it took the keyboard too.

## 4. A toast, and its click

- **The notification plugin's toast:** shown on both; on Windows a click on it does nothing (the app is not told).
- **The app's own toast** (`spike-3`): on Windows a WinRT toast (`tauri-winrt-notification`, the crate the plugin
  uses underneath) with `on_activated`: the click raised the window and the page logged it about 2 s after the
  toast, also after the machine had slept. On Linux `notify-rust` with a `default` action: shown; its click not yet
  tried.

## 5. The hidden window's event stream

- **Windows:** hidden in the tray, the stream held. The VPN dropped for about two minutes: the page logged an error
  and was open again 3 s after the tunnel was back, by itself. The lid closed: nothing happened (the machine's lid
  setting keeps it awake). Sleep for about two minutes: on waking the stream was open again by itself; an event 10 s
  later arrived and its toast's click raised the window. The full hour was cut short at about 40 minutes.
- **Linux:** not yet tried.
- **For the server:** lines cut by sleep or the VPN stay in the server's list until a write to them fails (three
  "listeners" for one app). The comment line every 20 s drops them; the server must not count them as the app
  connected.
- **For the API:** an event named `open` in the stream also fires the page's `EventSource.onopen` (the stream's own
  "connected"). The event that puts a drawing before the person needs another name.

## 6. The updater, its address at run time

- **Windows: holds.** The updater's endpoint given at run time (`updater_builder().endpoints(...)`), over `http` (the
  plugin's `dangerousInsecureTransportProtocol`); `latest.json` written by hand, the installer signed where the key
  is (`tauri signer sign`), not in Actions. 0.1.0 found 0.1.2, showed the installer's window a few seconds (passive
  mode), and started again as 0.1.2.
- **Linux:** not yet tried (the AppImage; a deb is not updated by the updater).

## 7. A locked background in Excalidraw

`spike/tools/make_scene.py` writes a scene with one image element, `locked: true`, holding a 2.1 MB PNG (2.9 MB
file). Opened in the app's window on excalidraw.com (Windows): it opened, the pen drew over it, and the PNG export
holds the whole background with the strokes over it. Not yet said: the time to load it, and that a drag with the pen
does not move it.
